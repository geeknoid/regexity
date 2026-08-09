//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_unicode_anchored_005";
regexity::regex!(Native0, "^[-+]?\\d+$", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^[-+]?\\d+$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^[-+]?\\d*\\.\\d+$", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^[-+]?\\d*\\.\\d+$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^\\w{0,2}$", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^\\w{0,2}$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^[^<>*%&:\\\\/?]{0,127}[^.<>*%&:\\\\/?]$",
    dialect = Go
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "^[^<>*%&:\\\\/?]{0,127}[^.<>*%&:\\\\/?]$",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^\\s{0,3}:[^:\\s][^:\\n]*:", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^\\s{0,3}:[^:\\s][^:\\n]*:", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^v?(\\d+)\\.(\\d+)\\.(\\d+)$", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^v?(\\d+)\\.(\\d+)\\.(\\d+)$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^/?dashboards/[^/]+$", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^/?dashboards/[^/]+$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^/?plugins/[^/]+$", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^/?plugins/[^/]+$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^/?plugins/[^/]+/versions$", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^/?plugins/[^/]+/versions$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^/?plugins/[^/]+/entitlement$", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^/?plugins/[^/]+/entitlement$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^/?plugins/[^/]+/versions/[^/]+$", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^/?plugins/[^/]+/versions/[^/]+$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^/?plugins/[^/]+/versions/[^/]+/insights$",
    dialect = Go
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^/?plugins/[^/]+/versions/[^/]+/insights$",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^/?plugins/[^/]+/versions/[^/]+/images/.+$",
    dialect = Go
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^/?plugins/[^/]+/versions/[^/]+/images/.+$",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^/?plugins/[^/]+/versions/[^/]+/logos/[^/]+$",
    dialect = Go
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^/?plugins/[^/]+/versions/[^/]+/logos/[^/]+$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^\"?version:?\"?\\s+\"?(?P<version>[^\"]+)\"?",
    dialect = Go
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^\"?version:?\"?\\s+\"?(?P<version>[^\"]+)\"?",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "(?is)^SELECT\\s+(.*)$", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "(?is)^SELECT\\s+(.*)$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "(?i)^Serial Number:\\s+(.*)$", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "(?i)^Serial Number:\\s+(.*)$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^[^\\./\\\\][^/\\\\]+$", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^[^\\./\\\\][^/\\\\]+$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^[^\\s›●\\w]\\s+Working\\s+\\([^)]*\\bto interrupt\\)\\s*$",
    dialect = Go
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^[^\\s›●\\w]\\s+Working\\s+\\([^)]*\\bto interrupt\\)\\s*$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "\\A[[:alnum:]\\x{00A9}-\\x{1f9ff}_][[:alnum:]\\p{Pd}\\x{00A9}-\\x{1f9ff}_\\.]*\\z",
    dialect = Go
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "\\A[[:alnum:]\\x{00A9}-\\x{1f9ff}_][[:alnum:]\\p{Pd}\\x{00A9}-\\x{1f9ff}_\\.]*\\z",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^[\\da-zA-Z][-.\\w]*$", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^[\\da-zA-Z][-.\\w]*$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^[\\p{L}_][\\p{L}\\p{Nd}@#$_]*$", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^[\\p{L}_][\\p{L}\\p{Nd}@#$_]*$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "(?i)^[A-Z_][A-Z0-9_]*$", dialect = Go);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "(?i)^[A-Z_][A-Z0-9_]*$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^[^\\\\/:\\*\\?\"<>|\\.][^\\\\/:\\*\\?\"<>|]{0,14}$",
    dialect = Go
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^[^\\\\/:\\*\\?\"<>|\\.][^\\\\/:\\*\\?\"<>|]{0,14}$",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^Get(.+EventAttributes)$", dialect = Go);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^Get(.+EventAttributes)$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^v(\\d+\\.\\d+\\.\\d+)", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^v(\\d+\\.\\d+\\.\\d+)", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^\\[(\\w{3} \\w{3} +\\d{1,2} \\d{2}:\\d{2}:\\d{2} \\d{4})\\] ",
    dialect = Go
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^\\[(\\w{3} \\w{3} +\\d{1,2} \\d{2}:\\d{2}:\\d{2} \\d{4})\\] ",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^zk_(\\w[\\w\\.\\-]*)\\s+([\\w\\.\\-]+)",
    dialect = Go
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^zk_(\\w[\\w\\.\\-]*)\\s+([\\w\\.\\-]+)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^parameter(/.*)", dialect = Go);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^parameter(/.*)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "^Missing character: There is no (.+?) in font (.+?)!?$",
    dialect = Go
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "^Missing character: There is no (.+?) in font (.+?)!?$",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^RCLONE_CONFIG_(.+?)_TYPE=(.+)$", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^RCLONE_CONFIG_(.+?)_TYPE=(.+)$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^gpg: ([a-zA-Z]+) signature from \"([^\"]+)\" \\[([a-zA-Z]+)\\]$",
    dialect = Go
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "^gpg: ([a-zA-Z]+) signature from \"([^\"]+)\" \\[([a-zA-Z]+)\\]$",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 10991usize,
        id: "ac3531297873ebcd",
        pattern: "^[-+]?\\d+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/parser/pageparser/item.go",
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
        index: 10990usize,
        id: "8c3e050bca2f2a01",
        pattern: "^[-+]?\\d*\\.\\d+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/parser/pageparser/item.go",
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
        index: 12316usize,
        id: "97634760c72e301c",
        pattern: "^\\w{0,2}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/markup/sanitizer_default.go",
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
        index: 15889usize,
        id: "616a74caca55dfdf",
        pattern: "^[^<>*%&:\\\\/?]{0,127}[^.<>*%&:\\\\/?]$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/terraform-provider-azurerm/blob/5ca05159fefa703288a5eeeabcd8bbac690c4bd9/internal/services/synapse/validate/firewall_rule_name.go#L13",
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
        index: 16541usize,
        id: "025b98d614c48440",
        pattern: "^\\s{0,3}:[^:\\s][^:\\n]*:",
        engine: "Go regexp (RE2)",
        url: "https://github.com/vale-cli/vale/blob/5d338235328cccff03a0758d0bc692f35428bed8/internal/lint/myst.go#L55",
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
        index: 12920usize,
        id: "3d154af0be32d4a6",
        pattern: "^v?(\\d+)\\.(\\d+)\\.(\\d+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cli/cli/blob/cc831722b71c3fc1603e6473bd1d9da27c0605e5/pkg/cmd/skills/publish/publish.go",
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
        index: 15633usize,
        id: "416efa155ec07591",
        pattern: "^/?dashboards/[^/]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/grafana/grafana/blob/5e3a02f81d2aadf4bf24fe49ed97d872556f5bf9/pkg/api/grafana_com_proxy.go#L29",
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
        index: 15625usize,
        id: "ef0b4de0c958692c",
        pattern: "^/?plugins/[^/]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/grafana/grafana/blob/5e3a02f81d2aadf4bf24fe49ed97d872556f5bf9/pkg/api/grafana_com_proxy.go#L21",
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
        index: 15627usize,
        id: "163d4e800ab6b4f0",
        pattern: "^/?plugins/[^/]+/versions$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/grafana/grafana/blob/5e3a02f81d2aadf4bf24fe49ed97d872556f5bf9/pkg/api/grafana_com_proxy.go#L23",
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
        index: 15626usize,
        id: "c2094834368824b4",
        pattern: "^/?plugins/[^/]+/entitlement$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/grafana/grafana/blob/5e3a02f81d2aadf4bf24fe49ed97d872556f5bf9/pkg/api/grafana_com_proxy.go#L22",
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
        index: 15628usize,
        id: "4790fffdac1ea4df",
        pattern: "^/?plugins/[^/]+/versions/[^/]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/grafana/grafana/blob/5e3a02f81d2aadf4bf24fe49ed97d872556f5bf9/pkg/api/grafana_com_proxy.go#L24",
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
        index: 15631usize,
        id: "8f702c81f1dde039",
        pattern: "^/?plugins/[^/]+/versions/[^/]+/insights$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/grafana/grafana/blob/5e3a02f81d2aadf4bf24fe49ed97d872556f5bf9/pkg/api/grafana_com_proxy.go#L27",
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
        index: 15630usize,
        id: "1445b724ebc82902",
        pattern: "^/?plugins/[^/]+/versions/[^/]+/images/.+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/grafana/grafana/blob/5e3a02f81d2aadf4bf24fe49ed97d872556f5bf9/pkg/api/grafana_com_proxy.go#L26",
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
        index: 15629usize,
        id: "90375d2282fff7ad",
        pattern: "^/?plugins/[^/]+/versions/[^/]+/logos/[^/]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/grafana/grafana/blob/5e3a02f81d2aadf4bf24fe49ed97d872556f5bf9/pkg/api/grafana_com_proxy.go#L25",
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
        index: 8626usize,
        id: "cf3c67cb97804687",
        pattern: "^\"?version:?\"?\\s+\"?(?P<version>[^\"]+)\"?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/dependency/parser/nodejs/yarn/parse.go",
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
        index: 15941usize,
        id: "844cb93dcc77b164",
        pattern: "(?is)^SELECT\\s+(.*)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pijalu/frigolite/blob/8388b3e1ca382f0b6db7d97e047d5e1716b2196b/internal/parse/parser_update_rewrite.go#L477",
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
        index: 1571usize,
        id: "92a1b7054bd242ca",
        pattern: "(?i)^Serial Number:\\s+(.*)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/smart/smart.go",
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
        index: 11374usize,
        id: "0c099765018b1dc0",
        pattern: "^[^\\./\\\\][^/\\\\]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pocketbase/pocketbase/blob/bc8ffed4e7265a70a6e8de76c0b0b48b945e19ef/core/field_file.go",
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
        index: 16652usize,
        id: "ff09a6e12593e5df",
        pattern: "^[^\\s›●\\w]\\s+Working\\s+\\([^)]*\\bto interrupt\\)\\s*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/jim80net/flotilla/blob/0c7c0ae7cbff9ea0cc77092fa28f8356f2269b84/internal/surface/codex.go#L197",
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
        index: 7113usize,
        id: "07adefdd617ad314",
        pattern: "\\A[[:alnum:]\\x{00A9}-\\x{1f9ff}_][[:alnum:]\\p{Pd}\\x{00A9}-\\x{1f9ff}_\\.]*\\z",
        engine: "Go regexp (RE2)",
        url: "https://github.com/fluxcd/flux2/blob/da2d22d3690191a315822612085f424e4133b06a/cmd/flux/bootstrap_gitlab.go",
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
        index: 11252usize,
        id: "6113db344ceab2e5",
        pattern: "^[\\da-zA-Z][-.\\w]*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/validation/helpers.go",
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
        index: 11263usize,
        id: "a14336fbc01177dc",
        pattern: "^[\\p{L}_][\\p{L}\\p{Nd}@#$_]*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/physical/mssql/mssql.go",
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
        index: 1572usize,
        id: "b5c40fa5b0293694",
        pattern: "(?i)^[A-Z_][A-Z0-9_]*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/services/secrets/validation.go",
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
        index: 11384usize,
        id: "e9138b393017b170",
        pattern: "^[^\\\\/:\\*\\?\"<>|\\.][^\\\\/:\\*\\?\"<>|]{0,14}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/pkg/apis/core/validation/validation.go",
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
        index: 10723usize,
        id: "8afc30700e8d6876",
        pattern: "^Get(.+EventAttributes)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/temporalio/temporal/blob/30e0884ac084ecb923b717c3f3f446f72d615e4d/cmd/tools/gensearchattributehelpers/main.go",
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
        index: 12912usize,
        id: "bd6f331976b8417d",
        pattern: "^v(\\d+\\.\\d+\\.\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/staging/src/k8s.io/component-base/metrics/version_parser.go",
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
        index: 16342usize,
        id: "cbe1c1328e47f76c",
        pattern: "^\\[(\\w{3} \\w{3} +\\d{1,2} \\d{2}:\\d{2}:\\d{2} \\d{4})\\] ",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mend-detection-qa/go_cockroach/blob/98638417ccfb2d72ced99bc89cffe801ba3a1b72/pkg/cmd/roachtest/datadog/datadog.go#L63",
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
        index: 12961usize,
        id: "a7d2de477af0a363",
        pattern: "^zk_(\\w[\\w\\.\\-]*)\\s+([\\w\\.\\-]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/zookeeper/zookeeper.go",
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
        index: 12781usize,
        id: "c23d32bc3ec51564",
        pattern: "^parameter(/.*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tailscale/tailscale/blob/af4b7b03633a5fe06e6fc274e27fc369007a0e66/ipn/store/awsstore/store_aws.go",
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
        index: 16642usize,
        id: "d1f270301fac89fd",
        pattern: "^Missing character: There is no (.+?) in font (.+?)!?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tamnd/bourbaki-solver/blob/86f443ae646c42e6ac3ab23c6ba4ef3cf5c2e94b/book/build.go#L148",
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
        index: 10835usize,
        id: "f81c8e5592b35d3d",
        pattern: "^RCLONE_CONFIG_(.+?)_TYPE=(.+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/fs/config/config.go",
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
        index: 12554usize,
        id: "046a5937fe44615d",
        pattern: "^gpg: ([a-zA-Z]+) signature from \"([^\"]+)\" \\[([a-zA-Z]+)\\]$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/util/sourceintegrity/gpg.go",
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
    fn setup_rust_ac3531297873ebcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AC3531297873EBCD, GROUP_NAME, "count_rust_d_ac3531297873ebcd")]
    #[bench::empty(args = (0usize), setup = setup_rust_ac3531297873ebcd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ac3531297873ebcd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ac3531297873ebcd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ac3531297873ebcd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ac3531297873ebcd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ac3531297873ebcd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ac3531297873ebcd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ac3531297873ebcd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ac3531297873ebcd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ac3531297873ebcd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ac3531297873ebcd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ac3531297873ebcd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ac3531297873ebcd)]
    fn rust_ac3531297873ebcd(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ac3531297873ebcd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ac3531297873ebcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AC3531297873EBCD,
        GROUP_NAME,
        "count_rust_d_ac3531297873ebcd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ac3531297873ebcd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ac3531297873ebcd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ac3531297873ebcd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ac3531297873ebcd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ac3531297873ebcd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ac3531297873ebcd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ac3531297873ebcd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ac3531297873ebcd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ac3531297873ebcd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ac3531297873ebcd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ac3531297873ebcd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ac3531297873ebcd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ac3531297873ebcd)]
    fn reference_ac3531297873ebcd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ac3531297873ebcd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8c3e050bca2f2a01(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8C3E050BCA2F2A01, GROUP_NAME, "count_rust_d_d_8c3e050bca2f2a01")]
    #[bench::empty(args = (0usize), setup = setup_rust_8c3e050bca2f2a01)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8c3e050bca2f2a01)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8c3e050bca2f2a01)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8c3e050bca2f2a01)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8c3e050bca2f2a01)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8c3e050bca2f2a01)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8c3e050bca2f2a01)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8c3e050bca2f2a01)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8c3e050bca2f2a01)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8c3e050bca2f2a01)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8c3e050bca2f2a01)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8c3e050bca2f2a01)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8c3e050bca2f2a01)]
    fn rust_8c3e050bca2f2a01(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8c3e050bca2f2a01"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8c3e050bca2f2a01(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8C3E050BCA2F2A01,
        GROUP_NAME,
        "count_rust_d_d_8c3e050bca2f2a01"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8c3e050bca2f2a01)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8c3e050bca2f2a01)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8c3e050bca2f2a01)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8c3e050bca2f2a01)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8c3e050bca2f2a01)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8c3e050bca2f2a01)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8c3e050bca2f2a01)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8c3e050bca2f2a01)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8c3e050bca2f2a01)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8c3e050bca2f2a01)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8c3e050bca2f2a01)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8c3e050bca2f2a01)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8c3e050bca2f2a01)]
    fn reference_8c3e050bca2f2a01(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8c3e050bca2f2a01"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_97634760c72e301c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_97634760C72E301C, GROUP_NAME, "count_rust_w_0_2_97634760c72e301c")]
    #[bench::empty(args = (0usize), setup = setup_rust_97634760c72e301c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_97634760c72e301c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_97634760c72e301c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_97634760c72e301c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_97634760c72e301c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_97634760c72e301c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_97634760c72e301c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_97634760c72e301c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_97634760c72e301c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_97634760c72e301c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_97634760c72e301c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_97634760c72e301c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_97634760c72e301c)]
    fn rust_97634760c72e301c(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_97634760c72e301c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_97634760c72e301c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_97634760C72E301C,
        GROUP_NAME,
        "count_rust_w_0_2_97634760c72e301c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_97634760c72e301c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_97634760c72e301c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_97634760c72e301c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_97634760c72e301c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_97634760c72e301c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_97634760c72e301c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_97634760c72e301c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_97634760c72e301c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_97634760c72e301c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_97634760c72e301c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_97634760c72e301c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_97634760c72e301c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_97634760c72e301c)]
    fn reference_97634760c72e301c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_97634760c72e301c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_616a74caca55dfdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_616A74CACA55DFDF, GROUP_NAME, "count_rust_0_127_616a74caca55dfdf")]
    #[bench::empty(args = (0usize), setup = setup_rust_616a74caca55dfdf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_616a74caca55dfdf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_616a74caca55dfdf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_616a74caca55dfdf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_616a74caca55dfdf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_616a74caca55dfdf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_616a74caca55dfdf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_616a74caca55dfdf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_616a74caca55dfdf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_616a74caca55dfdf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_616a74caca55dfdf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_616a74caca55dfdf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_616a74caca55dfdf)]
    fn rust_616a74caca55dfdf(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_616a74caca55dfdf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_616a74caca55dfdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_616A74CACA55DFDF,
        GROUP_NAME,
        "count_rust_0_127_616a74caca55dfdf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_616a74caca55dfdf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_616a74caca55dfdf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_616a74caca55dfdf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_616a74caca55dfdf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_616a74caca55dfdf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_616a74caca55dfdf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_616a74caca55dfdf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_616a74caca55dfdf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_616a74caca55dfdf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_616a74caca55dfdf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_616a74caca55dfdf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_616a74caca55dfdf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_616a74caca55dfdf)]
    fn reference_616a74caca55dfdf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_616a74caca55dfdf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_025b98d614c48440(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_025B98D614C48440,
        GROUP_NAME,
        "count_rust_s_0_3_s_025b98d614c48440"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_025b98d614c48440)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_025b98d614c48440)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_025b98d614c48440)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_025b98d614c48440)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_025b98d614c48440)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_025b98d614c48440)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_025b98d614c48440)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_025b98d614c48440)]
    #[bench::space_run(args = (8usize), setup = setup_rust_025b98d614c48440)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_025b98d614c48440)]
    #[bench::alternating(args = (10usize), setup = setup_rust_025b98d614c48440)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_025b98d614c48440)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_025b98d614c48440)]
    fn rust_025b98d614c48440(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_025b98d614c48440"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_025b98d614c48440(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_025B98D614C48440,
        GROUP_NAME,
        "count_rust_s_0_3_s_025b98d614c48440"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_025b98d614c48440)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_025b98d614c48440)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_025b98d614c48440)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_025b98d614c48440)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_025b98d614c48440)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_025b98d614c48440)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_025b98d614c48440)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_025b98d614c48440)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_025b98d614c48440)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_025b98d614c48440)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_025b98d614c48440)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_025b98d614c48440)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_025b98d614c48440)]
    fn reference_025b98d614c48440(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_025b98d614c48440"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3d154af0be32d4a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3D154AF0BE32D4A6,
        GROUP_NAME,
        "count_rust_v_d_d_d_3d154af0be32d4a6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3d154af0be32d4a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3d154af0be32d4a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3d154af0be32d4a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3d154af0be32d4a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3d154af0be32d4a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3d154af0be32d4a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3d154af0be32d4a6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3d154af0be32d4a6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3d154af0be32d4a6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3d154af0be32d4a6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3d154af0be32d4a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3d154af0be32d4a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3d154af0be32d4a6)]
    fn rust_3d154af0be32d4a6(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3d154af0be32d4a6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3d154af0be32d4a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3D154AF0BE32D4A6,
        GROUP_NAME,
        "count_rust_v_d_d_d_3d154af0be32d4a6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3d154af0be32d4a6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3d154af0be32d4a6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3d154af0be32d4a6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3d154af0be32d4a6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3d154af0be32d4a6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3d154af0be32d4a6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3d154af0be32d4a6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3d154af0be32d4a6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3d154af0be32d4a6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3d154af0be32d4a6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3d154af0be32d4a6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3d154af0be32d4a6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3d154af0be32d4a6)]
    fn reference_3d154af0be32d4a6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3d154af0be32d4a6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_416efa155ec07591(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_416EFA155EC07591,
        GROUP_NAME,
        "count_rust_dashboards_416efa155ec07591"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_416efa155ec07591)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_416efa155ec07591)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_416efa155ec07591)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_416efa155ec07591)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_416efa155ec07591)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_416efa155ec07591)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_416efa155ec07591)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_416efa155ec07591)]
    #[bench::space_run(args = (8usize), setup = setup_rust_416efa155ec07591)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_416efa155ec07591)]
    #[bench::alternating(args = (10usize), setup = setup_rust_416efa155ec07591)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_416efa155ec07591)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_416efa155ec07591)]
    fn rust_416efa155ec07591(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_416efa155ec07591"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_416efa155ec07591(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_416EFA155EC07591,
        GROUP_NAME,
        "count_rust_dashboards_416efa155ec07591"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_416efa155ec07591)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_416efa155ec07591)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_416efa155ec07591)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_416efa155ec07591)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_416efa155ec07591)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_416efa155ec07591)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_416efa155ec07591)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_416efa155ec07591)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_416efa155ec07591)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_416efa155ec07591)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_416efa155ec07591)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_416efa155ec07591)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_416efa155ec07591)]
    fn reference_416efa155ec07591(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_416efa155ec07591"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ef0b4de0c958692c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EF0B4DE0C958692C,
        GROUP_NAME,
        "count_rust_plugins_ef0b4de0c958692c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ef0b4de0c958692c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ef0b4de0c958692c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ef0b4de0c958692c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ef0b4de0c958692c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ef0b4de0c958692c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ef0b4de0c958692c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ef0b4de0c958692c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ef0b4de0c958692c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ef0b4de0c958692c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ef0b4de0c958692c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ef0b4de0c958692c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ef0b4de0c958692c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ef0b4de0c958692c)]
    fn rust_ef0b4de0c958692c(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ef0b4de0c958692c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ef0b4de0c958692c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EF0B4DE0C958692C,
        GROUP_NAME,
        "count_rust_plugins_ef0b4de0c958692c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ef0b4de0c958692c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ef0b4de0c958692c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ef0b4de0c958692c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ef0b4de0c958692c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ef0b4de0c958692c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ef0b4de0c958692c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ef0b4de0c958692c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ef0b4de0c958692c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ef0b4de0c958692c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ef0b4de0c958692c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ef0b4de0c958692c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ef0b4de0c958692c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ef0b4de0c958692c)]
    fn reference_ef0b4de0c958692c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ef0b4de0c958692c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_163d4e800ab6b4f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_163D4E800AB6B4F0,
        GROUP_NAME,
        "count_rust_plugins_versions_163d4e800ab6b4f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_163d4e800ab6b4f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_163d4e800ab6b4f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_163d4e800ab6b4f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_163d4e800ab6b4f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_163d4e800ab6b4f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_163d4e800ab6b4f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_163d4e800ab6b4f0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_163d4e800ab6b4f0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_163d4e800ab6b4f0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_163d4e800ab6b4f0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_163d4e800ab6b4f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_163d4e800ab6b4f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_163d4e800ab6b4f0)]
    fn rust_163d4e800ab6b4f0(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_163d4e800ab6b4f0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_163d4e800ab6b4f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_163D4E800AB6B4F0,
        GROUP_NAME,
        "count_rust_plugins_versions_163d4e800ab6b4f0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_163d4e800ab6b4f0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_163d4e800ab6b4f0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_163d4e800ab6b4f0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_163d4e800ab6b4f0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_163d4e800ab6b4f0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_163d4e800ab6b4f0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_163d4e800ab6b4f0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_163d4e800ab6b4f0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_163d4e800ab6b4f0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_163d4e800ab6b4f0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_163d4e800ab6b4f0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_163d4e800ab6b4f0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_163d4e800ab6b4f0)]
    fn reference_163d4e800ab6b4f0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_163d4e800ab6b4f0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c2094834368824b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C2094834368824B4,
        GROUP_NAME,
        "count_rust_plugins_entitlement_c2094834368824b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c2094834368824b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c2094834368824b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c2094834368824b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c2094834368824b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c2094834368824b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c2094834368824b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c2094834368824b4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c2094834368824b4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c2094834368824b4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c2094834368824b4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c2094834368824b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c2094834368824b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c2094834368824b4)]
    fn rust_c2094834368824b4(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c2094834368824b4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c2094834368824b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C2094834368824B4,
        GROUP_NAME,
        "count_rust_plugins_entitlement_c2094834368824b4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c2094834368824b4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c2094834368824b4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c2094834368824b4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c2094834368824b4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c2094834368824b4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c2094834368824b4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c2094834368824b4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c2094834368824b4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c2094834368824b4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c2094834368824b4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c2094834368824b4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c2094834368824b4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c2094834368824b4)]
    fn reference_c2094834368824b4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c2094834368824b4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4790fffdac1ea4df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4790FFFDAC1EA4DF,
        GROUP_NAME,
        "count_rust_plugins_versions_4790fffdac1ea4df"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4790fffdac1ea4df)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4790fffdac1ea4df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4790fffdac1ea4df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4790fffdac1ea4df)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4790fffdac1ea4df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4790fffdac1ea4df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4790fffdac1ea4df)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4790fffdac1ea4df)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4790fffdac1ea4df)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4790fffdac1ea4df)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4790fffdac1ea4df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4790fffdac1ea4df)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4790fffdac1ea4df)]
    fn rust_4790fffdac1ea4df(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4790fffdac1ea4df"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4790fffdac1ea4df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4790FFFDAC1EA4DF,
        GROUP_NAME,
        "count_rust_plugins_versions_4790fffdac1ea4df"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4790fffdac1ea4df)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4790fffdac1ea4df)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4790fffdac1ea4df)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4790fffdac1ea4df)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4790fffdac1ea4df)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4790fffdac1ea4df)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4790fffdac1ea4df)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4790fffdac1ea4df)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4790fffdac1ea4df)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4790fffdac1ea4df)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4790fffdac1ea4df)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4790fffdac1ea4df)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4790fffdac1ea4df)]
    fn reference_4790fffdac1ea4df(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4790fffdac1ea4df"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8f702c81f1dde039(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8F702C81F1DDE039,
        GROUP_NAME,
        "count_rust_plugins_versions_insights_8f702c81f1dde039"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8f702c81f1dde039)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8f702c81f1dde039)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8f702c81f1dde039)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8f702c81f1dde039)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8f702c81f1dde039)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8f702c81f1dde039)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8f702c81f1dde039)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8f702c81f1dde039)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8f702c81f1dde039)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8f702c81f1dde039)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8f702c81f1dde039)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8f702c81f1dde039)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8f702c81f1dde039)]
    fn rust_8f702c81f1dde039(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8f702c81f1dde039"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8f702c81f1dde039(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8F702C81F1DDE039,
        GROUP_NAME,
        "count_rust_plugins_versions_insights_8f702c81f1dde039"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8f702c81f1dde039)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8f702c81f1dde039)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8f702c81f1dde039)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8f702c81f1dde039)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8f702c81f1dde039)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8f702c81f1dde039)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8f702c81f1dde039)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8f702c81f1dde039)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8f702c81f1dde039)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8f702c81f1dde039)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8f702c81f1dde039)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8f702c81f1dde039)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8f702c81f1dde039)]
    fn reference_8f702c81f1dde039(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8f702c81f1dde039"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1445b724ebc82902(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1445B724EBC82902,
        GROUP_NAME,
        "count_rust_plugins_versions_images_1445b724ebc82902"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1445b724ebc82902)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1445b724ebc82902)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1445b724ebc82902)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1445b724ebc82902)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1445b724ebc82902)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1445b724ebc82902)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1445b724ebc82902)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1445b724ebc82902)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1445b724ebc82902)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1445b724ebc82902)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1445b724ebc82902)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1445b724ebc82902)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1445b724ebc82902)]
    fn rust_1445b724ebc82902(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1445b724ebc82902"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1445b724ebc82902(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1445B724EBC82902,
        GROUP_NAME,
        "count_rust_plugins_versions_images_1445b724ebc82902"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1445b724ebc82902)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1445b724ebc82902)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1445b724ebc82902)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1445b724ebc82902)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1445b724ebc82902)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1445b724ebc82902)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1445b724ebc82902)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1445b724ebc82902)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1445b724ebc82902)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1445b724ebc82902)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1445b724ebc82902)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1445b724ebc82902)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1445b724ebc82902)]
    fn reference_1445b724ebc82902(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1445b724ebc82902"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_90375d2282fff7ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_90375D2282FFF7AD,
        GROUP_NAME,
        "count_rust_plugins_versions_logos_90375d2282fff7ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_90375d2282fff7ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_90375d2282fff7ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_90375d2282fff7ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_90375d2282fff7ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_90375d2282fff7ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_90375d2282fff7ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_90375d2282fff7ad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_90375d2282fff7ad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_90375d2282fff7ad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_90375d2282fff7ad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_90375d2282fff7ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_90375d2282fff7ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_90375d2282fff7ad)]
    fn rust_90375d2282fff7ad(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_90375d2282fff7ad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_90375d2282fff7ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_90375D2282FFF7AD,
        GROUP_NAME,
        "count_rust_plugins_versions_logos_90375d2282fff7ad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_90375d2282fff7ad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_90375d2282fff7ad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_90375d2282fff7ad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_90375d2282fff7ad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_90375d2282fff7ad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_90375d2282fff7ad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_90375d2282fff7ad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_90375d2282fff7ad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_90375d2282fff7ad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_90375d2282fff7ad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_90375d2282fff7ad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_90375d2282fff7ad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_90375d2282fff7ad)]
    fn reference_90375d2282fff7ad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_90375d2282fff7ad"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf3c67cb97804687(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CF3C67CB97804687,
        GROUP_NAME,
        "count_rust_version_s_p_version_cf3c67cb97804687"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cf3c67cb97804687)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf3c67cb97804687)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf3c67cb97804687)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf3c67cb97804687)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf3c67cb97804687)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf3c67cb97804687)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf3c67cb97804687)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf3c67cb97804687)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf3c67cb97804687)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf3c67cb97804687)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf3c67cb97804687)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf3c67cb97804687)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf3c67cb97804687)]
    fn rust_cf3c67cb97804687(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf3c67cb97804687"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf3c67cb97804687(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF3C67CB97804687,
        GROUP_NAME,
        "count_rust_version_s_p_version_cf3c67cb97804687"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf3c67cb97804687)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf3c67cb97804687)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf3c67cb97804687)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf3c67cb97804687)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf3c67cb97804687)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf3c67cb97804687)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf3c67cb97804687)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf3c67cb97804687)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf3c67cb97804687)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf3c67cb97804687)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf3c67cb97804687)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf3c67cb97804687)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf3c67cb97804687)]
    fn reference_cf3c67cb97804687(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf3c67cb97804687"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_844cb93dcc77b164(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_844CB93DCC77B164,
        GROUP_NAME,
        "count_rust_is_select_s_844cb93dcc77b164"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_844cb93dcc77b164)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_844cb93dcc77b164)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_844cb93dcc77b164)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_844cb93dcc77b164)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_844cb93dcc77b164)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_844cb93dcc77b164)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_844cb93dcc77b164)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_844cb93dcc77b164)]
    #[bench::space_run(args = (8usize), setup = setup_rust_844cb93dcc77b164)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_844cb93dcc77b164)]
    #[bench::alternating(args = (10usize), setup = setup_rust_844cb93dcc77b164)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_844cb93dcc77b164)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_844cb93dcc77b164)]
    fn rust_844cb93dcc77b164(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_844cb93dcc77b164"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_844cb93dcc77b164(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_844CB93DCC77B164,
        GROUP_NAME,
        "count_rust_is_select_s_844cb93dcc77b164"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_844cb93dcc77b164)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_844cb93dcc77b164)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_844cb93dcc77b164)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_844cb93dcc77b164)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_844cb93dcc77b164)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_844cb93dcc77b164)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_844cb93dcc77b164)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_844cb93dcc77b164)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_844cb93dcc77b164)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_844cb93dcc77b164)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_844cb93dcc77b164)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_844cb93dcc77b164)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_844cb93dcc77b164)]
    fn reference_844cb93dcc77b164(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_844cb93dcc77b164"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_92a1b7054bd242ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_92A1B7054BD242CA,
        GROUP_NAME,
        "count_rust_i_serial_number_s_92a1b7054bd242ca"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_92a1b7054bd242ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_92a1b7054bd242ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_92a1b7054bd242ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_92a1b7054bd242ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_92a1b7054bd242ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_92a1b7054bd242ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_92a1b7054bd242ca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_92a1b7054bd242ca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_92a1b7054bd242ca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_92a1b7054bd242ca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_92a1b7054bd242ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_92a1b7054bd242ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_92a1b7054bd242ca)]
    fn rust_92a1b7054bd242ca(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_92a1b7054bd242ca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_92a1b7054bd242ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_92A1B7054BD242CA,
        GROUP_NAME,
        "count_rust_i_serial_number_s_92a1b7054bd242ca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_92a1b7054bd242ca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_92a1b7054bd242ca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_92a1b7054bd242ca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_92a1b7054bd242ca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_92a1b7054bd242ca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_92a1b7054bd242ca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_92a1b7054bd242ca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_92a1b7054bd242ca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_92a1b7054bd242ca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_92a1b7054bd242ca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_92a1b7054bd242ca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_92a1b7054bd242ca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_92a1b7054bd242ca)]
    fn reference_92a1b7054bd242ca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_92a1b7054bd242ca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0c099765018b1dc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0C099765018B1DC0,
        GROUP_NAME,
        "count_rust_pattern_0c099765018b1dc0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0c099765018b1dc0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0c099765018b1dc0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0c099765018b1dc0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0c099765018b1dc0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0c099765018b1dc0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0c099765018b1dc0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0c099765018b1dc0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0c099765018b1dc0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0c099765018b1dc0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0c099765018b1dc0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0c099765018b1dc0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0c099765018b1dc0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0c099765018b1dc0)]
    fn rust_0c099765018b1dc0(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0c099765018b1dc0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0c099765018b1dc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0C099765018B1DC0,
        GROUP_NAME,
        "count_rust_pattern_0c099765018b1dc0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0c099765018b1dc0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0c099765018b1dc0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0c099765018b1dc0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0c099765018b1dc0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0c099765018b1dc0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0c099765018b1dc0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0c099765018b1dc0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0c099765018b1dc0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0c099765018b1dc0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0c099765018b1dc0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0c099765018b1dc0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0c099765018b1dc0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0c099765018b1dc0)]
    fn reference_0c099765018b1dc0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0c099765018b1dc0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ff09a6e12593e5df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FF09A6E12593E5DF,
        GROUP_NAME,
        "count_rust_s_w_s_working_ff09a6e12593e5df"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ff09a6e12593e5df)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ff09a6e12593e5df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ff09a6e12593e5df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ff09a6e12593e5df)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ff09a6e12593e5df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ff09a6e12593e5df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ff09a6e12593e5df)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ff09a6e12593e5df)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ff09a6e12593e5df)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ff09a6e12593e5df)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ff09a6e12593e5df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ff09a6e12593e5df)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ff09a6e12593e5df)]
    fn rust_ff09a6e12593e5df(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ff09a6e12593e5df"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ff09a6e12593e5df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FF09A6E12593E5DF,
        GROUP_NAME,
        "count_rust_s_w_s_working_ff09a6e12593e5df"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ff09a6e12593e5df)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ff09a6e12593e5df)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ff09a6e12593e5df)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ff09a6e12593e5df)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ff09a6e12593e5df)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ff09a6e12593e5df)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ff09a6e12593e5df)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ff09a6e12593e5df)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ff09a6e12593e5df)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ff09a6e12593e5df)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ff09a6e12593e5df)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ff09a6e12593e5df)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ff09a6e12593e5df)]
    fn reference_ff09a6e12593e5df(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ff09a6e12593e5df"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_07adefdd617ad314(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_07ADEFDD617AD314,
        GROUP_NAME,
        "count_rust_a_alnum_x_00a9_07adefdd617ad314"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_07adefdd617ad314)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_07adefdd617ad314)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_07adefdd617ad314)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_07adefdd617ad314)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_07adefdd617ad314)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_07adefdd617ad314)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_07adefdd617ad314)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_07adefdd617ad314)]
    #[bench::space_run(args = (8usize), setup = setup_rust_07adefdd617ad314)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_07adefdd617ad314)]
    #[bench::alternating(args = (10usize), setup = setup_rust_07adefdd617ad314)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_07adefdd617ad314)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_07adefdd617ad314)]
    fn rust_07adefdd617ad314(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_07adefdd617ad314"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_07adefdd617ad314(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_07ADEFDD617AD314,
        GROUP_NAME,
        "count_rust_a_alnum_x_00a9_07adefdd617ad314"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_07adefdd617ad314)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_07adefdd617ad314)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_07adefdd617ad314)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_07adefdd617ad314)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_07adefdd617ad314)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_07adefdd617ad314)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_07adefdd617ad314)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_07adefdd617ad314)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_07adefdd617ad314)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_07adefdd617ad314)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_07adefdd617ad314)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_07adefdd617ad314)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_07adefdd617ad314)]
    fn reference_07adefdd617ad314(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_07adefdd617ad314"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6113db344ceab2e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6113DB344CEAB2E5,
        GROUP_NAME,
        "count_rust_da_za_z_w_6113db344ceab2e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6113db344ceab2e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6113db344ceab2e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6113db344ceab2e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6113db344ceab2e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6113db344ceab2e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6113db344ceab2e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6113db344ceab2e5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6113db344ceab2e5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6113db344ceab2e5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6113db344ceab2e5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6113db344ceab2e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6113db344ceab2e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6113db344ceab2e5)]
    fn rust_6113db344ceab2e5(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6113db344ceab2e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6113db344ceab2e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6113DB344CEAB2E5,
        GROUP_NAME,
        "count_rust_da_za_z_w_6113db344ceab2e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6113db344ceab2e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6113db344ceab2e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6113db344ceab2e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6113db344ceab2e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6113db344ceab2e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6113db344ceab2e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6113db344ceab2e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6113db344ceab2e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6113db344ceab2e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6113db344ceab2e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6113db344ceab2e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6113db344ceab2e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6113db344ceab2e5)]
    fn reference_6113db344ceab2e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6113db344ceab2e5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a14336fbc01177dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A14336FBC01177DC,
        GROUP_NAME,
        "count_rust_p_l_p_l_a14336fbc01177dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a14336fbc01177dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a14336fbc01177dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a14336fbc01177dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a14336fbc01177dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a14336fbc01177dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a14336fbc01177dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a14336fbc01177dc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a14336fbc01177dc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a14336fbc01177dc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a14336fbc01177dc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a14336fbc01177dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a14336fbc01177dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a14336fbc01177dc)]
    fn rust_a14336fbc01177dc(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a14336fbc01177dc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a14336fbc01177dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A14336FBC01177DC,
        GROUP_NAME,
        "count_rust_p_l_p_l_a14336fbc01177dc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a14336fbc01177dc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a14336fbc01177dc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a14336fbc01177dc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a14336fbc01177dc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a14336fbc01177dc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a14336fbc01177dc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a14336fbc01177dc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a14336fbc01177dc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a14336fbc01177dc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a14336fbc01177dc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a14336fbc01177dc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a14336fbc01177dc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a14336fbc01177dc)]
    fn reference_a14336fbc01177dc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a14336fbc01177dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b5c40fa5b0293694(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B5C40FA5B0293694,
        GROUP_NAME,
        "count_rust_i_a_z_a_b5c40fa5b0293694"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b5c40fa5b0293694)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b5c40fa5b0293694)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b5c40fa5b0293694)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b5c40fa5b0293694)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b5c40fa5b0293694)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b5c40fa5b0293694)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b5c40fa5b0293694)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b5c40fa5b0293694)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b5c40fa5b0293694)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b5c40fa5b0293694)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b5c40fa5b0293694)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b5c40fa5b0293694)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b5c40fa5b0293694)]
    fn rust_b5c40fa5b0293694(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b5c40fa5b0293694"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b5c40fa5b0293694(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B5C40FA5B0293694,
        GROUP_NAME,
        "count_rust_i_a_z_a_b5c40fa5b0293694"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b5c40fa5b0293694)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b5c40fa5b0293694)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b5c40fa5b0293694)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b5c40fa5b0293694)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b5c40fa5b0293694)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b5c40fa5b0293694)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b5c40fa5b0293694)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b5c40fa5b0293694)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b5c40fa5b0293694)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b5c40fa5b0293694)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b5c40fa5b0293694)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b5c40fa5b0293694)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b5c40fa5b0293694)]
    fn reference_b5c40fa5b0293694(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b5c40fa5b0293694"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e9138b393017b170(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E9138B393017B170, GROUP_NAME, "count_rust_0_14_e9138b393017b170")]
    #[bench::empty(args = (0usize), setup = setup_rust_e9138b393017b170)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e9138b393017b170)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e9138b393017b170)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e9138b393017b170)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e9138b393017b170)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e9138b393017b170)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e9138b393017b170)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e9138b393017b170)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e9138b393017b170)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e9138b393017b170)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e9138b393017b170)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e9138b393017b170)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e9138b393017b170)]
    fn rust_e9138b393017b170(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e9138b393017b170"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9138b393017b170(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9138B393017B170,
        GROUP_NAME,
        "count_rust_0_14_e9138b393017b170"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9138b393017b170)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9138b393017b170)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9138b393017b170)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9138b393017b170)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9138b393017b170)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9138b393017b170)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9138b393017b170)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9138b393017b170)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9138b393017b170)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9138b393017b170)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9138b393017b170)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9138b393017b170)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9138b393017b170)]
    fn reference_e9138b393017b170(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9138b393017b170"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8afc30700e8d6876(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8AFC30700E8D6876,
        GROUP_NAME,
        "count_rust_get_eventattributes_8afc30700e8d6876"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8afc30700e8d6876)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8afc30700e8d6876)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8afc30700e8d6876)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8afc30700e8d6876)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8afc30700e8d6876)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8afc30700e8d6876)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8afc30700e8d6876)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8afc30700e8d6876)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8afc30700e8d6876)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8afc30700e8d6876)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8afc30700e8d6876)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8afc30700e8d6876)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8afc30700e8d6876)]
    fn rust_8afc30700e8d6876(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8afc30700e8d6876"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8afc30700e8d6876(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8AFC30700E8D6876,
        GROUP_NAME,
        "count_rust_get_eventattributes_8afc30700e8d6876"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8afc30700e8d6876)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8afc30700e8d6876)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8afc30700e8d6876)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8afc30700e8d6876)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8afc30700e8d6876)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8afc30700e8d6876)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8afc30700e8d6876)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8afc30700e8d6876)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8afc30700e8d6876)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8afc30700e8d6876)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8afc30700e8d6876)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8afc30700e8d6876)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8afc30700e8d6876)]
    fn reference_8afc30700e8d6876(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8afc30700e8d6876"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bd6f331976b8417d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BD6F331976B8417D,
        GROUP_NAME,
        "count_rust_v_d_d_d_bd6f331976b8417d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bd6f331976b8417d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bd6f331976b8417d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bd6f331976b8417d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bd6f331976b8417d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bd6f331976b8417d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bd6f331976b8417d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bd6f331976b8417d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bd6f331976b8417d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bd6f331976b8417d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bd6f331976b8417d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bd6f331976b8417d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bd6f331976b8417d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bd6f331976b8417d)]
    fn rust_bd6f331976b8417d(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bd6f331976b8417d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd6f331976b8417d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD6F331976B8417D,
        GROUP_NAME,
        "count_rust_v_d_d_d_bd6f331976b8417d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd6f331976b8417d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd6f331976b8417d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd6f331976b8417d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd6f331976b8417d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd6f331976b8417d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd6f331976b8417d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd6f331976b8417d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd6f331976b8417d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd6f331976b8417d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd6f331976b8417d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd6f331976b8417d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd6f331976b8417d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd6f331976b8417d)]
    fn reference_bd6f331976b8417d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd6f331976b8417d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cbe1c1328e47f76c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CBE1C1328E47F76C,
        GROUP_NAME,
        "count_rust_w_3_w_3_cbe1c1328e47f76c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cbe1c1328e47f76c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cbe1c1328e47f76c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cbe1c1328e47f76c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cbe1c1328e47f76c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cbe1c1328e47f76c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cbe1c1328e47f76c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cbe1c1328e47f76c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cbe1c1328e47f76c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cbe1c1328e47f76c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cbe1c1328e47f76c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cbe1c1328e47f76c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cbe1c1328e47f76c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cbe1c1328e47f76c)]
    fn rust_cbe1c1328e47f76c(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cbe1c1328e47f76c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cbe1c1328e47f76c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CBE1C1328E47F76C,
        GROUP_NAME,
        "count_rust_w_3_w_3_cbe1c1328e47f76c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cbe1c1328e47f76c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cbe1c1328e47f76c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cbe1c1328e47f76c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cbe1c1328e47f76c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cbe1c1328e47f76c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cbe1c1328e47f76c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cbe1c1328e47f76c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cbe1c1328e47f76c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cbe1c1328e47f76c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cbe1c1328e47f76c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cbe1c1328e47f76c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cbe1c1328e47f76c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cbe1c1328e47f76c)]
    fn reference_cbe1c1328e47f76c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cbe1c1328e47f76c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a7d2de477af0a363(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A7D2DE477AF0A363,
        GROUP_NAME,
        "count_rust_zk_w_w_s_a7d2de477af0a363"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a7d2de477af0a363)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a7d2de477af0a363)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a7d2de477af0a363)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a7d2de477af0a363)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a7d2de477af0a363)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a7d2de477af0a363)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a7d2de477af0a363)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a7d2de477af0a363)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a7d2de477af0a363)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a7d2de477af0a363)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a7d2de477af0a363)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a7d2de477af0a363)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a7d2de477af0a363)]
    fn rust_a7d2de477af0a363(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a7d2de477af0a363"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a7d2de477af0a363(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A7D2DE477AF0A363,
        GROUP_NAME,
        "count_rust_zk_w_w_s_a7d2de477af0a363"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a7d2de477af0a363)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a7d2de477af0a363)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a7d2de477af0a363)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a7d2de477af0a363)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a7d2de477af0a363)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a7d2de477af0a363)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a7d2de477af0a363)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a7d2de477af0a363)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a7d2de477af0a363)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a7d2de477af0a363)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a7d2de477af0a363)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a7d2de477af0a363)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a7d2de477af0a363)]
    fn reference_a7d2de477af0a363(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a7d2de477af0a363"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c23d32bc3ec51564(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C23D32BC3EC51564,
        GROUP_NAME,
        "count_rust_parameter_c23d32bc3ec51564"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c23d32bc3ec51564)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c23d32bc3ec51564)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c23d32bc3ec51564)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c23d32bc3ec51564)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c23d32bc3ec51564)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c23d32bc3ec51564)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c23d32bc3ec51564)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c23d32bc3ec51564)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c23d32bc3ec51564)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c23d32bc3ec51564)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c23d32bc3ec51564)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c23d32bc3ec51564)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c23d32bc3ec51564)]
    fn rust_c23d32bc3ec51564(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c23d32bc3ec51564"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c23d32bc3ec51564(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C23D32BC3EC51564,
        GROUP_NAME,
        "count_rust_parameter_c23d32bc3ec51564"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c23d32bc3ec51564)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c23d32bc3ec51564)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c23d32bc3ec51564)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c23d32bc3ec51564)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c23d32bc3ec51564)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c23d32bc3ec51564)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c23d32bc3ec51564)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c23d32bc3ec51564)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c23d32bc3ec51564)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c23d32bc3ec51564)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c23d32bc3ec51564)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c23d32bc3ec51564)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c23d32bc3ec51564)]
    fn reference_c23d32bc3ec51564(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c23d32bc3ec51564"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d1f270301fac89fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D1F270301FAC89FD,
        GROUP_NAME,
        "count_rust_missing_character_there_is_d1f270301fac89fd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d1f270301fac89fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d1f270301fac89fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d1f270301fac89fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d1f270301fac89fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d1f270301fac89fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d1f270301fac89fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d1f270301fac89fd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d1f270301fac89fd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d1f270301fac89fd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d1f270301fac89fd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d1f270301fac89fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d1f270301fac89fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d1f270301fac89fd)]
    fn rust_d1f270301fac89fd(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d1f270301fac89fd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d1f270301fac89fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D1F270301FAC89FD,
        GROUP_NAME,
        "count_rust_missing_character_there_is_d1f270301fac89fd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d1f270301fac89fd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d1f270301fac89fd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d1f270301fac89fd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d1f270301fac89fd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d1f270301fac89fd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d1f270301fac89fd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d1f270301fac89fd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d1f270301fac89fd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d1f270301fac89fd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d1f270301fac89fd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d1f270301fac89fd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d1f270301fac89fd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d1f270301fac89fd)]
    fn reference_d1f270301fac89fd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d1f270301fac89fd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f81c8e5592b35d3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F81C8E5592B35D3D,
        GROUP_NAME,
        "count_rust_rclone_config_type_f81c8e5592b35d3d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f81c8e5592b35d3d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f81c8e5592b35d3d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f81c8e5592b35d3d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f81c8e5592b35d3d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f81c8e5592b35d3d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f81c8e5592b35d3d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f81c8e5592b35d3d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f81c8e5592b35d3d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f81c8e5592b35d3d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f81c8e5592b35d3d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f81c8e5592b35d3d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f81c8e5592b35d3d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f81c8e5592b35d3d)]
    fn rust_f81c8e5592b35d3d(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f81c8e5592b35d3d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f81c8e5592b35d3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F81C8E5592B35D3D,
        GROUP_NAME,
        "count_rust_rclone_config_type_f81c8e5592b35d3d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f81c8e5592b35d3d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f81c8e5592b35d3d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f81c8e5592b35d3d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f81c8e5592b35d3d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f81c8e5592b35d3d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f81c8e5592b35d3d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f81c8e5592b35d3d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f81c8e5592b35d3d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f81c8e5592b35d3d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f81c8e5592b35d3d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f81c8e5592b35d3d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f81c8e5592b35d3d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f81c8e5592b35d3d)]
    fn reference_f81c8e5592b35d3d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f81c8e5592b35d3d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_046a5937fe44615d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_046A5937FE44615D,
        GROUP_NAME,
        "count_rust_gpg_a_za_z_046a5937fe44615d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_046a5937fe44615d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_046a5937fe44615d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_046a5937fe44615d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_046a5937fe44615d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_046a5937fe44615d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_046a5937fe44615d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_046a5937fe44615d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_046a5937fe44615d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_046a5937fe44615d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_046a5937fe44615d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_046a5937fe44615d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_046a5937fe44615d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_046a5937fe44615d)]
    fn rust_046a5937fe44615d(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_046a5937fe44615d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_046a5937fe44615d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_046A5937FE44615D,
        GROUP_NAME,
        "count_rust_gpg_a_za_z_046a5937fe44615d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_046a5937fe44615d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_046a5937fe44615d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_046a5937fe44615d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_046a5937fe44615d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_046a5937fe44615d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_046a5937fe44615d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_046a5937fe44615d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_046a5937fe44615d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_046a5937fe44615d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_046a5937fe44615d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_046a5937fe44615d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_046a5937fe44615d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_046a5937fe44615d)]
    fn reference_046a5937fe44615d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_046a5937fe44615d"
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
                criterion::BenchmarkId::new(RUST_AC3531297873EBCD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ac3531297873ebcd(regime);
                    bencher.iter(|| rust_ac3531297873ebcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AC3531297873EBCD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ac3531297873ebcd(regime);
                    bencher.iter(|| reference_ac3531297873ebcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8C3E050BCA2F2A01.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8c3e050bca2f2a01(regime);
                    bencher.iter(|| rust_8c3e050bca2f2a01(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8C3E050BCA2F2A01.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8c3e050bca2f2a01(regime);
                    bencher.iter(|| reference_8c3e050bca2f2a01(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_97634760C72E301C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_97634760c72e301c(regime);
                    bencher.iter(|| rust_97634760c72e301c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_97634760C72E301C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_97634760c72e301c(regime);
                    bencher.iter(|| reference_97634760c72e301c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_616A74CACA55DFDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_616a74caca55dfdf(regime);
                    bencher.iter(|| rust_616a74caca55dfdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_616A74CACA55DFDF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_616a74caca55dfdf(regime);
                    bencher.iter(|| reference_616a74caca55dfdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_025B98D614C48440.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_025b98d614c48440(regime);
                    bencher.iter(|| rust_025b98d614c48440(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_025B98D614C48440.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_025b98d614c48440(regime);
                    bencher.iter(|| reference_025b98d614c48440(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3D154AF0BE32D4A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3d154af0be32d4a6(regime);
                    bencher.iter(|| rust_3d154af0be32d4a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3D154AF0BE32D4A6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3d154af0be32d4a6(regime);
                    bencher.iter(|| reference_3d154af0be32d4a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_416EFA155EC07591.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_416efa155ec07591(regime);
                    bencher.iter(|| rust_416efa155ec07591(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_416EFA155EC07591.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_416efa155ec07591(regime);
                    bencher.iter(|| reference_416efa155ec07591(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EF0B4DE0C958692C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ef0b4de0c958692c(regime);
                    bencher.iter(|| rust_ef0b4de0c958692c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EF0B4DE0C958692C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ef0b4de0c958692c(regime);
                    bencher.iter(|| reference_ef0b4de0c958692c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_163D4E800AB6B4F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_163d4e800ab6b4f0(regime);
                    bencher.iter(|| rust_163d4e800ab6b4f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_163D4E800AB6B4F0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_163d4e800ab6b4f0(regime);
                    bencher.iter(|| reference_163d4e800ab6b4f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C2094834368824B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c2094834368824b4(regime);
                    bencher.iter(|| rust_c2094834368824b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C2094834368824B4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c2094834368824b4(regime);
                    bencher.iter(|| reference_c2094834368824b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4790FFFDAC1EA4DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4790fffdac1ea4df(regime);
                    bencher.iter(|| rust_4790fffdac1ea4df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4790FFFDAC1EA4DF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4790fffdac1ea4df(regime);
                    bencher.iter(|| reference_4790fffdac1ea4df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8F702C81F1DDE039.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8f702c81f1dde039(regime);
                    bencher.iter(|| rust_8f702c81f1dde039(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8F702C81F1DDE039.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8f702c81f1dde039(regime);
                    bencher.iter(|| reference_8f702c81f1dde039(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1445B724EBC82902.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1445b724ebc82902(regime);
                    bencher.iter(|| rust_1445b724ebc82902(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1445B724EBC82902.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1445b724ebc82902(regime);
                    bencher.iter(|| reference_1445b724ebc82902(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_90375D2282FFF7AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_90375d2282fff7ad(regime);
                    bencher.iter(|| rust_90375d2282fff7ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_90375D2282FFF7AD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_90375d2282fff7ad(regime);
                    bencher.iter(|| reference_90375d2282fff7ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF3C67CB97804687.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf3c67cb97804687(regime);
                    bencher.iter(|| rust_cf3c67cb97804687(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF3C67CB97804687.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf3c67cb97804687(regime);
                    bencher.iter(|| reference_cf3c67cb97804687(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_844CB93DCC77B164.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_844cb93dcc77b164(regime);
                    bencher.iter(|| rust_844cb93dcc77b164(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_844CB93DCC77B164.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_844cb93dcc77b164(regime);
                    bencher.iter(|| reference_844cb93dcc77b164(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_92A1B7054BD242CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_92a1b7054bd242ca(regime);
                    bencher.iter(|| rust_92a1b7054bd242ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_92A1B7054BD242CA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_92a1b7054bd242ca(regime);
                    bencher.iter(|| reference_92a1b7054bd242ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0C099765018B1DC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0c099765018b1dc0(regime);
                    bencher.iter(|| rust_0c099765018b1dc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0C099765018B1DC0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0c099765018b1dc0(regime);
                    bencher.iter(|| reference_0c099765018b1dc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FF09A6E12593E5DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ff09a6e12593e5df(regime);
                    bencher.iter(|| rust_ff09a6e12593e5df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FF09A6E12593E5DF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ff09a6e12593e5df(regime);
                    bencher.iter(|| reference_ff09a6e12593e5df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_07ADEFDD617AD314.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_07adefdd617ad314(regime);
                    bencher.iter(|| rust_07adefdd617ad314(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_07ADEFDD617AD314.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_07adefdd617ad314(regime);
                    bencher.iter(|| reference_07adefdd617ad314(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6113DB344CEAB2E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6113db344ceab2e5(regime);
                    bencher.iter(|| rust_6113db344ceab2e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6113DB344CEAB2E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6113db344ceab2e5(regime);
                    bencher.iter(|| reference_6113db344ceab2e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A14336FBC01177DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a14336fbc01177dc(regime);
                    bencher.iter(|| rust_a14336fbc01177dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A14336FBC01177DC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a14336fbc01177dc(regime);
                    bencher.iter(|| reference_a14336fbc01177dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B5C40FA5B0293694.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b5c40fa5b0293694(regime);
                    bencher.iter(|| rust_b5c40fa5b0293694(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B5C40FA5B0293694.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b5c40fa5b0293694(regime);
                    bencher.iter(|| reference_b5c40fa5b0293694(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E9138B393017B170.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e9138b393017b170(regime);
                    bencher.iter(|| rust_e9138b393017b170(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9138B393017B170.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9138b393017b170(regime);
                    bencher.iter(|| reference_e9138b393017b170(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8AFC30700E8D6876.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8afc30700e8d6876(regime);
                    bencher.iter(|| rust_8afc30700e8d6876(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8AFC30700E8D6876.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8afc30700e8d6876(regime);
                    bencher.iter(|| reference_8afc30700e8d6876(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BD6F331976B8417D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bd6f331976b8417d(regime);
                    bencher.iter(|| rust_bd6f331976b8417d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD6F331976B8417D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd6f331976b8417d(regime);
                    bencher.iter(|| reference_bd6f331976b8417d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CBE1C1328E47F76C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cbe1c1328e47f76c(regime);
                    bencher.iter(|| rust_cbe1c1328e47f76c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CBE1C1328E47F76C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cbe1c1328e47f76c(regime);
                    bencher.iter(|| reference_cbe1c1328e47f76c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A7D2DE477AF0A363.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a7d2de477af0a363(regime);
                    bencher.iter(|| rust_a7d2de477af0a363(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A7D2DE477AF0A363.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a7d2de477af0a363(regime);
                    bencher.iter(|| reference_a7d2de477af0a363(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C23D32BC3EC51564.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c23d32bc3ec51564(regime);
                    bencher.iter(|| rust_c23d32bc3ec51564(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C23D32BC3EC51564.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c23d32bc3ec51564(regime);
                    bencher.iter(|| reference_c23d32bc3ec51564(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D1F270301FAC89FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d1f270301fac89fd(regime);
                    bencher.iter(|| rust_d1f270301fac89fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D1F270301FAC89FD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d1f270301fac89fd(regime);
                    bencher.iter(|| reference_d1f270301fac89fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F81C8E5592B35D3D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f81c8e5592b35d3d(regime);
                    bencher.iter(|| rust_f81c8e5592b35d3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F81C8E5592B35D3D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f81c8e5592b35d3d(regime);
                    bencher.iter(|| reference_f81c8e5592b35d3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_046A5937FE44615D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_046a5937fe44615d(regime);
                    bencher.iter(|| rust_046a5937fe44615d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_046A5937FE44615D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_046a5937fe44615d(regime);
                    bencher.iter(|| reference_046a5937fe44615d(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_AC3531297873EBCD , REFERENCE_AC3531297873EBCD , RUST_8C3E050BCA2F2A01 , REFERENCE_8C3E050BCA2F2A01 , RUST_97634760C72E301C , REFERENCE_97634760C72E301C , RUST_616A74CACA55DFDF , REFERENCE_616A74CACA55DFDF , RUST_025B98D614C48440 , REFERENCE_025B98D614C48440 , RUST_3D154AF0BE32D4A6 , REFERENCE_3D154AF0BE32D4A6 , RUST_416EFA155EC07591 , REFERENCE_416EFA155EC07591 , RUST_EF0B4DE0C958692C , REFERENCE_EF0B4DE0C958692C , RUST_163D4E800AB6B4F0 , REFERENCE_163D4E800AB6B4F0 , RUST_C2094834368824B4 , REFERENCE_C2094834368824B4 , RUST_4790FFFDAC1EA4DF , REFERENCE_4790FFFDAC1EA4DF , RUST_8F702C81F1DDE039 , REFERENCE_8F702C81F1DDE039 , RUST_1445B724EBC82902 , REFERENCE_1445B724EBC82902 , RUST_90375D2282FFF7AD , REFERENCE_90375D2282FFF7AD , RUST_CF3C67CB97804687 , REFERENCE_CF3C67CB97804687 , RUST_844CB93DCC77B164 , REFERENCE_844CB93DCC77B164 , RUST_92A1B7054BD242CA , REFERENCE_92A1B7054BD242CA , RUST_0C099765018B1DC0 , REFERENCE_0C099765018B1DC0 , RUST_FF09A6E12593E5DF , REFERENCE_FF09A6E12593E5DF , RUST_07ADEFDD617AD314 , REFERENCE_07ADEFDD617AD314 , RUST_6113DB344CEAB2E5 , REFERENCE_6113DB344CEAB2E5 , RUST_A14336FBC01177DC , REFERENCE_A14336FBC01177DC , RUST_B5C40FA5B0293694 , REFERENCE_B5C40FA5B0293694 , RUST_E9138B393017B170 , REFERENCE_E9138B393017B170 , RUST_8AFC30700E8D6876 , REFERENCE_8AFC30700E8D6876 , RUST_BD6F331976B8417D , REFERENCE_BD6F331976B8417D , RUST_CBE1C1328E47F76C , REFERENCE_CBE1C1328E47F76C , RUST_A7D2DE477AF0A363 , REFERENCE_A7D2DE477AF0A363 , RUST_C23D32BC3EC51564 , REFERENCE_C23D32BC3EC51564 , RUST_D1F270301FAC89FD , REFERENCE_D1F270301FAC89FD , RUST_F81C8E5592B35D3D , REFERENCE_F81C8E5592B35D3D , RUST_046A5937FE44615D , REFERENCE_046A5937FE44615D] , } , } ,);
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
