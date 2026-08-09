//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_unicode_anchored_003";
regexity::regex!(Native0, "^[-.\\w]+$", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^[-.\\w]+$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^[^*?]+$", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^[^*?]+$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "\\A[-_+=:;.()\\[\\]{}~!@#$%^& \\w]+\\z",
    dialect = Go
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "\\A[-_+=:;.()\\[\\]{}~!@#$%^& \\w]+\\z",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^[\\-\\.\\d]+$", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^[\\-\\.\\d]+$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^\\S+\\s+\\S+\\S+\\s+\\S+.*$", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^\\S+\\s+\\S+\\S+\\s+\\S+.*$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^\\s+.*$", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^\\s+.*$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^.+/config/(.+$)", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^.+/config/(.+$)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^[\\d.]+\\.git\\.(\\d+)\\.", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^[\\d.]+\\.git\\.(\\d+)\\.", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^\\w+://", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^\\w+://", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\A\\S+:", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\A\\S+:", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^[^ ]+ / overlay", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^[^ ]+ / overlay", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^\\d+-[0-9.]+$", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^\\d+-[0-9.]+$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^[a-z0-9/\\s]+: .+", dialect = Go);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^[a-z0-9/\\s]+: .+", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^.+\\.go:\\d+:\\d+: .+", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^.+\\.go:\\d+:\\d+: .+", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^[\\w/,\\. ]+: \\w", dialect = Go);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^[\\w/,\\. ]+: \\w", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^-+([^=]*)=", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^-+([^=]*)=", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^#{2,}\\s+(.+?)\\s*#*\\s*$", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^#{2,}\\s+(.+?)\\s*#*\\s*$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^[^\\x00\\s]{1,128}$", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^[^\\x00\\s]{1,128}$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^[a-f\\d]{64}$", dialect = Go);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^[a-f\\d]{64}$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^\\d{12}$", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^\\d{12}$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^\\d{4}\\.\\d{2}\\.\\d{2}-[0-9a-f]{64}$",
    dialect = Go
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "^\\d{4}\\.\\d{2}\\.\\d{2}-[0-9a-f]{64}$",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "(?i)^[\\da-f]{8}-[\\da-f]{4}-[\\da-f]{4}-[\\da-f]{4}-[\\da-f]{12}$",
    dialect = Go
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "(?i)^[\\da-f]{8}-[\\da-f]{4}-[\\da-f]{4}-[\\da-f]{4}-[\\da-f]{12}$",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}:\\d{2}Z$",
    dialect = Go
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}:\\d{2}Z$",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}:\\d{2}\\.\\d{6}Z$",
    dialect = Go
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}:\\d{2}\\.\\d{6}Z$",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}:\\d{2}\\.\\d{3}Z \\[[^]]+\\] ",
    dialect = Go
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "^\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}:\\d{2}\\.\\d{3}Z \\[[^]]+\\] ",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^\\s*(cpu\\d*)\\s+(.+)$", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^\\s*(cpu\\d*)\\s+(.+)$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^(?i)\\s*([0-9]+)\\s*([bkmg]?)\\s*$",
    dialect = Go
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^(?i)\\s*([0-9]+)\\s*([bkmg]?)\\s*$",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^\\s*([0-9]+)\\s(\\S+)\\s+([-P][-O][-S][-R][-C][-K])[\\+]?\\s+([0-9]+)\\s+([0-9]+)\\s+([0-9-]+)\\s+([-\\w]+)\\s+([\\w\\+\\.\\/]+).*$",
    dialect = Go
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^\\s*([0-9]+)\\s(\\S+)\\s+([-P][-O][-S][-R][-C][-K])[\\+]?\\s+([0-9]+)\\s+([0-9]+)\\s+([0-9-]+)\\s+([-\\w]+)\\s+([\\w\\+\\.\\/]+).*$",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^\\s*(\\w+)\\s+(\\w+)\\s+(.+)$", dialect = Go);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^\\s*(\\w+)\\s+(\\w+)\\s+(.+)$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "^\\s*(\\d+)\\s+(\\d+)\\s+(\\w+).*?/\\*\\s*(.+?)\\s*\\*/\\s*",
    dialect = Go
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "^\\s*(\\d+)\\s+(\\d+)\\s+(\\w+).*?/\\*\\s*(.+?)\\s*\\*/\\s*",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^\\s*(\\d+)\\s+(\\S+)\\s*$", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^\\s*(\\d+)\\s+(\\S+)\\s*$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^\\s*(\\w+)\\s*=\\s*([^#]*)", dialect = Go);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^\\s*(\\w+)\\s*=\\s*([^#]*)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 10996usize,
        id: "e63a269adf61010c",
        pattern: "^[-.\\w]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/models/repo/repo.go",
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
        index: 16136usize,
        id: "f134151848f54965",
        pattern: "^[^*?]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/SolaceProducts/terraform-provider-solacebroker/blob/84416f027e1f731cf0c24ed540ed206d5c073fbc/internal/broker/generated/MsgVpnTelemetryProfileTraceFilterSubscription.go#L51",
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
        index: 7101usize,
        id: "f3e4080667082fc3",
        pattern: "\\A[-_+=:;.()\\[\\]{}~!@#$%^& \\w]+\\z",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/routers/api/packages/generic/generic.go",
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
        index: 11236usize,
        id: "fa7bdebab6e9e6e5",
        pattern: "^[\\-\\.\\d]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pocketbase/pocketbase/blob/bc8ffed4e7265a70a6e8de76c0b0b48b945e19ef/tools/router/unmarshal_request_data.go",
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
        index: 16528usize,
        id: "24a35ae3cd79169b",
        pattern: "^\\S+\\s+\\S+\\S+\\s+\\S+.*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/openshift/origin/blob/42b963ac884b41db0af70e2dcfc78b17d262b496/pkg/monitortests/cli/adm_upgrade/status/health.go#L13",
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
        index: 12264usize,
        id: "6bb21cd1a93f19af",
        pattern: "^\\s+.*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/socketstat/socketstat.go",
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
        index: 10404usize,
        id: "c0aeb54a52512a86",
        pattern: "^.+/config/(.+$)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/builtin/logical/database/backend.go",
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
        index: 15929usize,
        id: "dcd7f78f61b94e5a",
        pattern: "^[\\d.]+\\.git\\.(\\d+)\\.",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Duncan-Ireri/nexus-shell/blob/33e037d9118aefafc8d0a9d48b53090713b442c1/core/cmd/nexus/commands_common.go#L227",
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
        index: 12308usize,
        id: "112155aeb43e2dbf",
        pattern: "^\\w+://",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/config/config.go",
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
        index: 7177usize,
        id: "1c2ef02f51ba9792",
        pattern: "\\A\\S+:",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/packages/cran/metadata.go",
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
        index: 11318usize,
        id: "aab843a048336b29",
        pattern: "^[^ ]+ / overlay",
        engine: "Go regexp (RE2)",
        url: "https://github.com/GoogleContainerTools/kaniko/blob/236ba5690eda9170d0157aa8137ebbeb09d38685/pkg/util/proc/proc.go",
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
        index: 16129usize,
        id: "a4d99b8f153d3ad6",
        pattern: "^\\d+-[0-9.]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/liken-sh/liken/blob/f2098f5535d8172c927f74bfe7ff36b7ebbbe479/init/diskpaths.go#L51",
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
        index: 11447usize,
        id: "e1542277c3532f9d",
        pattern: "^[a-z0-9/\\s]+: .+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/tools/cl-entry/main.go",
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
        index: 10408usize,
        id: "581855dc9824ac87",
        pattern: "^.+\\.go:\\d+:\\d+: .+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golangci/golangci-lint/blob/f34e0bb6c3f4a48513018de81894f5bca1e186c1/pkg/goanalysis/pkgerrors/extract.go",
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
        index: 11295usize,
        id: "207c413780025e31",
        pattern: "^[\\w/,\\. ]+: \\w",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/script/commit-msg.go",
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
        index: 10301usize,
        id: "cf93a6cedcb7213c",
        pattern: "^-+([^=]*)=",
        engine: "Go regexp (RE2)",
        url: "https://github.com/k3s-io/k3s/blob/33c19246e5c14cac5a4d839b2b8d5773f7173f46/pkg/configfilearg/parser.go",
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
        index: 16524usize,
        id: "3cf9f556505ba478",
        pattern: "^#{2,}\\s+(.+?)\\s*#*\\s*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/JuliusBrussee/caveman/blob/17f9f2ec2377b0bfe16b52ee03a462e7f0a02bc8/proxy/internal/store/detect_sections.go#L17",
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
        index: 11397usize,
        id: "460a8c07c9d3b648",
        pattern: "^[^\\x00\\s]{1,128}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/nomad/structs/actions.go",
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
        index: 11432usize,
        id: "797c3aa9bb56ede9",
        pattern: "^[a-f\\d]{64}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/lfs/pointer.go",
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
        index: 16203usize,
        id: "eeeb8140724f0464",
        pattern: "^\\d{12}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/lacework/go-sdk/blob/32db85e6ede7c6b90b63ec2ad6589fe14978555e/lwgenerate/aws/aws.go#L365",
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
        index: 16361usize,
        id: "50a1cc1fe9cef664",
        pattern: "^\\d{4}\\.\\d{2}\\.\\d{2}-[0-9a-f]{64}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/dayvidpham/bestiary/blob/4d66596a14bb9d2a35ff72fc68c07663103764f8/version_test.go#L121",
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
        index: 1573usize,
        id: "dbbe0d04f3701b6d",
        pattern: "(?i)^[\\da-f]{8}-[\\da-f]{4}-[\\da-f]{4}-[\\da-f]{4}-[\\da-f]{12}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/helper/funcs.go",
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
        index: 16660usize,
        id: "f6714ec7dc6c7647",
        pattern: "^\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}:\\d{2}Z$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/spekk-ai/spekk-cli/blob/76bd443d4a4e94d1c947e47e1fed2891c176f84b/internal/observation/observation.go#L113",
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
        index: 16063usize,
        id: "0f0969d64e748173",
        pattern: "^\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}:\\d{2}\\.\\d{6}Z$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kenn-io/agentsview/blob/5185f4cf1be4e17ceb9901bae6d500d12a68126b/internal/postgres/sync_test.go#L603",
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
        index: 16443usize,
        id: "c245a683ad248b8e",
        pattern: "^\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}:\\d{2}\\.\\d{3}Z \\[[^]]+\\] ",
        engine: "Go regexp (RE2)",
        url: "https://github.com/canonical/pebble/blob/19ffbdb26115d7e840496fdba66fa74e450c5bc7/internals/servicelog/lastlines.go#L25",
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
        index: 16321usize,
        id: "e6f7420767cf3aa9",
        pattern: "^\\s*(cpu\\d*)\\s+(.+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ruohki/xysat-go/blob/3c99a0d2568058fd6f337737485122d6befded28/internal/sysinfo/sysinfo.go#L1151",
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
        index: 9511usize,
        id: "1825967c5d66c28e",
        pattern: "^(?i)\\s*([0-9]+)\\s*([bkmg]?)\\s*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/traefik/traefik/blob/f2d0794417e4d06343e6e7c4722143f5b34bee45/pkg/provider/kubernetes/ingress-nginx/kubernetes.go",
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
        index: 12080usize,
        id: "12a450e441c6bbe3",
        pattern: "^\\s*([0-9]+)\\s(\\S+)\\s+([-P][-O][-S][-R][-C][-K])[\\+]?\\s+([0-9]+)\\s+([0-9]+)\\s+([0-9-]+)\\s+([-\\w]+)\\s+([\\w\\+\\.\\/]+).*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/smart/smart.go",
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
        index: 15887usize,
        id: "a550cd6e4c1f8394",
        pattern: "^\\s*(\\w+)\\s+(\\w+)\\s+(.+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/openshift/origin/blob/42b963ac884b41db0af70e2dcfc78b17d262b496/hack/listtests/main.go#L18",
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
        index: 12101usize,
        id: "fd85413e1683b9a0",
        pattern: "^\\s*(\\d+)\\s+(\\d+)\\s+(\\w+).*?/\\*\\s*(.+?)\\s*\\*/\\s*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/iptables/iptables.go",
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
        index: 15839usize,
        id: "bcf9c66fa2e2f42a",
        pattern: "^\\s*(\\d+)\\s+(\\S+)\\s*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/urnetwork/warp/blob/1282bc30232582afeb321f3afc9521c7201161f1/warpctl/run.go#L3061",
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
        index: 12106usize,
        id: "9b50249855e8f300",
        pattern: "^\\s*(\\w+)\\s*=\\s*([^#]*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tailscale/tailscale/blob/af4b7b03633a5fe06e6fc274e27fc369007a0e66/net/dns/ini.go",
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
    fn setup_rust_e63a269adf61010c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E63A269ADF61010C, GROUP_NAME, "count_rust_w_e63a269adf61010c")]
    #[bench::empty(args = (0usize), setup = setup_rust_e63a269adf61010c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e63a269adf61010c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e63a269adf61010c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e63a269adf61010c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e63a269adf61010c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e63a269adf61010c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e63a269adf61010c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e63a269adf61010c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e63a269adf61010c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e63a269adf61010c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e63a269adf61010c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e63a269adf61010c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e63a269adf61010c)]
    fn rust_e63a269adf61010c(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e63a269adf61010c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e63a269adf61010c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E63A269ADF61010C,
        GROUP_NAME,
        "count_rust_w_e63a269adf61010c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e63a269adf61010c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e63a269adf61010c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e63a269adf61010c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e63a269adf61010c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e63a269adf61010c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e63a269adf61010c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e63a269adf61010c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e63a269adf61010c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e63a269adf61010c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e63a269adf61010c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e63a269adf61010c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e63a269adf61010c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e63a269adf61010c)]
    fn reference_e63a269adf61010c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e63a269adf61010c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f134151848f54965(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F134151848F54965,
        GROUP_NAME,
        "count_rust_pattern_f134151848f54965"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f134151848f54965)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f134151848f54965)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f134151848f54965)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f134151848f54965)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f134151848f54965)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f134151848f54965)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f134151848f54965)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f134151848f54965)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f134151848f54965)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f134151848f54965)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f134151848f54965)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f134151848f54965)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f134151848f54965)]
    fn rust_f134151848f54965(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f134151848f54965"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f134151848f54965(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F134151848F54965,
        GROUP_NAME,
        "count_rust_pattern_f134151848f54965"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f134151848f54965)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f134151848f54965)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f134151848f54965)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f134151848f54965)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f134151848f54965)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f134151848f54965)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f134151848f54965)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f134151848f54965)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f134151848f54965)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f134151848f54965)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f134151848f54965)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f134151848f54965)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f134151848f54965)]
    fn reference_f134151848f54965(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f134151848f54965"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f3e4080667082fc3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F3E4080667082FC3, GROUP_NAME, "count_rust_a_w_z_f3e4080667082fc3")]
    #[bench::empty(args = (0usize), setup = setup_rust_f3e4080667082fc3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f3e4080667082fc3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f3e4080667082fc3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f3e4080667082fc3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f3e4080667082fc3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f3e4080667082fc3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f3e4080667082fc3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f3e4080667082fc3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f3e4080667082fc3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f3e4080667082fc3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f3e4080667082fc3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f3e4080667082fc3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f3e4080667082fc3)]
    fn rust_f3e4080667082fc3(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f3e4080667082fc3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f3e4080667082fc3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F3E4080667082FC3,
        GROUP_NAME,
        "count_rust_a_w_z_f3e4080667082fc3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f3e4080667082fc3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f3e4080667082fc3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f3e4080667082fc3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f3e4080667082fc3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f3e4080667082fc3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f3e4080667082fc3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f3e4080667082fc3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f3e4080667082fc3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f3e4080667082fc3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f3e4080667082fc3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f3e4080667082fc3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f3e4080667082fc3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f3e4080667082fc3)]
    fn reference_f3e4080667082fc3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f3e4080667082fc3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fa7bdebab6e9e6e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FA7BDEBAB6E9E6E5, GROUP_NAME, "count_rust_d_fa7bdebab6e9e6e5")]
    #[bench::empty(args = (0usize), setup = setup_rust_fa7bdebab6e9e6e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fa7bdebab6e9e6e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fa7bdebab6e9e6e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fa7bdebab6e9e6e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fa7bdebab6e9e6e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fa7bdebab6e9e6e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fa7bdebab6e9e6e5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fa7bdebab6e9e6e5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fa7bdebab6e9e6e5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fa7bdebab6e9e6e5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fa7bdebab6e9e6e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fa7bdebab6e9e6e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fa7bdebab6e9e6e5)]
    fn rust_fa7bdebab6e9e6e5(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fa7bdebab6e9e6e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa7bdebab6e9e6e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA7BDEBAB6E9E6E5,
        GROUP_NAME,
        "count_rust_d_fa7bdebab6e9e6e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa7bdebab6e9e6e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa7bdebab6e9e6e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa7bdebab6e9e6e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa7bdebab6e9e6e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa7bdebab6e9e6e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa7bdebab6e9e6e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa7bdebab6e9e6e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa7bdebab6e9e6e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa7bdebab6e9e6e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa7bdebab6e9e6e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa7bdebab6e9e6e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa7bdebab6e9e6e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa7bdebab6e9e6e5)]
    fn reference_fa7bdebab6e9e6e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa7bdebab6e9e6e5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_24a35ae3cd79169b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_24A35AE3CD79169B,
        GROUP_NAME,
        "count_rust_s_s_s_s_24a35ae3cd79169b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_24a35ae3cd79169b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_24a35ae3cd79169b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_24a35ae3cd79169b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_24a35ae3cd79169b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_24a35ae3cd79169b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_24a35ae3cd79169b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_24a35ae3cd79169b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_24a35ae3cd79169b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_24a35ae3cd79169b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_24a35ae3cd79169b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_24a35ae3cd79169b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_24a35ae3cd79169b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_24a35ae3cd79169b)]
    fn rust_24a35ae3cd79169b(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_24a35ae3cd79169b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_24a35ae3cd79169b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_24A35AE3CD79169B,
        GROUP_NAME,
        "count_rust_s_s_s_s_24a35ae3cd79169b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_24a35ae3cd79169b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_24a35ae3cd79169b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_24a35ae3cd79169b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_24a35ae3cd79169b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_24a35ae3cd79169b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_24a35ae3cd79169b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_24a35ae3cd79169b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_24a35ae3cd79169b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_24a35ae3cd79169b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_24a35ae3cd79169b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_24a35ae3cd79169b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_24a35ae3cd79169b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_24a35ae3cd79169b)]
    fn reference_24a35ae3cd79169b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_24a35ae3cd79169b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6bb21cd1a93f19af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6BB21CD1A93F19AF, GROUP_NAME, "count_rust_s_6bb21cd1a93f19af")]
    #[bench::empty(args = (0usize), setup = setup_rust_6bb21cd1a93f19af)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6bb21cd1a93f19af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6bb21cd1a93f19af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6bb21cd1a93f19af)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6bb21cd1a93f19af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6bb21cd1a93f19af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6bb21cd1a93f19af)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6bb21cd1a93f19af)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6bb21cd1a93f19af)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6bb21cd1a93f19af)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6bb21cd1a93f19af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6bb21cd1a93f19af)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6bb21cd1a93f19af)]
    fn rust_6bb21cd1a93f19af(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6bb21cd1a93f19af"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6bb21cd1a93f19af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6BB21CD1A93F19AF,
        GROUP_NAME,
        "count_rust_s_6bb21cd1a93f19af"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6bb21cd1a93f19af)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6bb21cd1a93f19af)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6bb21cd1a93f19af)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6bb21cd1a93f19af)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6bb21cd1a93f19af)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6bb21cd1a93f19af)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6bb21cd1a93f19af)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6bb21cd1a93f19af)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6bb21cd1a93f19af)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6bb21cd1a93f19af)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6bb21cd1a93f19af)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6bb21cd1a93f19af)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6bb21cd1a93f19af)]
    fn reference_6bb21cd1a93f19af(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6bb21cd1a93f19af"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c0aeb54a52512a86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C0AEB54A52512A86,
        GROUP_NAME,
        "count_rust_config_c0aeb54a52512a86"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c0aeb54a52512a86)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c0aeb54a52512a86)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c0aeb54a52512a86)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c0aeb54a52512a86)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c0aeb54a52512a86)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c0aeb54a52512a86)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c0aeb54a52512a86)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c0aeb54a52512a86)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c0aeb54a52512a86)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c0aeb54a52512a86)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c0aeb54a52512a86)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c0aeb54a52512a86)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c0aeb54a52512a86)]
    fn rust_c0aeb54a52512a86(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c0aeb54a52512a86"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c0aeb54a52512a86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C0AEB54A52512A86,
        GROUP_NAME,
        "count_rust_config_c0aeb54a52512a86"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c0aeb54a52512a86)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c0aeb54a52512a86)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c0aeb54a52512a86)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c0aeb54a52512a86)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c0aeb54a52512a86)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c0aeb54a52512a86)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c0aeb54a52512a86)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c0aeb54a52512a86)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c0aeb54a52512a86)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c0aeb54a52512a86)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c0aeb54a52512a86)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c0aeb54a52512a86)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c0aeb54a52512a86)]
    fn reference_c0aeb54a52512a86(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c0aeb54a52512a86"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dcd7f78f61b94e5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DCD7F78F61B94E5A,
        GROUP_NAME,
        "count_rust_d_git_d_dcd7f78f61b94e5a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dcd7f78f61b94e5a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dcd7f78f61b94e5a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dcd7f78f61b94e5a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dcd7f78f61b94e5a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dcd7f78f61b94e5a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dcd7f78f61b94e5a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dcd7f78f61b94e5a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dcd7f78f61b94e5a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dcd7f78f61b94e5a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dcd7f78f61b94e5a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dcd7f78f61b94e5a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dcd7f78f61b94e5a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dcd7f78f61b94e5a)]
    fn rust_dcd7f78f61b94e5a(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dcd7f78f61b94e5a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dcd7f78f61b94e5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DCD7F78F61B94E5A,
        GROUP_NAME,
        "count_rust_d_git_d_dcd7f78f61b94e5a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dcd7f78f61b94e5a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dcd7f78f61b94e5a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dcd7f78f61b94e5a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dcd7f78f61b94e5a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dcd7f78f61b94e5a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dcd7f78f61b94e5a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dcd7f78f61b94e5a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dcd7f78f61b94e5a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dcd7f78f61b94e5a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dcd7f78f61b94e5a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dcd7f78f61b94e5a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dcd7f78f61b94e5a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dcd7f78f61b94e5a)]
    fn reference_dcd7f78f61b94e5a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dcd7f78f61b94e5a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_112155aeb43e2dbf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_112155AEB43E2DBF, GROUP_NAME, "count_rust_w_112155aeb43e2dbf")]
    #[bench::empty(args = (0usize), setup = setup_rust_112155aeb43e2dbf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_112155aeb43e2dbf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_112155aeb43e2dbf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_112155aeb43e2dbf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_112155aeb43e2dbf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_112155aeb43e2dbf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_112155aeb43e2dbf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_112155aeb43e2dbf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_112155aeb43e2dbf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_112155aeb43e2dbf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_112155aeb43e2dbf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_112155aeb43e2dbf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_112155aeb43e2dbf)]
    fn rust_112155aeb43e2dbf(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_112155aeb43e2dbf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_112155aeb43e2dbf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_112155AEB43E2DBF,
        GROUP_NAME,
        "count_rust_w_112155aeb43e2dbf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_112155aeb43e2dbf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_112155aeb43e2dbf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_112155aeb43e2dbf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_112155aeb43e2dbf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_112155aeb43e2dbf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_112155aeb43e2dbf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_112155aeb43e2dbf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_112155aeb43e2dbf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_112155aeb43e2dbf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_112155aeb43e2dbf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_112155aeb43e2dbf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_112155aeb43e2dbf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_112155aeb43e2dbf)]
    fn reference_112155aeb43e2dbf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_112155aeb43e2dbf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1c2ef02f51ba9792(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1C2EF02F51BA9792, GROUP_NAME, "count_rust_a_s_1c2ef02f51ba9792")]
    #[bench::empty(args = (0usize), setup = setup_rust_1c2ef02f51ba9792)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1c2ef02f51ba9792)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1c2ef02f51ba9792)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1c2ef02f51ba9792)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1c2ef02f51ba9792)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1c2ef02f51ba9792)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1c2ef02f51ba9792)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1c2ef02f51ba9792)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1c2ef02f51ba9792)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1c2ef02f51ba9792)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1c2ef02f51ba9792)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1c2ef02f51ba9792)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1c2ef02f51ba9792)]
    fn rust_1c2ef02f51ba9792(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1c2ef02f51ba9792"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1c2ef02f51ba9792(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1C2EF02F51BA9792,
        GROUP_NAME,
        "count_rust_a_s_1c2ef02f51ba9792"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1c2ef02f51ba9792)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1c2ef02f51ba9792)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1c2ef02f51ba9792)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1c2ef02f51ba9792)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1c2ef02f51ba9792)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1c2ef02f51ba9792)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1c2ef02f51ba9792)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1c2ef02f51ba9792)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1c2ef02f51ba9792)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1c2ef02f51ba9792)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1c2ef02f51ba9792)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1c2ef02f51ba9792)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1c2ef02f51ba9792)]
    fn reference_1c2ef02f51ba9792(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1c2ef02f51ba9792"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aab843a048336b29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AAB843A048336B29,
        GROUP_NAME,
        "count_rust_overlay_aab843a048336b29"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aab843a048336b29)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aab843a048336b29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aab843a048336b29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aab843a048336b29)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aab843a048336b29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aab843a048336b29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aab843a048336b29)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aab843a048336b29)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aab843a048336b29)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aab843a048336b29)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aab843a048336b29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aab843a048336b29)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aab843a048336b29)]
    fn rust_aab843a048336b29(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aab843a048336b29"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aab843a048336b29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AAB843A048336B29,
        GROUP_NAME,
        "count_rust_overlay_aab843a048336b29"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aab843a048336b29)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aab843a048336b29)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aab843a048336b29)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aab843a048336b29)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aab843a048336b29)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aab843a048336b29)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aab843a048336b29)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aab843a048336b29)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aab843a048336b29)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aab843a048336b29)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aab843a048336b29)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aab843a048336b29)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aab843a048336b29)]
    fn reference_aab843a048336b29(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aab843a048336b29"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a4d99b8f153d3ad6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A4D99B8F153D3AD6, GROUP_NAME, "count_rust_d_0_9_a4d99b8f153d3ad6")]
    #[bench::empty(args = (0usize), setup = setup_rust_a4d99b8f153d3ad6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a4d99b8f153d3ad6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a4d99b8f153d3ad6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a4d99b8f153d3ad6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a4d99b8f153d3ad6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a4d99b8f153d3ad6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a4d99b8f153d3ad6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a4d99b8f153d3ad6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a4d99b8f153d3ad6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a4d99b8f153d3ad6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a4d99b8f153d3ad6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a4d99b8f153d3ad6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a4d99b8f153d3ad6)]
    fn rust_a4d99b8f153d3ad6(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a4d99b8f153d3ad6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a4d99b8f153d3ad6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A4D99B8F153D3AD6,
        GROUP_NAME,
        "count_rust_d_0_9_a4d99b8f153d3ad6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a4d99b8f153d3ad6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a4d99b8f153d3ad6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a4d99b8f153d3ad6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a4d99b8f153d3ad6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a4d99b8f153d3ad6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a4d99b8f153d3ad6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a4d99b8f153d3ad6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a4d99b8f153d3ad6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a4d99b8f153d3ad6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a4d99b8f153d3ad6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a4d99b8f153d3ad6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a4d99b8f153d3ad6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a4d99b8f153d3ad6)]
    fn reference_a4d99b8f153d3ad6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a4d99b8f153d3ad6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e1542277c3532f9d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E1542277C3532F9D,
        GROUP_NAME,
        "count_rust_a_z0_9_s_e1542277c3532f9d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e1542277c3532f9d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e1542277c3532f9d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e1542277c3532f9d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e1542277c3532f9d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e1542277c3532f9d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e1542277c3532f9d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e1542277c3532f9d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e1542277c3532f9d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e1542277c3532f9d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e1542277c3532f9d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e1542277c3532f9d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e1542277c3532f9d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e1542277c3532f9d)]
    fn rust_e1542277c3532f9d(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e1542277c3532f9d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e1542277c3532f9d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E1542277C3532F9D,
        GROUP_NAME,
        "count_rust_a_z0_9_s_e1542277c3532f9d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e1542277c3532f9d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e1542277c3532f9d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e1542277c3532f9d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e1542277c3532f9d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e1542277c3532f9d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e1542277c3532f9d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e1542277c3532f9d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e1542277c3532f9d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e1542277c3532f9d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e1542277c3532f9d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e1542277c3532f9d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e1542277c3532f9d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e1542277c3532f9d)]
    fn reference_e1542277c3532f9d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e1542277c3532f9d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_581855dc9824ac87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_581855DC9824AC87,
        GROUP_NAME,
        "count_rust_go_d_d_581855dc9824ac87"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_581855dc9824ac87)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_581855dc9824ac87)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_581855dc9824ac87)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_581855dc9824ac87)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_581855dc9824ac87)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_581855dc9824ac87)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_581855dc9824ac87)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_581855dc9824ac87)]
    #[bench::space_run(args = (8usize), setup = setup_rust_581855dc9824ac87)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_581855dc9824ac87)]
    #[bench::alternating(args = (10usize), setup = setup_rust_581855dc9824ac87)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_581855dc9824ac87)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_581855dc9824ac87)]
    fn rust_581855dc9824ac87(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_581855dc9824ac87"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_581855dc9824ac87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_581855DC9824AC87,
        GROUP_NAME,
        "count_rust_go_d_d_581855dc9824ac87"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_581855dc9824ac87)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_581855dc9824ac87)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_581855dc9824ac87)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_581855dc9824ac87)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_581855dc9824ac87)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_581855dc9824ac87)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_581855dc9824ac87)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_581855dc9824ac87)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_581855dc9824ac87)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_581855dc9824ac87)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_581855dc9824ac87)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_581855dc9824ac87)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_581855dc9824ac87)]
    fn reference_581855dc9824ac87(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_581855dc9824ac87"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_207c413780025e31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_207C413780025E31, GROUP_NAME, "count_rust_w_w_207c413780025e31")]
    #[bench::empty(args = (0usize), setup = setup_rust_207c413780025e31)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_207c413780025e31)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_207c413780025e31)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_207c413780025e31)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_207c413780025e31)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_207c413780025e31)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_207c413780025e31)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_207c413780025e31)]
    #[bench::space_run(args = (8usize), setup = setup_rust_207c413780025e31)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_207c413780025e31)]
    #[bench::alternating(args = (10usize), setup = setup_rust_207c413780025e31)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_207c413780025e31)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_207c413780025e31)]
    fn rust_207c413780025e31(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_207c413780025e31"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_207c413780025e31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_207C413780025E31,
        GROUP_NAME,
        "count_rust_w_w_207c413780025e31"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_207c413780025e31)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_207c413780025e31)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_207c413780025e31)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_207c413780025e31)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_207c413780025e31)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_207c413780025e31)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_207c413780025e31)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_207c413780025e31)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_207c413780025e31)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_207c413780025e31)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_207c413780025e31)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_207c413780025e31)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_207c413780025e31)]
    fn reference_207c413780025e31(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_207c413780025e31"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf93a6cedcb7213c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CF93A6CEDCB7213C,
        GROUP_NAME,
        "count_rust_pattern_cf93a6cedcb7213c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cf93a6cedcb7213c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf93a6cedcb7213c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf93a6cedcb7213c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf93a6cedcb7213c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf93a6cedcb7213c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf93a6cedcb7213c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf93a6cedcb7213c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf93a6cedcb7213c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf93a6cedcb7213c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf93a6cedcb7213c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf93a6cedcb7213c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf93a6cedcb7213c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf93a6cedcb7213c)]
    fn rust_cf93a6cedcb7213c(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf93a6cedcb7213c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf93a6cedcb7213c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF93A6CEDCB7213C,
        GROUP_NAME,
        "count_rust_pattern_cf93a6cedcb7213c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf93a6cedcb7213c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf93a6cedcb7213c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf93a6cedcb7213c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf93a6cedcb7213c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf93a6cedcb7213c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf93a6cedcb7213c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf93a6cedcb7213c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf93a6cedcb7213c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf93a6cedcb7213c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf93a6cedcb7213c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf93a6cedcb7213c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf93a6cedcb7213c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf93a6cedcb7213c)]
    fn reference_cf93a6cedcb7213c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf93a6cedcb7213c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3cf9f556505ba478(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3CF9F556505BA478,
        GROUP_NAME,
        "count_rust_2_s_s_s_3cf9f556505ba478"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3cf9f556505ba478)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3cf9f556505ba478)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3cf9f556505ba478)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3cf9f556505ba478)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3cf9f556505ba478)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3cf9f556505ba478)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3cf9f556505ba478)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3cf9f556505ba478)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3cf9f556505ba478)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3cf9f556505ba478)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3cf9f556505ba478)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3cf9f556505ba478)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3cf9f556505ba478)]
    fn rust_3cf9f556505ba478(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3cf9f556505ba478"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3cf9f556505ba478(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3CF9F556505BA478,
        GROUP_NAME,
        "count_rust_2_s_s_s_3cf9f556505ba478"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3cf9f556505ba478)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3cf9f556505ba478)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3cf9f556505ba478)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3cf9f556505ba478)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3cf9f556505ba478)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3cf9f556505ba478)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3cf9f556505ba478)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3cf9f556505ba478)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3cf9f556505ba478)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3cf9f556505ba478)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3cf9f556505ba478)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3cf9f556505ba478)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3cf9f556505ba478)]
    fn reference_3cf9f556505ba478(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3cf9f556505ba478"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_460a8c07c9d3b648(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_460A8C07C9D3B648,
        GROUP_NAME,
        "count_rust_x00_s_1_128_460a8c07c9d3b648"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_460a8c07c9d3b648)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_460a8c07c9d3b648)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_460a8c07c9d3b648)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_460a8c07c9d3b648)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_460a8c07c9d3b648)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_460a8c07c9d3b648)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_460a8c07c9d3b648)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_460a8c07c9d3b648)]
    #[bench::space_run(args = (8usize), setup = setup_rust_460a8c07c9d3b648)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_460a8c07c9d3b648)]
    #[bench::alternating(args = (10usize), setup = setup_rust_460a8c07c9d3b648)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_460a8c07c9d3b648)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_460a8c07c9d3b648)]
    fn rust_460a8c07c9d3b648(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_460a8c07c9d3b648"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_460a8c07c9d3b648(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_460A8C07C9D3B648,
        GROUP_NAME,
        "count_rust_x00_s_1_128_460a8c07c9d3b648"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_460a8c07c9d3b648)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_460a8c07c9d3b648)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_460a8c07c9d3b648)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_460a8c07c9d3b648)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_460a8c07c9d3b648)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_460a8c07c9d3b648)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_460a8c07c9d3b648)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_460a8c07c9d3b648)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_460a8c07c9d3b648)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_460a8c07c9d3b648)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_460a8c07c9d3b648)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_460a8c07c9d3b648)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_460a8c07c9d3b648)]
    fn reference_460a8c07c9d3b648(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_460a8c07c9d3b648"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_797c3aa9bb56ede9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_797C3AA9BB56EDE9,
        GROUP_NAME,
        "count_rust_a_f_d_64_797c3aa9bb56ede9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_797c3aa9bb56ede9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_797c3aa9bb56ede9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_797c3aa9bb56ede9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_797c3aa9bb56ede9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_797c3aa9bb56ede9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_797c3aa9bb56ede9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_797c3aa9bb56ede9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_797c3aa9bb56ede9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_797c3aa9bb56ede9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_797c3aa9bb56ede9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_797c3aa9bb56ede9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_797c3aa9bb56ede9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_797c3aa9bb56ede9)]
    fn rust_797c3aa9bb56ede9(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_797c3aa9bb56ede9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_797c3aa9bb56ede9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_797C3AA9BB56EDE9,
        GROUP_NAME,
        "count_rust_a_f_d_64_797c3aa9bb56ede9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_797c3aa9bb56ede9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_797c3aa9bb56ede9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_797c3aa9bb56ede9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_797c3aa9bb56ede9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_797c3aa9bb56ede9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_797c3aa9bb56ede9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_797c3aa9bb56ede9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_797c3aa9bb56ede9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_797c3aa9bb56ede9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_797c3aa9bb56ede9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_797c3aa9bb56ede9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_797c3aa9bb56ede9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_797c3aa9bb56ede9)]
    fn reference_797c3aa9bb56ede9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_797c3aa9bb56ede9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eeeb8140724f0464(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EEEB8140724F0464, GROUP_NAME, "count_rust_d_12_eeeb8140724f0464")]
    #[bench::empty(args = (0usize), setup = setup_rust_eeeb8140724f0464)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eeeb8140724f0464)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eeeb8140724f0464)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eeeb8140724f0464)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eeeb8140724f0464)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eeeb8140724f0464)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eeeb8140724f0464)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eeeb8140724f0464)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eeeb8140724f0464)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eeeb8140724f0464)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eeeb8140724f0464)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eeeb8140724f0464)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eeeb8140724f0464)]
    fn rust_eeeb8140724f0464(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eeeb8140724f0464"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eeeb8140724f0464(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EEEB8140724F0464,
        GROUP_NAME,
        "count_rust_d_12_eeeb8140724f0464"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eeeb8140724f0464)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eeeb8140724f0464)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eeeb8140724f0464)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eeeb8140724f0464)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eeeb8140724f0464)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eeeb8140724f0464)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eeeb8140724f0464)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eeeb8140724f0464)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eeeb8140724f0464)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eeeb8140724f0464)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eeeb8140724f0464)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eeeb8140724f0464)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eeeb8140724f0464)]
    fn reference_eeeb8140724f0464(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eeeb8140724f0464"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_50a1cc1fe9cef664(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_50A1CC1FE9CEF664,
        GROUP_NAME,
        "count_rust_d_4_d_2_50a1cc1fe9cef664"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_50a1cc1fe9cef664)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_50a1cc1fe9cef664)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_50a1cc1fe9cef664)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_50a1cc1fe9cef664)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_50a1cc1fe9cef664)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_50a1cc1fe9cef664)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_50a1cc1fe9cef664)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_50a1cc1fe9cef664)]
    #[bench::space_run(args = (8usize), setup = setup_rust_50a1cc1fe9cef664)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_50a1cc1fe9cef664)]
    #[bench::alternating(args = (10usize), setup = setup_rust_50a1cc1fe9cef664)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_50a1cc1fe9cef664)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_50a1cc1fe9cef664)]
    fn rust_50a1cc1fe9cef664(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_50a1cc1fe9cef664"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_50a1cc1fe9cef664(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_50A1CC1FE9CEF664,
        GROUP_NAME,
        "count_rust_d_4_d_2_50a1cc1fe9cef664"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_50a1cc1fe9cef664)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_50a1cc1fe9cef664)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_50a1cc1fe9cef664)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_50a1cc1fe9cef664)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_50a1cc1fe9cef664)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_50a1cc1fe9cef664)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_50a1cc1fe9cef664)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_50a1cc1fe9cef664)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_50a1cc1fe9cef664)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_50a1cc1fe9cef664)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_50a1cc1fe9cef664)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_50a1cc1fe9cef664)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_50a1cc1fe9cef664)]
    fn reference_50a1cc1fe9cef664(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_50a1cc1fe9cef664"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dbbe0d04f3701b6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DBBE0D04F3701B6D,
        GROUP_NAME,
        "count_rust_i_da_f_8_dbbe0d04f3701b6d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dbbe0d04f3701b6d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dbbe0d04f3701b6d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dbbe0d04f3701b6d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dbbe0d04f3701b6d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dbbe0d04f3701b6d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dbbe0d04f3701b6d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dbbe0d04f3701b6d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dbbe0d04f3701b6d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dbbe0d04f3701b6d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dbbe0d04f3701b6d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dbbe0d04f3701b6d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dbbe0d04f3701b6d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dbbe0d04f3701b6d)]
    fn rust_dbbe0d04f3701b6d(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dbbe0d04f3701b6d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dbbe0d04f3701b6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DBBE0D04F3701B6D,
        GROUP_NAME,
        "count_rust_i_da_f_8_dbbe0d04f3701b6d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dbbe0d04f3701b6d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dbbe0d04f3701b6d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dbbe0d04f3701b6d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dbbe0d04f3701b6d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dbbe0d04f3701b6d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dbbe0d04f3701b6d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dbbe0d04f3701b6d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dbbe0d04f3701b6d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dbbe0d04f3701b6d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dbbe0d04f3701b6d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dbbe0d04f3701b6d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dbbe0d04f3701b6d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dbbe0d04f3701b6d)]
    fn reference_dbbe0d04f3701b6d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dbbe0d04f3701b6d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f6714ec7dc6c7647(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F6714EC7DC6C7647,
        GROUP_NAME,
        "count_rust_d_4_d_2_f6714ec7dc6c7647"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f6714ec7dc6c7647)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f6714ec7dc6c7647)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f6714ec7dc6c7647)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f6714ec7dc6c7647)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f6714ec7dc6c7647)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f6714ec7dc6c7647)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f6714ec7dc6c7647)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f6714ec7dc6c7647)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f6714ec7dc6c7647)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f6714ec7dc6c7647)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f6714ec7dc6c7647)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f6714ec7dc6c7647)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f6714ec7dc6c7647)]
    fn rust_f6714ec7dc6c7647(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f6714ec7dc6c7647"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f6714ec7dc6c7647(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F6714EC7DC6C7647,
        GROUP_NAME,
        "count_rust_d_4_d_2_f6714ec7dc6c7647"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f6714ec7dc6c7647)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f6714ec7dc6c7647)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f6714ec7dc6c7647)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f6714ec7dc6c7647)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f6714ec7dc6c7647)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f6714ec7dc6c7647)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f6714ec7dc6c7647)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f6714ec7dc6c7647)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f6714ec7dc6c7647)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f6714ec7dc6c7647)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f6714ec7dc6c7647)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f6714ec7dc6c7647)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f6714ec7dc6c7647)]
    fn reference_f6714ec7dc6c7647(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f6714ec7dc6c7647"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0f0969d64e748173(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0F0969D64E748173,
        GROUP_NAME,
        "count_rust_d_4_d_2_0f0969d64e748173"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0f0969d64e748173)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0f0969d64e748173)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0f0969d64e748173)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0f0969d64e748173)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0f0969d64e748173)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0f0969d64e748173)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0f0969d64e748173)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0f0969d64e748173)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0f0969d64e748173)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0f0969d64e748173)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0f0969d64e748173)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0f0969d64e748173)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0f0969d64e748173)]
    fn rust_0f0969d64e748173(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0f0969d64e748173"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f0969d64e748173(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F0969D64E748173,
        GROUP_NAME,
        "count_rust_d_4_d_2_0f0969d64e748173"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f0969d64e748173)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f0969d64e748173)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f0969d64e748173)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f0969d64e748173)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f0969d64e748173)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f0969d64e748173)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f0969d64e748173)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f0969d64e748173)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f0969d64e748173)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f0969d64e748173)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f0969d64e748173)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f0969d64e748173)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f0969d64e748173)]
    fn reference_0f0969d64e748173(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f0969d64e748173"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c245a683ad248b8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C245A683AD248B8E,
        GROUP_NAME,
        "count_rust_d_4_d_2_c245a683ad248b8e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c245a683ad248b8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c245a683ad248b8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c245a683ad248b8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c245a683ad248b8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c245a683ad248b8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c245a683ad248b8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c245a683ad248b8e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c245a683ad248b8e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c245a683ad248b8e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c245a683ad248b8e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c245a683ad248b8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c245a683ad248b8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c245a683ad248b8e)]
    fn rust_c245a683ad248b8e(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c245a683ad248b8e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c245a683ad248b8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C245A683AD248B8E,
        GROUP_NAME,
        "count_rust_d_4_d_2_c245a683ad248b8e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c245a683ad248b8e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c245a683ad248b8e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c245a683ad248b8e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c245a683ad248b8e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c245a683ad248b8e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c245a683ad248b8e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c245a683ad248b8e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c245a683ad248b8e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c245a683ad248b8e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c245a683ad248b8e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c245a683ad248b8e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c245a683ad248b8e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c245a683ad248b8e)]
    fn reference_c245a683ad248b8e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c245a683ad248b8e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e6f7420767cf3aa9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E6F7420767CF3AA9,
        GROUP_NAME,
        "count_rust_s_cpu_d_s_e6f7420767cf3aa9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e6f7420767cf3aa9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e6f7420767cf3aa9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e6f7420767cf3aa9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e6f7420767cf3aa9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e6f7420767cf3aa9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e6f7420767cf3aa9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e6f7420767cf3aa9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e6f7420767cf3aa9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e6f7420767cf3aa9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e6f7420767cf3aa9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e6f7420767cf3aa9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e6f7420767cf3aa9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e6f7420767cf3aa9)]
    fn rust_e6f7420767cf3aa9(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e6f7420767cf3aa9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e6f7420767cf3aa9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E6F7420767CF3AA9,
        GROUP_NAME,
        "count_rust_s_cpu_d_s_e6f7420767cf3aa9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e6f7420767cf3aa9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e6f7420767cf3aa9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e6f7420767cf3aa9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e6f7420767cf3aa9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e6f7420767cf3aa9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e6f7420767cf3aa9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e6f7420767cf3aa9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e6f7420767cf3aa9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e6f7420767cf3aa9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e6f7420767cf3aa9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e6f7420767cf3aa9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e6f7420767cf3aa9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e6f7420767cf3aa9)]
    fn reference_e6f7420767cf3aa9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e6f7420767cf3aa9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1825967c5d66c28e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1825967C5D66C28E,
        GROUP_NAME,
        "count_rust_i_s_0_9_1825967c5d66c28e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1825967c5d66c28e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1825967c5d66c28e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1825967c5d66c28e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1825967c5d66c28e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1825967c5d66c28e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1825967c5d66c28e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1825967c5d66c28e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1825967c5d66c28e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1825967c5d66c28e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1825967c5d66c28e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1825967c5d66c28e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1825967c5d66c28e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1825967c5d66c28e)]
    fn rust_1825967c5d66c28e(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1825967c5d66c28e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1825967c5d66c28e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1825967C5D66C28E,
        GROUP_NAME,
        "count_rust_i_s_0_9_1825967c5d66c28e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1825967c5d66c28e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1825967c5d66c28e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1825967c5d66c28e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1825967c5d66c28e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1825967c5d66c28e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1825967c5d66c28e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1825967c5d66c28e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1825967c5d66c28e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1825967c5d66c28e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1825967c5d66c28e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1825967c5d66c28e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1825967c5d66c28e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1825967c5d66c28e)]
    fn reference_1825967c5d66c28e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1825967c5d66c28e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_12a450e441c6bbe3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_12A450E441C6BBE3,
        GROUP_NAME,
        "count_rust_s_0_9_s_12a450e441c6bbe3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_12a450e441c6bbe3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_12a450e441c6bbe3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_12a450e441c6bbe3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_12a450e441c6bbe3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_12a450e441c6bbe3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_12a450e441c6bbe3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_12a450e441c6bbe3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_12a450e441c6bbe3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_12a450e441c6bbe3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_12a450e441c6bbe3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_12a450e441c6bbe3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_12a450e441c6bbe3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_12a450e441c6bbe3)]
    fn rust_12a450e441c6bbe3(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_12a450e441c6bbe3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_12a450e441c6bbe3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_12A450E441C6BBE3,
        GROUP_NAME,
        "count_rust_s_0_9_s_12a450e441c6bbe3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_12a450e441c6bbe3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_12a450e441c6bbe3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_12a450e441c6bbe3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_12a450e441c6bbe3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_12a450e441c6bbe3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_12a450e441c6bbe3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_12a450e441c6bbe3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_12a450e441c6bbe3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_12a450e441c6bbe3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_12a450e441c6bbe3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_12a450e441c6bbe3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_12a450e441c6bbe3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_12a450e441c6bbe3)]
    fn reference_12a450e441c6bbe3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_12a450e441c6bbe3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a550cd6e4c1f8394(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A550CD6E4C1F8394,
        GROUP_NAME,
        "count_rust_s_w_s_w_a550cd6e4c1f8394"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a550cd6e4c1f8394)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a550cd6e4c1f8394)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a550cd6e4c1f8394)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a550cd6e4c1f8394)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a550cd6e4c1f8394)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a550cd6e4c1f8394)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a550cd6e4c1f8394)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a550cd6e4c1f8394)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a550cd6e4c1f8394)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a550cd6e4c1f8394)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a550cd6e4c1f8394)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a550cd6e4c1f8394)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a550cd6e4c1f8394)]
    fn rust_a550cd6e4c1f8394(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a550cd6e4c1f8394"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a550cd6e4c1f8394(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A550CD6E4C1F8394,
        GROUP_NAME,
        "count_rust_s_w_s_w_a550cd6e4c1f8394"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a550cd6e4c1f8394)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a550cd6e4c1f8394)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a550cd6e4c1f8394)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a550cd6e4c1f8394)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a550cd6e4c1f8394)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a550cd6e4c1f8394)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a550cd6e4c1f8394)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a550cd6e4c1f8394)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a550cd6e4c1f8394)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a550cd6e4c1f8394)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a550cd6e4c1f8394)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a550cd6e4c1f8394)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a550cd6e4c1f8394)]
    fn reference_a550cd6e4c1f8394(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a550cd6e4c1f8394"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fd85413e1683b9a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FD85413E1683B9A0,
        GROUP_NAME,
        "count_rust_s_d_s_d_fd85413e1683b9a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fd85413e1683b9a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fd85413e1683b9a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fd85413e1683b9a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fd85413e1683b9a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fd85413e1683b9a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fd85413e1683b9a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fd85413e1683b9a0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fd85413e1683b9a0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fd85413e1683b9a0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fd85413e1683b9a0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fd85413e1683b9a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fd85413e1683b9a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fd85413e1683b9a0)]
    fn rust_fd85413e1683b9a0(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fd85413e1683b9a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fd85413e1683b9a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FD85413E1683B9A0,
        GROUP_NAME,
        "count_rust_s_d_s_d_fd85413e1683b9a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fd85413e1683b9a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fd85413e1683b9a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fd85413e1683b9a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fd85413e1683b9a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fd85413e1683b9a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fd85413e1683b9a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fd85413e1683b9a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fd85413e1683b9a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fd85413e1683b9a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fd85413e1683b9a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fd85413e1683b9a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fd85413e1683b9a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fd85413e1683b9a0)]
    fn reference_fd85413e1683b9a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fd85413e1683b9a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bcf9c66fa2e2f42a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BCF9C66FA2E2F42A,
        GROUP_NAME,
        "count_rust_s_d_s_s_bcf9c66fa2e2f42a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bcf9c66fa2e2f42a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bcf9c66fa2e2f42a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bcf9c66fa2e2f42a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bcf9c66fa2e2f42a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bcf9c66fa2e2f42a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bcf9c66fa2e2f42a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bcf9c66fa2e2f42a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bcf9c66fa2e2f42a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bcf9c66fa2e2f42a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bcf9c66fa2e2f42a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bcf9c66fa2e2f42a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bcf9c66fa2e2f42a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bcf9c66fa2e2f42a)]
    fn rust_bcf9c66fa2e2f42a(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bcf9c66fa2e2f42a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bcf9c66fa2e2f42a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BCF9C66FA2E2F42A,
        GROUP_NAME,
        "count_rust_s_d_s_s_bcf9c66fa2e2f42a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bcf9c66fa2e2f42a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bcf9c66fa2e2f42a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bcf9c66fa2e2f42a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bcf9c66fa2e2f42a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bcf9c66fa2e2f42a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bcf9c66fa2e2f42a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bcf9c66fa2e2f42a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bcf9c66fa2e2f42a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bcf9c66fa2e2f42a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bcf9c66fa2e2f42a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bcf9c66fa2e2f42a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bcf9c66fa2e2f42a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bcf9c66fa2e2f42a)]
    fn reference_bcf9c66fa2e2f42a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bcf9c66fa2e2f42a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9b50249855e8f300(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9B50249855E8F300,
        GROUP_NAME,
        "count_rust_s_w_s_s_9b50249855e8f300"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9b50249855e8f300)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9b50249855e8f300)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9b50249855e8f300)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9b50249855e8f300)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9b50249855e8f300)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9b50249855e8f300)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9b50249855e8f300)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9b50249855e8f300)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9b50249855e8f300)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9b50249855e8f300)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9b50249855e8f300)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9b50249855e8f300)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9b50249855e8f300)]
    fn rust_9b50249855e8f300(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9b50249855e8f300"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9b50249855e8f300(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9B50249855E8F300,
        GROUP_NAME,
        "count_rust_s_w_s_s_9b50249855e8f300"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9b50249855e8f300)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9b50249855e8f300)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9b50249855e8f300)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9b50249855e8f300)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9b50249855e8f300)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9b50249855e8f300)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9b50249855e8f300)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9b50249855e8f300)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9b50249855e8f300)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9b50249855e8f300)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9b50249855e8f300)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9b50249855e8f300)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9b50249855e8f300)]
    fn reference_9b50249855e8f300(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9b50249855e8f300"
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
                criterion::BenchmarkId::new(RUST_E63A269ADF61010C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e63a269adf61010c(regime);
                    bencher.iter(|| rust_e63a269adf61010c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E63A269ADF61010C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e63a269adf61010c(regime);
                    bencher.iter(|| reference_e63a269adf61010c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F134151848F54965.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f134151848f54965(regime);
                    bencher.iter(|| rust_f134151848f54965(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F134151848F54965.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f134151848f54965(regime);
                    bencher.iter(|| reference_f134151848f54965(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F3E4080667082FC3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f3e4080667082fc3(regime);
                    bencher.iter(|| rust_f3e4080667082fc3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F3E4080667082FC3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f3e4080667082fc3(regime);
                    bencher.iter(|| reference_f3e4080667082fc3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FA7BDEBAB6E9E6E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fa7bdebab6e9e6e5(regime);
                    bencher.iter(|| rust_fa7bdebab6e9e6e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA7BDEBAB6E9E6E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa7bdebab6e9e6e5(regime);
                    bencher.iter(|| reference_fa7bdebab6e9e6e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_24A35AE3CD79169B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_24a35ae3cd79169b(regime);
                    bencher.iter(|| rust_24a35ae3cd79169b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_24A35AE3CD79169B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_24a35ae3cd79169b(regime);
                    bencher.iter(|| reference_24a35ae3cd79169b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6BB21CD1A93F19AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6bb21cd1a93f19af(regime);
                    bencher.iter(|| rust_6bb21cd1a93f19af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6BB21CD1A93F19AF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6bb21cd1a93f19af(regime);
                    bencher.iter(|| reference_6bb21cd1a93f19af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C0AEB54A52512A86.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c0aeb54a52512a86(regime);
                    bencher.iter(|| rust_c0aeb54a52512a86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C0AEB54A52512A86.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c0aeb54a52512a86(regime);
                    bencher.iter(|| reference_c0aeb54a52512a86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DCD7F78F61B94E5A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dcd7f78f61b94e5a(regime);
                    bencher.iter(|| rust_dcd7f78f61b94e5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DCD7F78F61B94E5A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dcd7f78f61b94e5a(regime);
                    bencher.iter(|| reference_dcd7f78f61b94e5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_112155AEB43E2DBF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_112155aeb43e2dbf(regime);
                    bencher.iter(|| rust_112155aeb43e2dbf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_112155AEB43E2DBF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_112155aeb43e2dbf(regime);
                    bencher.iter(|| reference_112155aeb43e2dbf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1C2EF02F51BA9792.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1c2ef02f51ba9792(regime);
                    bencher.iter(|| rust_1c2ef02f51ba9792(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1C2EF02F51BA9792.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1c2ef02f51ba9792(regime);
                    bencher.iter(|| reference_1c2ef02f51ba9792(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AAB843A048336B29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aab843a048336b29(regime);
                    bencher.iter(|| rust_aab843a048336b29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AAB843A048336B29.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aab843a048336b29(regime);
                    bencher.iter(|| reference_aab843a048336b29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A4D99B8F153D3AD6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a4d99b8f153d3ad6(regime);
                    bencher.iter(|| rust_a4d99b8f153d3ad6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A4D99B8F153D3AD6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a4d99b8f153d3ad6(regime);
                    bencher.iter(|| reference_a4d99b8f153d3ad6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E1542277C3532F9D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e1542277c3532f9d(regime);
                    bencher.iter(|| rust_e1542277c3532f9d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E1542277C3532F9D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e1542277c3532f9d(regime);
                    bencher.iter(|| reference_e1542277c3532f9d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_581855DC9824AC87.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_581855dc9824ac87(regime);
                    bencher.iter(|| rust_581855dc9824ac87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_581855DC9824AC87.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_581855dc9824ac87(regime);
                    bencher.iter(|| reference_581855dc9824ac87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_207C413780025E31.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_207c413780025e31(regime);
                    bencher.iter(|| rust_207c413780025e31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_207C413780025E31.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_207c413780025e31(regime);
                    bencher.iter(|| reference_207c413780025e31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF93A6CEDCB7213C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf93a6cedcb7213c(regime);
                    bencher.iter(|| rust_cf93a6cedcb7213c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF93A6CEDCB7213C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf93a6cedcb7213c(regime);
                    bencher.iter(|| reference_cf93a6cedcb7213c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3CF9F556505BA478.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3cf9f556505ba478(regime);
                    bencher.iter(|| rust_3cf9f556505ba478(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3CF9F556505BA478.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3cf9f556505ba478(regime);
                    bencher.iter(|| reference_3cf9f556505ba478(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_460A8C07C9D3B648.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_460a8c07c9d3b648(regime);
                    bencher.iter(|| rust_460a8c07c9d3b648(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_460A8C07C9D3B648.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_460a8c07c9d3b648(regime);
                    bencher.iter(|| reference_460a8c07c9d3b648(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_797C3AA9BB56EDE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_797c3aa9bb56ede9(regime);
                    bencher.iter(|| rust_797c3aa9bb56ede9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_797C3AA9BB56EDE9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_797c3aa9bb56ede9(regime);
                    bencher.iter(|| reference_797c3aa9bb56ede9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EEEB8140724F0464.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eeeb8140724f0464(regime);
                    bencher.iter(|| rust_eeeb8140724f0464(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EEEB8140724F0464.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eeeb8140724f0464(regime);
                    bencher.iter(|| reference_eeeb8140724f0464(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_50A1CC1FE9CEF664.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_50a1cc1fe9cef664(regime);
                    bencher.iter(|| rust_50a1cc1fe9cef664(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_50A1CC1FE9CEF664.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_50a1cc1fe9cef664(regime);
                    bencher.iter(|| reference_50a1cc1fe9cef664(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DBBE0D04F3701B6D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dbbe0d04f3701b6d(regime);
                    bencher.iter(|| rust_dbbe0d04f3701b6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DBBE0D04F3701B6D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dbbe0d04f3701b6d(regime);
                    bencher.iter(|| reference_dbbe0d04f3701b6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F6714EC7DC6C7647.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f6714ec7dc6c7647(regime);
                    bencher.iter(|| rust_f6714ec7dc6c7647(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F6714EC7DC6C7647.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f6714ec7dc6c7647(regime);
                    bencher.iter(|| reference_f6714ec7dc6c7647(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0F0969D64E748173.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0f0969d64e748173(regime);
                    bencher.iter(|| rust_0f0969d64e748173(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F0969D64E748173.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f0969d64e748173(regime);
                    bencher.iter(|| reference_0f0969d64e748173(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C245A683AD248B8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c245a683ad248b8e(regime);
                    bencher.iter(|| rust_c245a683ad248b8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C245A683AD248B8E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c245a683ad248b8e(regime);
                    bencher.iter(|| reference_c245a683ad248b8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E6F7420767CF3AA9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e6f7420767cf3aa9(regime);
                    bencher.iter(|| rust_e6f7420767cf3aa9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E6F7420767CF3AA9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e6f7420767cf3aa9(regime);
                    bencher.iter(|| reference_e6f7420767cf3aa9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1825967C5D66C28E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1825967c5d66c28e(regime);
                    bencher.iter(|| rust_1825967c5d66c28e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1825967C5D66C28E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1825967c5d66c28e(regime);
                    bencher.iter(|| reference_1825967c5d66c28e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_12A450E441C6BBE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_12a450e441c6bbe3(regime);
                    bencher.iter(|| rust_12a450e441c6bbe3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_12A450E441C6BBE3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_12a450e441c6bbe3(regime);
                    bencher.iter(|| reference_12a450e441c6bbe3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A550CD6E4C1F8394.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a550cd6e4c1f8394(regime);
                    bencher.iter(|| rust_a550cd6e4c1f8394(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A550CD6E4C1F8394.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a550cd6e4c1f8394(regime);
                    bencher.iter(|| reference_a550cd6e4c1f8394(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FD85413E1683B9A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fd85413e1683b9a0(regime);
                    bencher.iter(|| rust_fd85413e1683b9a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FD85413E1683B9A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fd85413e1683b9a0(regime);
                    bencher.iter(|| reference_fd85413e1683b9a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BCF9C66FA2E2F42A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bcf9c66fa2e2f42a(regime);
                    bencher.iter(|| rust_bcf9c66fa2e2f42a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BCF9C66FA2E2F42A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bcf9c66fa2e2f42a(regime);
                    bencher.iter(|| reference_bcf9c66fa2e2f42a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9B50249855E8F300.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9b50249855e8f300(regime);
                    bencher.iter(|| rust_9b50249855e8f300(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9B50249855E8F300.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9b50249855e8f300(regime);
                    bencher.iter(|| reference_9b50249855e8f300(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_E63A269ADF61010C , REFERENCE_E63A269ADF61010C , RUST_F134151848F54965 , REFERENCE_F134151848F54965 , RUST_F3E4080667082FC3 , REFERENCE_F3E4080667082FC3 , RUST_FA7BDEBAB6E9E6E5 , REFERENCE_FA7BDEBAB6E9E6E5 , RUST_24A35AE3CD79169B , REFERENCE_24A35AE3CD79169B , RUST_6BB21CD1A93F19AF , REFERENCE_6BB21CD1A93F19AF , RUST_C0AEB54A52512A86 , REFERENCE_C0AEB54A52512A86 , RUST_DCD7F78F61B94E5A , REFERENCE_DCD7F78F61B94E5A , RUST_112155AEB43E2DBF , REFERENCE_112155AEB43E2DBF , RUST_1C2EF02F51BA9792 , REFERENCE_1C2EF02F51BA9792 , RUST_AAB843A048336B29 , REFERENCE_AAB843A048336B29 , RUST_A4D99B8F153D3AD6 , REFERENCE_A4D99B8F153D3AD6 , RUST_E1542277C3532F9D , REFERENCE_E1542277C3532F9D , RUST_581855DC9824AC87 , REFERENCE_581855DC9824AC87 , RUST_207C413780025E31 , REFERENCE_207C413780025E31 , RUST_CF93A6CEDCB7213C , REFERENCE_CF93A6CEDCB7213C , RUST_3CF9F556505BA478 , REFERENCE_3CF9F556505BA478 , RUST_460A8C07C9D3B648 , REFERENCE_460A8C07C9D3B648 , RUST_797C3AA9BB56EDE9 , REFERENCE_797C3AA9BB56EDE9 , RUST_EEEB8140724F0464 , REFERENCE_EEEB8140724F0464 , RUST_50A1CC1FE9CEF664 , REFERENCE_50A1CC1FE9CEF664 , RUST_DBBE0D04F3701B6D , REFERENCE_DBBE0D04F3701B6D , RUST_F6714EC7DC6C7647 , REFERENCE_F6714EC7DC6C7647 , RUST_0F0969D64E748173 , REFERENCE_0F0969D64E748173 , RUST_C245A683AD248B8E , REFERENCE_C245A683AD248B8E , RUST_E6F7420767CF3AA9 , REFERENCE_E6F7420767CF3AA9 , RUST_1825967C5D66C28E , REFERENCE_1825967C5D66C28E , RUST_12A450E441C6BBE3 , REFERENCE_12A450E441C6BBE3 , RUST_A550CD6E4C1F8394 , REFERENCE_A550CD6E4C1F8394 , RUST_FD85413E1683B9A0 , REFERENCE_FD85413E1683B9A0 , RUST_BCF9C66FA2E2F42A , REFERENCE_BCF9C66FA2E2F42A , RUST_9B50249855E8F300 , REFERENCE_9B50249855E8F300] , } , } ,);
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
