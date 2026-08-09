//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_repeat_ascii_anchored_000";
regexity::regex!(
    Native0,
    "^(?P<d>[0-9a-fA-F]{4}):(?P<b>[0-9a-fA-F]{2}):(?P<dev>[0-9a-fA-F]{2})\\.(?P<f>[0-7])$",
    dialect = Rust
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native1, "^[a-zA-Z_][a-zA-Z_0-9]*$", dialect = Rust);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native2, "^[a-zA-Z_-][a-zA-Z0-9_-]*$", dialect = Rust);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "^[_a-zA-Z$][_a-zA-Z$0-9]*$", dialect = Rust);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "^[A-Za-z_][0-9A-Za-z_]*$", dialect = Rust);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "^[a-zA-Z_][a-zA-Z0-9_]*$", dialect = Rust);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "^[A-Z][A-Za-z0-9_]*$", dialect = Rust);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native7, "^[a-z][-a-z0-9_]*\\$?$", dialect = Rust);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "^[a-zA-Z0-9][ a-zA-Z0-9-_\\.@]{0,63}$",
    dialect = Rust
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "^[a-z][a-z0-9-_\\.]{0,63}$", dialect = Rust);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "^[-+]Subproject commit ([0-9a-f]{40})(-dirty)?$",
    dialect = Rust
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Native11, "^[a-zA-Z0-9_\\-]+$", dialect = Rust);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "^[A-Za-z0-9_/\\.-]+$", dialect = Rust);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "^[A-Za-z_ ]+$", dialect = Rust);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Native14, "^[-+]+$", dialect = Rust);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Native15, "^[0-9A-Za-z\\-]+:", dialect = Rust);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Native16,
    "^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\\.[a-zA-Z]{2,}$",
    dialect = Rust
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Native17, "^[A-Za-z0-9_:-]{1,64}$", dialect = Rust);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Native18, "^[0-9a-f]{64}\\.json$", dialect = Rust);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Native19,
    "^[0-9a-fA-F]{8}-[0-9a-fA-F]{8}-[0-9a-fA-F]{8}-[0-9a-fA-F]{8}$",
    dialect = Rust
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Native20,
    "^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$",
    dialect = Rust
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Native21,
    "(?i)^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$",
    dialect = Rust
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Native22, "^[0-9]*[a-zA-Z_@][0-9a-zA-Z_@]*$", dialect = Rust);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Native23, "^[0-9]{0,6}", dialect = Rust);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Native24, "^[-]?[Pp]", dialect = Rust);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Native25, "^-?[0-9]+$", dialect = Rust);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Native26,
    "^__meta_datanode_stat-([0-9]+)-([0-9]+)$",
    dialect = Rust
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Native27,
    "^__meta_datanode_lease-([0-9]+)-([0-9]+)$",
    dialect = Rust
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Native28,
    "^__meta_inactive_region-([0-9]+)-([0-9]+)-([0-9]+)$",
    dialect = Rust
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Native29, "^MAIL_IMAP_([A-Z0-9_]+)_HOST$", dialect = Rust);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Native30,
    "^MAIL_GRAPH_([A-Z0-9_]+)_PROVIDER$",
    dialect = Rust
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Native31, "^MAIL_SMTP_([A-Z0-9_]+)_HOST$", dialect = Rust);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 14715usize,
        id: "a7fbc775bc23b750",
        pattern: "^(?P<d>[0-9a-fA-F]{4}):(?P<b>[0-9a-fA-F]{2}):(?P<dev>[0-9a-fA-F]{2})\\.(?P<f>[0-7])$",
        engine: "Rust regex",
        url: "https://github.com/kata-containers/kata-containers/blob/894e1956bb340752b30f7ad49879972234a0098c/src/runtime-rs/crates/hypervisor/src/device/driver/vfio_device/core.rs#L244",
        dialect: "rust",
        native: Some(native_count_0),
        rust: Some(native_count_0),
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
        index: 11609usize,
        id: "18c2c8fa4c7a2eb3",
        pattern: "^[a-zA-Z_][a-zA-Z_0-9]*$",
        engine: "Rust regex",
        url: "https://github.com/facebook/buck2/blob/6200659522f23add84a9cd842e6689ba7556caca/app/buck2_cmd_query_server/src/dot.rs#L104",
        dialect: "rust",
        native: Some(native_count_1),
        rust: Some(native_count_1),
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
        index: 11595usize,
        id: "4468319cf9dc9e49",
        pattern: "^[a-zA-Z_-][a-zA-Z0-9_-]*$",
        engine: "Rust regex",
        url: "https://github.com/facebook/buck2/blob/6200659522f23add84a9cd842e6689ba7556caca/app/buck2_core/src/pattern/pattern.rs#L1212",
        dialect: "rust",
        native: Some(native_count_2),
        rust: Some(native_count_2),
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
        index: 11413usize,
        id: "4c5dde7792cd4fe5",
        pattern: "^[_a-zA-Z$][_a-zA-Z$0-9]*$",
        engine: "Rust regex",
        url: "https://github.com/web-infra-dev/rspack/blob/19f07b50cccabb05ec3eae47c79fb4d0a6889d11/crates/rspack_core/src/utils/property_name.rs#L9",
        dialect: "rust",
        native: Some(native_count_3),
        rust: Some(native_count_3),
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
        index: 14469usize,
        id: "4cb07b18a7356ac5",
        pattern: "^[A-Za-z_][0-9A-Za-z_]*$",
        engine: "Rust regex",
        url: "https://github.com/colbymchenry/codegraph/blob/6a056ec5db35172f9dc348f87b54ea415aa5169e/codegraph-kernel/src/csharp.rs#L75",
        dialect: "rust",
        native: Some(native_count_4),
        rust: Some(native_count_4),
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
        index: 11608usize,
        id: "5a5fdfc5fd132285",
        pattern: "^[a-zA-Z_][a-zA-Z0-9_]*$",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/query/src/promql/planner.rs#L134",
        dialect: "rust",
        native: Some(native_count_5),
        rust: Some(native_count_5),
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
        index: 14470usize,
        id: "c8891cd03482be52",
        pattern: "^[A-Z][A-Za-z0-9_]*$",
        engine: "Rust regex",
        url: "https://github.com/colbymchenry/codegraph/blob/6a056ec5db35172f9dc348f87b54ea415aa5169e/codegraph-kernel/src/csharp.rs#L80",
        dialect: "rust",
        native: Some(native_count_6),
        rust: Some(native_count_6),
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
        index: 14153usize,
        id: "89ec08e28e6357f8",
        pattern: "^[a-z][-a-z0-9_]*\\$?$",
        engine: "Rust regex",
        url: "https://github.com/warpdotdev/warp/blob/066ec71b736fc3755e29f58f733deadbdac3d1af/app/src/uri/docker.rs#L72",
        dialect: "rust",
        native: Some(native_count_7),
        rust: Some(native_count_7),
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
        index: 14299usize,
        id: "142c47708135bea2",
        pattern: "^[a-zA-Z0-9][ a-zA-Z0-9-_\\.@]{0,63}$",
        engine: "Rust regex",
        url: "https://github.com/kanidm/kanidm/blob/6666b8f692d3c176d8854d44e8af7236409aa65d/server/lib/src/value.rs#L71",
        dialect: "rust",
        native: Some(native_count_8),
        rust: Some(native_count_8),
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
        index: 14298usize,
        id: "a5a526de769dae80",
        pattern: "^[a-z][a-z0-9-_\\.]{0,63}$",
        engine: "Rust regex",
        url: "https://github.com/kanidm/kanidm/blob/6666b8f692d3c176d8854d44e8af7236409aa65d/server/lib/src/value.rs#L65",
        dialect: "rust",
        native: Some(native_count_9),
        rust: Some(native_count_9),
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
        index: 10994usize,
        id: "d1b6f8286ca1e24b",
        pattern: "^[-+]Subproject commit ([0-9a-f]{40})(-dirty)?$",
        engine: "Rust regex",
        url: "https://github.com/dandavison/delta/blob/95a0e224f55ccfdf3a7d1278fdea98a3edb9fbf4/src/handlers/submodule.rs#L54",
        dialect: "rust",
        native: Some(native_count_10),
        rust: Some(native_count_10),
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
        index: 14490usize,
        id: "3aa24bd72a419a96",
        pattern: "^[a-zA-Z0-9_\\-]+$",
        engine: "Rust regex",
        url: "https://github.com/brave/adblock-rust/blob/2b7ebab7bd59c4d1a470adb5a6624b35a7d8236a/src/filters/network.rs#L25",
        dialect: "rust",
        native: Some(native_count_11),
        rust: Some(native_count_11),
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
        index: 14242usize,
        id: "3c07357daee870bd",
        pattern: "^[A-Za-z0-9_/\\.-]+$",
        engine: "Rust regex",
        url: "https://github.com/rustfs/rustfs/blob/79bd6fa862cfa7fcdc81540edd0c6a228c824449/crates/policy/src/arn.rs#L34",
        dialect: "rust",
        native: Some(native_count_12),
        rust: Some(native_count_12),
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
        index: 14488usize,
        id: "afe2d07e4444a893",
        pattern: "^[A-Za-z_ ]+$",
        engine: "Rust regex",
        url: "https://github.com/cube-js/cube/blob/f00645aabe4a605a218b0e67250567b531dae026/rust/cubesql/cubesql/src/compile/engine/df/wrapper.rs#L680",
        dialect: "rust",
        native: Some(native_count_13),
        rust: Some(native_count_13),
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
        index: 14169usize,
        id: "bb45fdef5025001e",
        pattern: "^[-+]+$",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/cloud/psql_cmd.rs#L18",
        dialect: "rust",
        native: Some(native_count_14),
        rust: Some(native_count_14),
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
        index: 11035usize,
        id: "efb4da3ac3892077",
        pattern: "^[0-9A-Za-z\\-]+:",
        engine: "Rust regex",
        url: "https://github.com/getzola/zola/blob/5835ee8ea605ae7bc6a8dba28f032233a6c00b43/components/markdown/src/markdown.rs#L48",
        dialect: "rust",
        native: Some(native_count_15),
        rust: Some(native_count_15),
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
        index: 11506usize,
        id: "7ffaf32904521152",
        pattern: "^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\\.[a-zA-Z]{2,}$",
        engine: "Rust regex",
        url: "https://github.com/biomejs/biome/blob/e2fc03669886732ac9c768aa00f3ffae46241848/crates/biome_js_analyze/src/lint/security/no_secrets.rs#L368",
        dialect: "rust",
        native: Some(native_count_16),
        rust: Some(native_count_16),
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
        index: 14682usize,
        id: "580d5bd50b0d78c6",
        pattern: "^[A-Za-z0-9_:-]{1,64}$",
        engine: "Rust regex",
        url: "https://github.com/onepointconsulting/rust-bot/blob/518aa4cbe50b6dd0cc469ce743b3666a2f4f282d/src/channels/websocket/runtime.rs#L141",
        dialect: "rust",
        native: Some(native_count_17),
        rust: Some(native_count_17),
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
        index: 11103usize,
        id: "16a5c26e134b7557",
        pattern: "^[0-9a-f]{64}\\.json$",
        engine: "Rust regex",
        url: "https://github.com/casey/just/blob/b20386abdbae867a49cdff6c3c0f2b547faa9b23/src/subcommand.rs#L358",
        dialect: "rust",
        native: Some(native_count_18),
        rust: Some(native_count_18),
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
        index: 14301usize,
        id: "ea43eaf1e5a5e81a",
        pattern: "^[0-9a-fA-F]{8}-[0-9a-fA-F]{8}-[0-9a-fA-F]{8}-[0-9a-fA-F]{8}$",
        engine: "Rust regex",
        url: "https://github.com/kanidm/kanidm/blob/6666b8f692d3c176d8854d44e8af7236409aa65d/server/lib/src/value.rs#L87",
        dialect: "rust",
        native: Some(native_count_19),
        rust: Some(native_count_19),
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
        index: 14741usize,
        id: "52cd3ccf2038430a",
        pattern: "^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$",
        engine: "Rust regex",
        url: "https://github.com/YUxiangLuo/miao/blob/32ef8ed61bff8eb5d6d1d4735d7c97703bd96cf2/crates/miao-core/src/validation.rs#L7",
        dialect: "rust",
        native: Some(native_count_20),
        rust: Some(native_count_20),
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
        index: 14322usize,
        id: "856c9296325aa919",
        pattern: "(?i)^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$",
        engine: "Rust regex",
        url: "https://github.com/aannoo/hcom/blob/79ebde134c4d29b5ba64e5c9839a12bedb7ee125/src/identity.rs#L11",
        dialect: "rust",
        native: Some(native_count_21),
        rust: Some(native_count_21),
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
        index: 11041usize,
        id: "4d0555d1daa1b6e1",
        pattern: "^[0-9]*[a-zA-Z_@][0-9a-zA-Z_@]*$",
        engine: "Rust regex",
        url: "https://github.com/vectordotdev/vrl/blob/eae43fef51bbe122a87281b5edfae5e03fe8d168/src/path/owned.rs#L411",
        dialect: "rust",
        native: Some(native_count_22),
        rust: Some(native_count_22),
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
        index: 11063usize,
        id: "55dd726034e74921",
        pattern: "^[0-9]{0,6}",
        engine: "Rust regex",
        url: "https://github.com/tikv/tikv/blob/1ef0a1961c2f1647736730dfe72eefd8251ab778/components/tidb_query_datatype/src/codec/mysql/time/interval.rs#L121",
        dialect: "rust",
        native: Some(native_count_23),
        rust: Some(native_count_23),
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
        index: 11001usize,
        id: "aa05c75727ea07a1",
        pattern: "^[-]?[Pp]",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/sql/src/statements/transform/expand_interval.rs#L31",
        dialect: "rust",
        native: Some(native_count_24),
        rust: Some(native_count_24),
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
        index: 14244usize,
        id: "1ae2677aea5ee83c",
        pattern: "^-?[0-9]+$",
        engine: "Rust regex",
        url: "https://github.com/kanaka/mal/blob/2bbfaa54cca4908efc90b4173b1406e260788e8a/impls/rust/reader.rs#L36",
        dialect: "rust",
        native: Some(native_count_25),
        rust: Some(native_count_25),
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
        index: 12354usize,
        id: "014bff5112698030",
        pattern: "^__meta_datanode_stat-([0-9]+)-([0-9]+)$",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/meta-srv/src/key/datanode.rs#L33",
        dialect: "rust",
        native: Some(native_count_26),
        rust: Some(native_count_26),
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
        index: 12353usize,
        id: "09d2ae21fa31270c",
        pattern: "^__meta_datanode_lease-([0-9]+)-([0-9]+)$",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/common/meta/src/datanode.rs#L37",
        dialect: "rust",
        native: Some(native_count_27),
        rust: Some(native_count_27),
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
        index: 12355usize,
        id: "9394212b23dfdd64",
        pattern: "^__meta_inactive_region-([0-9]+)-([0-9]+)-([0-9]+)$",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/common/meta/src/datanode.rs#L41",
        dialect: "rust",
        native: Some(native_count_28),
        rust: Some(native_count_28),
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
        index: 14733usize,
        id: "28cf2e3160c36aaf",
        pattern: "^MAIL_IMAP_([A-Z0-9_]+)_HOST$",
        engine: "Rust regex",
        url: "https://github.com/tecnologicachile/mail-mcp/blob/26827b5f2f61ebbfb5bfe0eeeb039ede39b13ea4/src/config.rs#L138",
        dialect: "rust",
        native: Some(native_count_29),
        rust: Some(native_count_29),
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
        index: 14735usize,
        id: "41a0c8f6ae7df0d9",
        pattern: "^MAIL_GRAPH_([A-Z0-9_]+)_PROVIDER$",
        engine: "Rust regex",
        url: "https://github.com/tecnologicachile/mail-mcp/blob/26827b5f2f61ebbfb5bfe0eeeb039ede39b13ea4/src/config.rs#L370",
        dialect: "rust",
        native: Some(native_count_30),
        rust: Some(native_count_30),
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
        index: 14737usize,
        id: "78532af4629569be",
        pattern: "^MAIL_SMTP_([A-Z0-9_]+)_HOST$",
        engine: "Rust regex",
        url: "https://github.com/tecnologicachile/mail-mcp/blob/26827b5f2f61ebbfb5bfe0eeeb039ede39b13ea4/src/config.rs#L487",
        dialect: "rust",
        native: Some(native_count_31),
        rust: Some(native_count_31),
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
    fn setup_native_a7fbc775bc23b750(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A7FBC775BC23B750,
        GROUP_NAME,
        "count_rust_p_d_0_9a_a7fbc775bc23b750"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a7fbc775bc23b750)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a7fbc775bc23b750)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a7fbc775bc23b750)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a7fbc775bc23b750)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a7fbc775bc23b750)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a7fbc775bc23b750)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a7fbc775bc23b750)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a7fbc775bc23b750)]
    #[bench::space_run(args = (8usize), setup = setup_native_a7fbc775bc23b750)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a7fbc775bc23b750)]
    #[bench::alternating(args = (10usize), setup = setup_native_a7fbc775bc23b750)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a7fbc775bc23b750)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a7fbc775bc23b750)]
    fn native_a7fbc775bc23b750(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a7fbc775bc23b750"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a7fbc775bc23b750(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A7FBC775BC23B750,
        GROUP_NAME,
        "count_rust_p_d_0_9a_a7fbc775bc23b750"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a7fbc775bc23b750)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a7fbc775bc23b750)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a7fbc775bc23b750)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a7fbc775bc23b750)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a7fbc775bc23b750)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a7fbc775bc23b750)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a7fbc775bc23b750)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a7fbc775bc23b750)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a7fbc775bc23b750)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a7fbc775bc23b750)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a7fbc775bc23b750)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a7fbc775bc23b750)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a7fbc775bc23b750)]
    fn reference_a7fbc775bc23b750(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a7fbc775bc23b750"
        );
        std::hint::black_box(result)
    }
    fn setup_native_18c2c8fa4c7a2eb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_18C2C8FA4C7A2EB3,
        GROUP_NAME,
        "count_rust_a_za_z_a_18c2c8fa4c7a2eb3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_18c2c8fa4c7a2eb3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_18c2c8fa4c7a2eb3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_18c2c8fa4c7a2eb3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_18c2c8fa4c7a2eb3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_18c2c8fa4c7a2eb3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_18c2c8fa4c7a2eb3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_18c2c8fa4c7a2eb3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_18c2c8fa4c7a2eb3)]
    #[bench::space_run(args = (8usize), setup = setup_native_18c2c8fa4c7a2eb3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_18c2c8fa4c7a2eb3)]
    #[bench::alternating(args = (10usize), setup = setup_native_18c2c8fa4c7a2eb3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_18c2c8fa4c7a2eb3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_18c2c8fa4c7a2eb3)]
    fn native_18c2c8fa4c7a2eb3(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_18c2c8fa4c7a2eb3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_18c2c8fa4c7a2eb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_18C2C8FA4C7A2EB3,
        GROUP_NAME,
        "count_rust_a_za_z_a_18c2c8fa4c7a2eb3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_18c2c8fa4c7a2eb3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_18c2c8fa4c7a2eb3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_18c2c8fa4c7a2eb3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_18c2c8fa4c7a2eb3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_18c2c8fa4c7a2eb3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_18c2c8fa4c7a2eb3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_18c2c8fa4c7a2eb3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_18c2c8fa4c7a2eb3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_18c2c8fa4c7a2eb3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_18c2c8fa4c7a2eb3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_18c2c8fa4c7a2eb3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_18c2c8fa4c7a2eb3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_18c2c8fa4c7a2eb3)]
    fn reference_18c2c8fa4c7a2eb3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_18c2c8fa4c7a2eb3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4468319cf9dc9e49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4468319CF9DC9E49,
        GROUP_NAME,
        "count_rust_a_za_z_a_4468319cf9dc9e49"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4468319cf9dc9e49)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4468319cf9dc9e49)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4468319cf9dc9e49)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4468319cf9dc9e49)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4468319cf9dc9e49)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4468319cf9dc9e49)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4468319cf9dc9e49)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4468319cf9dc9e49)]
    #[bench::space_run(args = (8usize), setup = setup_native_4468319cf9dc9e49)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4468319cf9dc9e49)]
    #[bench::alternating(args = (10usize), setup = setup_native_4468319cf9dc9e49)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4468319cf9dc9e49)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4468319cf9dc9e49)]
    fn native_4468319cf9dc9e49(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4468319cf9dc9e49"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4468319cf9dc9e49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4468319CF9DC9E49,
        GROUP_NAME,
        "count_rust_a_za_z_a_4468319cf9dc9e49"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4468319cf9dc9e49)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4468319cf9dc9e49)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4468319cf9dc9e49)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4468319cf9dc9e49)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4468319cf9dc9e49)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4468319cf9dc9e49)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4468319cf9dc9e49)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4468319cf9dc9e49)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4468319cf9dc9e49)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4468319cf9dc9e49)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4468319cf9dc9e49)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4468319cf9dc9e49)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4468319cf9dc9e49)]
    fn reference_4468319cf9dc9e49(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4468319cf9dc9e49"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4c5dde7792cd4fe5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4C5DDE7792CD4FE5,
        GROUP_NAME,
        "count_rust_a_za_z_a_4c5dde7792cd4fe5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4c5dde7792cd4fe5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4c5dde7792cd4fe5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4c5dde7792cd4fe5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4c5dde7792cd4fe5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4c5dde7792cd4fe5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4c5dde7792cd4fe5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4c5dde7792cd4fe5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4c5dde7792cd4fe5)]
    #[bench::space_run(args = (8usize), setup = setup_native_4c5dde7792cd4fe5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4c5dde7792cd4fe5)]
    #[bench::alternating(args = (10usize), setup = setup_native_4c5dde7792cd4fe5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4c5dde7792cd4fe5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4c5dde7792cd4fe5)]
    fn native_4c5dde7792cd4fe5(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4c5dde7792cd4fe5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4c5dde7792cd4fe5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4C5DDE7792CD4FE5,
        GROUP_NAME,
        "count_rust_a_za_z_a_4c5dde7792cd4fe5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4c5dde7792cd4fe5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4c5dde7792cd4fe5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4c5dde7792cd4fe5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4c5dde7792cd4fe5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4c5dde7792cd4fe5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4c5dde7792cd4fe5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4c5dde7792cd4fe5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4c5dde7792cd4fe5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4c5dde7792cd4fe5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4c5dde7792cd4fe5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4c5dde7792cd4fe5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4c5dde7792cd4fe5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4c5dde7792cd4fe5)]
    fn reference_4c5dde7792cd4fe5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4c5dde7792cd4fe5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4cb07b18a7356ac5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4CB07B18A7356AC5,
        GROUP_NAME,
        "count_rust_a_za_z_0_4cb07b18a7356ac5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4cb07b18a7356ac5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4cb07b18a7356ac5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4cb07b18a7356ac5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4cb07b18a7356ac5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4cb07b18a7356ac5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4cb07b18a7356ac5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4cb07b18a7356ac5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4cb07b18a7356ac5)]
    #[bench::space_run(args = (8usize), setup = setup_native_4cb07b18a7356ac5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4cb07b18a7356ac5)]
    #[bench::alternating(args = (10usize), setup = setup_native_4cb07b18a7356ac5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4cb07b18a7356ac5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4cb07b18a7356ac5)]
    fn native_4cb07b18a7356ac5(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4cb07b18a7356ac5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4cb07b18a7356ac5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4CB07B18A7356AC5,
        GROUP_NAME,
        "count_rust_a_za_z_0_4cb07b18a7356ac5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4cb07b18a7356ac5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4cb07b18a7356ac5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4cb07b18a7356ac5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4cb07b18a7356ac5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4cb07b18a7356ac5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4cb07b18a7356ac5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4cb07b18a7356ac5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4cb07b18a7356ac5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4cb07b18a7356ac5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4cb07b18a7356ac5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4cb07b18a7356ac5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4cb07b18a7356ac5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4cb07b18a7356ac5)]
    fn reference_4cb07b18a7356ac5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4cb07b18a7356ac5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5a5fdfc5fd132285(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5A5FDFC5FD132285,
        GROUP_NAME,
        "count_rust_a_za_z_a_5a5fdfc5fd132285"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5a5fdfc5fd132285)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5a5fdfc5fd132285)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5a5fdfc5fd132285)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5a5fdfc5fd132285)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5a5fdfc5fd132285)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5a5fdfc5fd132285)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5a5fdfc5fd132285)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5a5fdfc5fd132285)]
    #[bench::space_run(args = (8usize), setup = setup_native_5a5fdfc5fd132285)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5a5fdfc5fd132285)]
    #[bench::alternating(args = (10usize), setup = setup_native_5a5fdfc5fd132285)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5a5fdfc5fd132285)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5a5fdfc5fd132285)]
    fn native_5a5fdfc5fd132285(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5a5fdfc5fd132285"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5a5fdfc5fd132285(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5A5FDFC5FD132285,
        GROUP_NAME,
        "count_rust_a_za_z_a_5a5fdfc5fd132285"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5a5fdfc5fd132285)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5a5fdfc5fd132285)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5a5fdfc5fd132285)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5a5fdfc5fd132285)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5a5fdfc5fd132285)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5a5fdfc5fd132285)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5a5fdfc5fd132285)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5a5fdfc5fd132285)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5a5fdfc5fd132285)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5a5fdfc5fd132285)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5a5fdfc5fd132285)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5a5fdfc5fd132285)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5a5fdfc5fd132285)]
    fn reference_5a5fdfc5fd132285(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5a5fdfc5fd132285"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c8891cd03482be52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C8891CD03482BE52,
        GROUP_NAME,
        "count_rust_a_z_a_za_c8891cd03482be52"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c8891cd03482be52)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c8891cd03482be52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c8891cd03482be52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c8891cd03482be52)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c8891cd03482be52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c8891cd03482be52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c8891cd03482be52)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c8891cd03482be52)]
    #[bench::space_run(args = (8usize), setup = setup_native_c8891cd03482be52)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c8891cd03482be52)]
    #[bench::alternating(args = (10usize), setup = setup_native_c8891cd03482be52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c8891cd03482be52)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c8891cd03482be52)]
    fn native_c8891cd03482be52(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c8891cd03482be52"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c8891cd03482be52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C8891CD03482BE52,
        GROUP_NAME,
        "count_rust_a_z_a_za_c8891cd03482be52"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c8891cd03482be52)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c8891cd03482be52)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c8891cd03482be52)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c8891cd03482be52)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c8891cd03482be52)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c8891cd03482be52)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c8891cd03482be52)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c8891cd03482be52)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c8891cd03482be52)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c8891cd03482be52)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c8891cd03482be52)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c8891cd03482be52)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c8891cd03482be52)]
    fn reference_c8891cd03482be52(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c8891cd03482be52"
        );
        std::hint::black_box(result)
    }
    fn setup_native_89ec08e28e6357f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_89EC08E28E6357F8,
        GROUP_NAME,
        "count_rust_a_z_a_z0_89ec08e28e6357f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_89ec08e28e6357f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_89ec08e28e6357f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_89ec08e28e6357f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_89ec08e28e6357f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_89ec08e28e6357f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_89ec08e28e6357f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_89ec08e28e6357f8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_89ec08e28e6357f8)]
    #[bench::space_run(args = (8usize), setup = setup_native_89ec08e28e6357f8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_89ec08e28e6357f8)]
    #[bench::alternating(args = (10usize), setup = setup_native_89ec08e28e6357f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_89ec08e28e6357f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_89ec08e28e6357f8)]
    fn native_89ec08e28e6357f8(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_89ec08e28e6357f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_89ec08e28e6357f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_89EC08E28E6357F8,
        GROUP_NAME,
        "count_rust_a_z_a_z0_89ec08e28e6357f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_89ec08e28e6357f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_89ec08e28e6357f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_89ec08e28e6357f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_89ec08e28e6357f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_89ec08e28e6357f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_89ec08e28e6357f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_89ec08e28e6357f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_89ec08e28e6357f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_89ec08e28e6357f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_89ec08e28e6357f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_89ec08e28e6357f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_89ec08e28e6357f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_89ec08e28e6357f8)]
    fn reference_89ec08e28e6357f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_89ec08e28e6357f8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_142c47708135bea2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_142C47708135BEA2,
        GROUP_NAME,
        "count_rust_a_za_z0_9_142c47708135bea2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_142c47708135bea2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_142c47708135bea2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_142c47708135bea2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_142c47708135bea2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_142c47708135bea2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_142c47708135bea2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_142c47708135bea2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_142c47708135bea2)]
    #[bench::space_run(args = (8usize), setup = setup_native_142c47708135bea2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_142c47708135bea2)]
    #[bench::alternating(args = (10usize), setup = setup_native_142c47708135bea2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_142c47708135bea2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_142c47708135bea2)]
    fn native_142c47708135bea2(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_142c47708135bea2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_142c47708135bea2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_142C47708135BEA2,
        GROUP_NAME,
        "count_rust_a_za_z0_9_142c47708135bea2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_142c47708135bea2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_142c47708135bea2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_142c47708135bea2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_142c47708135bea2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_142c47708135bea2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_142c47708135bea2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_142c47708135bea2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_142c47708135bea2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_142c47708135bea2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_142c47708135bea2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_142c47708135bea2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_142c47708135bea2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_142c47708135bea2)]
    fn reference_142c47708135bea2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_142c47708135bea2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a5a526de769dae80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A5A526DE769DAE80,
        GROUP_NAME,
        "count_rust_a_z_a_z0_a5a526de769dae80"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a5a526de769dae80)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a5a526de769dae80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a5a526de769dae80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a5a526de769dae80)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a5a526de769dae80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a5a526de769dae80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a5a526de769dae80)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a5a526de769dae80)]
    #[bench::space_run(args = (8usize), setup = setup_native_a5a526de769dae80)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a5a526de769dae80)]
    #[bench::alternating(args = (10usize), setup = setup_native_a5a526de769dae80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a5a526de769dae80)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a5a526de769dae80)]
    fn native_a5a526de769dae80(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a5a526de769dae80"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a5a526de769dae80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A5A526DE769DAE80,
        GROUP_NAME,
        "count_rust_a_z_a_z0_a5a526de769dae80"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a5a526de769dae80)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a5a526de769dae80)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a5a526de769dae80)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a5a526de769dae80)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a5a526de769dae80)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a5a526de769dae80)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a5a526de769dae80)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a5a526de769dae80)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a5a526de769dae80)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a5a526de769dae80)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a5a526de769dae80)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a5a526de769dae80)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a5a526de769dae80)]
    fn reference_a5a526de769dae80(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a5a526de769dae80"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d1b6f8286ca1e24b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D1B6F8286CA1E24B,
        GROUP_NAME,
        "count_rust_subproject_commit_0_9a_d1b6f8286ca1e24b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d1b6f8286ca1e24b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d1b6f8286ca1e24b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d1b6f8286ca1e24b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d1b6f8286ca1e24b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d1b6f8286ca1e24b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d1b6f8286ca1e24b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d1b6f8286ca1e24b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d1b6f8286ca1e24b)]
    #[bench::space_run(args = (8usize), setup = setup_native_d1b6f8286ca1e24b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d1b6f8286ca1e24b)]
    #[bench::alternating(args = (10usize), setup = setup_native_d1b6f8286ca1e24b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d1b6f8286ca1e24b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d1b6f8286ca1e24b)]
    fn native_d1b6f8286ca1e24b(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d1b6f8286ca1e24b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d1b6f8286ca1e24b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D1B6F8286CA1E24B,
        GROUP_NAME,
        "count_rust_subproject_commit_0_9a_d1b6f8286ca1e24b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d1b6f8286ca1e24b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d1b6f8286ca1e24b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d1b6f8286ca1e24b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d1b6f8286ca1e24b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d1b6f8286ca1e24b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d1b6f8286ca1e24b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d1b6f8286ca1e24b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d1b6f8286ca1e24b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d1b6f8286ca1e24b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d1b6f8286ca1e24b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d1b6f8286ca1e24b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d1b6f8286ca1e24b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d1b6f8286ca1e24b)]
    fn reference_d1b6f8286ca1e24b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d1b6f8286ca1e24b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3aa24bd72a419a96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3AA24BD72A419A96,
        GROUP_NAME,
        "count_rust_a_za_z0_9_3aa24bd72a419a96"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3aa24bd72a419a96)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3aa24bd72a419a96)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3aa24bd72a419a96)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3aa24bd72a419a96)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3aa24bd72a419a96)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3aa24bd72a419a96)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3aa24bd72a419a96)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3aa24bd72a419a96)]
    #[bench::space_run(args = (8usize), setup = setup_native_3aa24bd72a419a96)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3aa24bd72a419a96)]
    #[bench::alternating(args = (10usize), setup = setup_native_3aa24bd72a419a96)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3aa24bd72a419a96)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3aa24bd72a419a96)]
    fn native_3aa24bd72a419a96(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3aa24bd72a419a96"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3aa24bd72a419a96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3AA24BD72A419A96,
        GROUP_NAME,
        "count_rust_a_za_z0_9_3aa24bd72a419a96"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3aa24bd72a419a96)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3aa24bd72a419a96)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3aa24bd72a419a96)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3aa24bd72a419a96)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3aa24bd72a419a96)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3aa24bd72a419a96)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3aa24bd72a419a96)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3aa24bd72a419a96)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3aa24bd72a419a96)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3aa24bd72a419a96)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3aa24bd72a419a96)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3aa24bd72a419a96)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3aa24bd72a419a96)]
    fn reference_3aa24bd72a419a96(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3aa24bd72a419a96"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3c07357daee870bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3C07357DAEE870BD,
        GROUP_NAME,
        "count_rust_a_za_z0_9_3c07357daee870bd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3c07357daee870bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3c07357daee870bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3c07357daee870bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3c07357daee870bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3c07357daee870bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3c07357daee870bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3c07357daee870bd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3c07357daee870bd)]
    #[bench::space_run(args = (8usize), setup = setup_native_3c07357daee870bd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3c07357daee870bd)]
    #[bench::alternating(args = (10usize), setup = setup_native_3c07357daee870bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3c07357daee870bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3c07357daee870bd)]
    fn native_3c07357daee870bd(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3c07357daee870bd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3c07357daee870bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3C07357DAEE870BD,
        GROUP_NAME,
        "count_rust_a_za_z0_9_3c07357daee870bd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3c07357daee870bd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3c07357daee870bd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3c07357daee870bd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3c07357daee870bd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3c07357daee870bd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3c07357daee870bd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3c07357daee870bd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3c07357daee870bd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3c07357daee870bd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3c07357daee870bd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3c07357daee870bd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3c07357daee870bd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3c07357daee870bd)]
    fn reference_3c07357daee870bd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3c07357daee870bd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_afe2d07e4444a893(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AFE2D07E4444A893,
        GROUP_NAME,
        "count_rust_a_za_z_afe2d07e4444a893"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_afe2d07e4444a893)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_afe2d07e4444a893)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_afe2d07e4444a893)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_afe2d07e4444a893)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_afe2d07e4444a893)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_afe2d07e4444a893)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_afe2d07e4444a893)]
    #[bench::zero_run(args = (7usize), setup = setup_native_afe2d07e4444a893)]
    #[bench::space_run(args = (8usize), setup = setup_native_afe2d07e4444a893)]
    #[bench::newline_run(args = (9usize), setup = setup_native_afe2d07e4444a893)]
    #[bench::alternating(args = (10usize), setup = setup_native_afe2d07e4444a893)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_afe2d07e4444a893)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_afe2d07e4444a893)]
    fn native_afe2d07e4444a893(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_afe2d07e4444a893"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_afe2d07e4444a893(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AFE2D07E4444A893,
        GROUP_NAME,
        "count_rust_a_za_z_afe2d07e4444a893"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_afe2d07e4444a893)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_afe2d07e4444a893)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_afe2d07e4444a893)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_afe2d07e4444a893)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_afe2d07e4444a893)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_afe2d07e4444a893)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_afe2d07e4444a893)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_afe2d07e4444a893)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_afe2d07e4444a893)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_afe2d07e4444a893)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_afe2d07e4444a893)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_afe2d07e4444a893)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_afe2d07e4444a893)]
    fn reference_afe2d07e4444a893(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_afe2d07e4444a893"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bb45fdef5025001e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BB45FDEF5025001E,
        GROUP_NAME,
        "count_rust_pattern_bb45fdef5025001e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bb45fdef5025001e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bb45fdef5025001e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bb45fdef5025001e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bb45fdef5025001e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bb45fdef5025001e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bb45fdef5025001e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bb45fdef5025001e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bb45fdef5025001e)]
    #[bench::space_run(args = (8usize), setup = setup_native_bb45fdef5025001e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bb45fdef5025001e)]
    #[bench::alternating(args = (10usize), setup = setup_native_bb45fdef5025001e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bb45fdef5025001e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bb45fdef5025001e)]
    fn native_bb45fdef5025001e(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bb45fdef5025001e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bb45fdef5025001e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BB45FDEF5025001E,
        GROUP_NAME,
        "count_rust_pattern_bb45fdef5025001e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bb45fdef5025001e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bb45fdef5025001e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bb45fdef5025001e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bb45fdef5025001e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bb45fdef5025001e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bb45fdef5025001e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bb45fdef5025001e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bb45fdef5025001e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bb45fdef5025001e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bb45fdef5025001e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bb45fdef5025001e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bb45fdef5025001e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bb45fdef5025001e)]
    fn reference_bb45fdef5025001e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bb45fdef5025001e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_efb4da3ac3892077(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EFB4DA3AC3892077,
        GROUP_NAME,
        "count_rust_0_9a_za_z_efb4da3ac3892077"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_efb4da3ac3892077)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_efb4da3ac3892077)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_efb4da3ac3892077)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_efb4da3ac3892077)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_efb4da3ac3892077)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_efb4da3ac3892077)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_efb4da3ac3892077)]
    #[bench::zero_run(args = (7usize), setup = setup_native_efb4da3ac3892077)]
    #[bench::space_run(args = (8usize), setup = setup_native_efb4da3ac3892077)]
    #[bench::newline_run(args = (9usize), setup = setup_native_efb4da3ac3892077)]
    #[bench::alternating(args = (10usize), setup = setup_native_efb4da3ac3892077)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_efb4da3ac3892077)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_efb4da3ac3892077)]
    fn native_efb4da3ac3892077(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_efb4da3ac3892077"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_efb4da3ac3892077(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EFB4DA3AC3892077,
        GROUP_NAME,
        "count_rust_0_9a_za_z_efb4da3ac3892077"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_efb4da3ac3892077)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_efb4da3ac3892077)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_efb4da3ac3892077)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_efb4da3ac3892077)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_efb4da3ac3892077)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_efb4da3ac3892077)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_efb4da3ac3892077)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_efb4da3ac3892077)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_efb4da3ac3892077)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_efb4da3ac3892077)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_efb4da3ac3892077)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_efb4da3ac3892077)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_efb4da3ac3892077)]
    fn reference_efb4da3ac3892077(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_efb4da3ac3892077"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7ffaf32904521152(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7FFAF32904521152,
        GROUP_NAME,
        "count_rust_a_za_z0_9_7ffaf32904521152"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7ffaf32904521152)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7ffaf32904521152)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7ffaf32904521152)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7ffaf32904521152)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7ffaf32904521152)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7ffaf32904521152)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7ffaf32904521152)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7ffaf32904521152)]
    #[bench::space_run(args = (8usize), setup = setup_native_7ffaf32904521152)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7ffaf32904521152)]
    #[bench::alternating(args = (10usize), setup = setup_native_7ffaf32904521152)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7ffaf32904521152)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7ffaf32904521152)]
    fn native_7ffaf32904521152(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7ffaf32904521152"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7ffaf32904521152(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7FFAF32904521152,
        GROUP_NAME,
        "count_rust_a_za_z0_9_7ffaf32904521152"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7ffaf32904521152)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7ffaf32904521152)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7ffaf32904521152)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7ffaf32904521152)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7ffaf32904521152)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7ffaf32904521152)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7ffaf32904521152)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7ffaf32904521152)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7ffaf32904521152)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7ffaf32904521152)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7ffaf32904521152)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7ffaf32904521152)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7ffaf32904521152)]
    fn reference_7ffaf32904521152(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7ffaf32904521152"
        );
        std::hint::black_box(result)
    }
    fn setup_native_580d5bd50b0d78c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_580D5BD50B0D78C6,
        GROUP_NAME,
        "count_rust_a_za_z0_9_580d5bd50b0d78c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_580d5bd50b0d78c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_580d5bd50b0d78c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_580d5bd50b0d78c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_580d5bd50b0d78c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_580d5bd50b0d78c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_580d5bd50b0d78c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_580d5bd50b0d78c6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_580d5bd50b0d78c6)]
    #[bench::space_run(args = (8usize), setup = setup_native_580d5bd50b0d78c6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_580d5bd50b0d78c6)]
    #[bench::alternating(args = (10usize), setup = setup_native_580d5bd50b0d78c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_580d5bd50b0d78c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_580d5bd50b0d78c6)]
    fn native_580d5bd50b0d78c6(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_580d5bd50b0d78c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_580d5bd50b0d78c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_580D5BD50B0D78C6,
        GROUP_NAME,
        "count_rust_a_za_z0_9_580d5bd50b0d78c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_580d5bd50b0d78c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_580d5bd50b0d78c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_580d5bd50b0d78c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_580d5bd50b0d78c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_580d5bd50b0d78c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_580d5bd50b0d78c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_580d5bd50b0d78c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_580d5bd50b0d78c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_580d5bd50b0d78c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_580d5bd50b0d78c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_580d5bd50b0d78c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_580d5bd50b0d78c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_580d5bd50b0d78c6)]
    fn reference_580d5bd50b0d78c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_580d5bd50b0d78c6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_16a5c26e134b7557(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_16A5C26E134B7557,
        GROUP_NAME,
        "count_rust_0_9a_f_64_16a5c26e134b7557"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_16a5c26e134b7557)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_16a5c26e134b7557)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_16a5c26e134b7557)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_16a5c26e134b7557)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_16a5c26e134b7557)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_16a5c26e134b7557)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_16a5c26e134b7557)]
    #[bench::zero_run(args = (7usize), setup = setup_native_16a5c26e134b7557)]
    #[bench::space_run(args = (8usize), setup = setup_native_16a5c26e134b7557)]
    #[bench::newline_run(args = (9usize), setup = setup_native_16a5c26e134b7557)]
    #[bench::alternating(args = (10usize), setup = setup_native_16a5c26e134b7557)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_16a5c26e134b7557)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_16a5c26e134b7557)]
    fn native_16a5c26e134b7557(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_16a5c26e134b7557"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_16a5c26e134b7557(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_16A5C26E134B7557,
        GROUP_NAME,
        "count_rust_0_9a_f_64_16a5c26e134b7557"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_16a5c26e134b7557)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_16a5c26e134b7557)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_16a5c26e134b7557)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_16a5c26e134b7557)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_16a5c26e134b7557)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_16a5c26e134b7557)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_16a5c26e134b7557)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_16a5c26e134b7557)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_16a5c26e134b7557)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_16a5c26e134b7557)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_16a5c26e134b7557)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_16a5c26e134b7557)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_16a5c26e134b7557)]
    fn reference_16a5c26e134b7557(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_16a5c26e134b7557"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ea43eaf1e5a5e81a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EA43EAF1E5A5E81A,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_ea43eaf1e5a5e81a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ea43eaf1e5a5e81a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ea43eaf1e5a5e81a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ea43eaf1e5a5e81a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ea43eaf1e5a5e81a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ea43eaf1e5a5e81a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ea43eaf1e5a5e81a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ea43eaf1e5a5e81a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ea43eaf1e5a5e81a)]
    #[bench::space_run(args = (8usize), setup = setup_native_ea43eaf1e5a5e81a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ea43eaf1e5a5e81a)]
    #[bench::alternating(args = (10usize), setup = setup_native_ea43eaf1e5a5e81a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ea43eaf1e5a5e81a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ea43eaf1e5a5e81a)]
    fn native_ea43eaf1e5a5e81a(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ea43eaf1e5a5e81a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ea43eaf1e5a5e81a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EA43EAF1E5A5E81A,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_ea43eaf1e5a5e81a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ea43eaf1e5a5e81a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ea43eaf1e5a5e81a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ea43eaf1e5a5e81a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ea43eaf1e5a5e81a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ea43eaf1e5a5e81a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ea43eaf1e5a5e81a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ea43eaf1e5a5e81a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ea43eaf1e5a5e81a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ea43eaf1e5a5e81a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ea43eaf1e5a5e81a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ea43eaf1e5a5e81a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ea43eaf1e5a5e81a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ea43eaf1e5a5e81a)]
    fn reference_ea43eaf1e5a5e81a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ea43eaf1e5a5e81a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_52cd3ccf2038430a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_52CD3CCF2038430A,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_52cd3ccf2038430a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_52cd3ccf2038430a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_52cd3ccf2038430a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_52cd3ccf2038430a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_52cd3ccf2038430a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_52cd3ccf2038430a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_52cd3ccf2038430a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_52cd3ccf2038430a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_52cd3ccf2038430a)]
    #[bench::space_run(args = (8usize), setup = setup_native_52cd3ccf2038430a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_52cd3ccf2038430a)]
    #[bench::alternating(args = (10usize), setup = setup_native_52cd3ccf2038430a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_52cd3ccf2038430a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_52cd3ccf2038430a)]
    fn native_52cd3ccf2038430a(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_52cd3ccf2038430a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_52cd3ccf2038430a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_52CD3CCF2038430A,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_52cd3ccf2038430a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_52cd3ccf2038430a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_52cd3ccf2038430a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_52cd3ccf2038430a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_52cd3ccf2038430a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_52cd3ccf2038430a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_52cd3ccf2038430a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_52cd3ccf2038430a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_52cd3ccf2038430a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_52cd3ccf2038430a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_52cd3ccf2038430a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_52cd3ccf2038430a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_52cd3ccf2038430a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_52cd3ccf2038430a)]
    fn reference_52cd3ccf2038430a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_52cd3ccf2038430a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_856c9296325aa919(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_856C9296325AA919,
        GROUP_NAME,
        "count_rust_i_0_9a_f_856c9296325aa919"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_856c9296325aa919)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_856c9296325aa919)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_856c9296325aa919)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_856c9296325aa919)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_856c9296325aa919)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_856c9296325aa919)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_856c9296325aa919)]
    #[bench::zero_run(args = (7usize), setup = setup_native_856c9296325aa919)]
    #[bench::space_run(args = (8usize), setup = setup_native_856c9296325aa919)]
    #[bench::newline_run(args = (9usize), setup = setup_native_856c9296325aa919)]
    #[bench::alternating(args = (10usize), setup = setup_native_856c9296325aa919)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_856c9296325aa919)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_856c9296325aa919)]
    fn native_856c9296325aa919(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_856c9296325aa919"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_856c9296325aa919(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_856C9296325AA919,
        GROUP_NAME,
        "count_rust_i_0_9a_f_856c9296325aa919"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_856c9296325aa919)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_856c9296325aa919)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_856c9296325aa919)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_856c9296325aa919)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_856c9296325aa919)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_856c9296325aa919)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_856c9296325aa919)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_856c9296325aa919)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_856c9296325aa919)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_856c9296325aa919)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_856c9296325aa919)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_856c9296325aa919)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_856c9296325aa919)]
    fn reference_856c9296325aa919(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_856c9296325aa919"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4d0555d1daa1b6e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4D0555D1DAA1B6E1,
        GROUP_NAME,
        "count_rust_0_9_a_za_4d0555d1daa1b6e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4d0555d1daa1b6e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4d0555d1daa1b6e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4d0555d1daa1b6e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4d0555d1daa1b6e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4d0555d1daa1b6e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4d0555d1daa1b6e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4d0555d1daa1b6e1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4d0555d1daa1b6e1)]
    #[bench::space_run(args = (8usize), setup = setup_native_4d0555d1daa1b6e1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4d0555d1daa1b6e1)]
    #[bench::alternating(args = (10usize), setup = setup_native_4d0555d1daa1b6e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4d0555d1daa1b6e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4d0555d1daa1b6e1)]
    fn native_4d0555d1daa1b6e1(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4d0555d1daa1b6e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4d0555d1daa1b6e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4D0555D1DAA1B6E1,
        GROUP_NAME,
        "count_rust_0_9_a_za_4d0555d1daa1b6e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4d0555d1daa1b6e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4d0555d1daa1b6e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4d0555d1daa1b6e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4d0555d1daa1b6e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4d0555d1daa1b6e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4d0555d1daa1b6e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4d0555d1daa1b6e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4d0555d1daa1b6e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4d0555d1daa1b6e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4d0555d1daa1b6e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4d0555d1daa1b6e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4d0555d1daa1b6e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4d0555d1daa1b6e1)]
    fn reference_4d0555d1daa1b6e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4d0555d1daa1b6e1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_55dd726034e74921(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_55DD726034E74921,
        GROUP_NAME,
        "count_rust_0_9_0_6_55dd726034e74921"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_55dd726034e74921)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_55dd726034e74921)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_55dd726034e74921)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_55dd726034e74921)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_55dd726034e74921)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_55dd726034e74921)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_55dd726034e74921)]
    #[bench::zero_run(args = (7usize), setup = setup_native_55dd726034e74921)]
    #[bench::space_run(args = (8usize), setup = setup_native_55dd726034e74921)]
    #[bench::newline_run(args = (9usize), setup = setup_native_55dd726034e74921)]
    #[bench::alternating(args = (10usize), setup = setup_native_55dd726034e74921)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_55dd726034e74921)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_55dd726034e74921)]
    fn native_55dd726034e74921(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_55dd726034e74921"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_55dd726034e74921(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_55DD726034E74921,
        GROUP_NAME,
        "count_rust_0_9_0_6_55dd726034e74921"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_55dd726034e74921)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_55dd726034e74921)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_55dd726034e74921)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_55dd726034e74921)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_55dd726034e74921)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_55dd726034e74921)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_55dd726034e74921)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_55dd726034e74921)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_55dd726034e74921)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_55dd726034e74921)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_55dd726034e74921)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_55dd726034e74921)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_55dd726034e74921)]
    fn reference_55dd726034e74921(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_55dd726034e74921"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aa05c75727ea07a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_AA05C75727EA07A1, GROUP_NAME, "count_rust_pp_aa05c75727ea07a1")]
    #[bench::empty(args = (0usize), setup = setup_native_aa05c75727ea07a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aa05c75727ea07a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aa05c75727ea07a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aa05c75727ea07a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aa05c75727ea07a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aa05c75727ea07a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aa05c75727ea07a1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aa05c75727ea07a1)]
    #[bench::space_run(args = (8usize), setup = setup_native_aa05c75727ea07a1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aa05c75727ea07a1)]
    #[bench::alternating(args = (10usize), setup = setup_native_aa05c75727ea07a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aa05c75727ea07a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aa05c75727ea07a1)]
    fn native_aa05c75727ea07a1(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aa05c75727ea07a1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aa05c75727ea07a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AA05C75727EA07A1,
        GROUP_NAME,
        "count_rust_pp_aa05c75727ea07a1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aa05c75727ea07a1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aa05c75727ea07a1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aa05c75727ea07a1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aa05c75727ea07a1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aa05c75727ea07a1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aa05c75727ea07a1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aa05c75727ea07a1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aa05c75727ea07a1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aa05c75727ea07a1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aa05c75727ea07a1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aa05c75727ea07a1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aa05c75727ea07a1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aa05c75727ea07a1)]
    fn reference_aa05c75727ea07a1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aa05c75727ea07a1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1ae2677aea5ee83c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_1AE2677AEA5EE83C, GROUP_NAME, "count_rust_0_9_1ae2677aea5ee83c")]
    #[bench::empty(args = (0usize), setup = setup_native_1ae2677aea5ee83c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1ae2677aea5ee83c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1ae2677aea5ee83c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1ae2677aea5ee83c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1ae2677aea5ee83c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1ae2677aea5ee83c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1ae2677aea5ee83c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1ae2677aea5ee83c)]
    #[bench::space_run(args = (8usize), setup = setup_native_1ae2677aea5ee83c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1ae2677aea5ee83c)]
    #[bench::alternating(args = (10usize), setup = setup_native_1ae2677aea5ee83c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1ae2677aea5ee83c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1ae2677aea5ee83c)]
    fn native_1ae2677aea5ee83c(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1ae2677aea5ee83c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1ae2677aea5ee83c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1AE2677AEA5EE83C,
        GROUP_NAME,
        "count_rust_0_9_1ae2677aea5ee83c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1ae2677aea5ee83c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1ae2677aea5ee83c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1ae2677aea5ee83c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1ae2677aea5ee83c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1ae2677aea5ee83c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1ae2677aea5ee83c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1ae2677aea5ee83c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1ae2677aea5ee83c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1ae2677aea5ee83c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1ae2677aea5ee83c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1ae2677aea5ee83c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1ae2677aea5ee83c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1ae2677aea5ee83c)]
    fn reference_1ae2677aea5ee83c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1ae2677aea5ee83c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_014bff5112698030(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_014BFF5112698030,
        GROUP_NAME,
        "count_rust_meta_datanode_stat_0_014bff5112698030"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_014bff5112698030)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_014bff5112698030)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_014bff5112698030)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_014bff5112698030)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_014bff5112698030)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_014bff5112698030)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_014bff5112698030)]
    #[bench::zero_run(args = (7usize), setup = setup_native_014bff5112698030)]
    #[bench::space_run(args = (8usize), setup = setup_native_014bff5112698030)]
    #[bench::newline_run(args = (9usize), setup = setup_native_014bff5112698030)]
    #[bench::alternating(args = (10usize), setup = setup_native_014bff5112698030)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_014bff5112698030)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_014bff5112698030)]
    fn native_014bff5112698030(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_014bff5112698030"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_014bff5112698030(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_014BFF5112698030,
        GROUP_NAME,
        "count_rust_meta_datanode_stat_0_014bff5112698030"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_014bff5112698030)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_014bff5112698030)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_014bff5112698030)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_014bff5112698030)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_014bff5112698030)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_014bff5112698030)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_014bff5112698030)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_014bff5112698030)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_014bff5112698030)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_014bff5112698030)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_014bff5112698030)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_014bff5112698030)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_014bff5112698030)]
    fn reference_014bff5112698030(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_014bff5112698030"
        );
        std::hint::black_box(result)
    }
    fn setup_native_09d2ae21fa31270c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_09D2AE21FA31270C,
        GROUP_NAME,
        "count_rust_meta_datanode_lease_0_09d2ae21fa31270c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_09d2ae21fa31270c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_09d2ae21fa31270c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_09d2ae21fa31270c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_09d2ae21fa31270c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_09d2ae21fa31270c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_09d2ae21fa31270c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_09d2ae21fa31270c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_09d2ae21fa31270c)]
    #[bench::space_run(args = (8usize), setup = setup_native_09d2ae21fa31270c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_09d2ae21fa31270c)]
    #[bench::alternating(args = (10usize), setup = setup_native_09d2ae21fa31270c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_09d2ae21fa31270c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_09d2ae21fa31270c)]
    fn native_09d2ae21fa31270c(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_09d2ae21fa31270c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09d2ae21fa31270c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09D2AE21FA31270C,
        GROUP_NAME,
        "count_rust_meta_datanode_lease_0_09d2ae21fa31270c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09d2ae21fa31270c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09d2ae21fa31270c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09d2ae21fa31270c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09d2ae21fa31270c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09d2ae21fa31270c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09d2ae21fa31270c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09d2ae21fa31270c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09d2ae21fa31270c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09d2ae21fa31270c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09d2ae21fa31270c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09d2ae21fa31270c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09d2ae21fa31270c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09d2ae21fa31270c)]
    fn reference_09d2ae21fa31270c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09d2ae21fa31270c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9394212b23dfdd64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9394212B23DFDD64,
        GROUP_NAME,
        "count_rust_meta_inactive_region_0_9394212b23dfdd64"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9394212b23dfdd64)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9394212b23dfdd64)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9394212b23dfdd64)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9394212b23dfdd64)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9394212b23dfdd64)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9394212b23dfdd64)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9394212b23dfdd64)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9394212b23dfdd64)]
    #[bench::space_run(args = (8usize), setup = setup_native_9394212b23dfdd64)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9394212b23dfdd64)]
    #[bench::alternating(args = (10usize), setup = setup_native_9394212b23dfdd64)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9394212b23dfdd64)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9394212b23dfdd64)]
    fn native_9394212b23dfdd64(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9394212b23dfdd64"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9394212b23dfdd64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9394212B23DFDD64,
        GROUP_NAME,
        "count_rust_meta_inactive_region_0_9394212b23dfdd64"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9394212b23dfdd64)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9394212b23dfdd64)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9394212b23dfdd64)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9394212b23dfdd64)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9394212b23dfdd64)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9394212b23dfdd64)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9394212b23dfdd64)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9394212b23dfdd64)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9394212b23dfdd64)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9394212b23dfdd64)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9394212b23dfdd64)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9394212b23dfdd64)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9394212b23dfdd64)]
    fn reference_9394212b23dfdd64(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9394212b23dfdd64"
        );
        std::hint::black_box(result)
    }
    fn setup_native_28cf2e3160c36aaf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_28CF2E3160C36AAF,
        GROUP_NAME,
        "count_rust_mail_imap_a_z0_28cf2e3160c36aaf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_28cf2e3160c36aaf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_28cf2e3160c36aaf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_28cf2e3160c36aaf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_28cf2e3160c36aaf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_28cf2e3160c36aaf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_28cf2e3160c36aaf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_28cf2e3160c36aaf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_28cf2e3160c36aaf)]
    #[bench::space_run(args = (8usize), setup = setup_native_28cf2e3160c36aaf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_28cf2e3160c36aaf)]
    #[bench::alternating(args = (10usize), setup = setup_native_28cf2e3160c36aaf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_28cf2e3160c36aaf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_28cf2e3160c36aaf)]
    fn native_28cf2e3160c36aaf(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_28cf2e3160c36aaf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_28cf2e3160c36aaf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_28CF2E3160C36AAF,
        GROUP_NAME,
        "count_rust_mail_imap_a_z0_28cf2e3160c36aaf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_28cf2e3160c36aaf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_28cf2e3160c36aaf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_28cf2e3160c36aaf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_28cf2e3160c36aaf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_28cf2e3160c36aaf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_28cf2e3160c36aaf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_28cf2e3160c36aaf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_28cf2e3160c36aaf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_28cf2e3160c36aaf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_28cf2e3160c36aaf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_28cf2e3160c36aaf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_28cf2e3160c36aaf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_28cf2e3160c36aaf)]
    fn reference_28cf2e3160c36aaf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_28cf2e3160c36aaf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_41a0c8f6ae7df0d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_41A0C8F6AE7DF0D9,
        GROUP_NAME,
        "count_rust_mail_graph_a_z0_41a0c8f6ae7df0d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_41a0c8f6ae7df0d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_41a0c8f6ae7df0d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_41a0c8f6ae7df0d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_41a0c8f6ae7df0d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_41a0c8f6ae7df0d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_41a0c8f6ae7df0d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_41a0c8f6ae7df0d9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_41a0c8f6ae7df0d9)]
    #[bench::space_run(args = (8usize), setup = setup_native_41a0c8f6ae7df0d9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_41a0c8f6ae7df0d9)]
    #[bench::alternating(args = (10usize), setup = setup_native_41a0c8f6ae7df0d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_41a0c8f6ae7df0d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_41a0c8f6ae7df0d9)]
    fn native_41a0c8f6ae7df0d9(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_41a0c8f6ae7df0d9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_41a0c8f6ae7df0d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_41A0C8F6AE7DF0D9,
        GROUP_NAME,
        "count_rust_mail_graph_a_z0_41a0c8f6ae7df0d9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_41a0c8f6ae7df0d9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_41a0c8f6ae7df0d9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_41a0c8f6ae7df0d9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_41a0c8f6ae7df0d9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_41a0c8f6ae7df0d9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_41a0c8f6ae7df0d9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_41a0c8f6ae7df0d9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_41a0c8f6ae7df0d9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_41a0c8f6ae7df0d9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_41a0c8f6ae7df0d9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_41a0c8f6ae7df0d9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_41a0c8f6ae7df0d9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_41a0c8f6ae7df0d9)]
    fn reference_41a0c8f6ae7df0d9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_41a0c8f6ae7df0d9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_78532af4629569be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_78532AF4629569BE,
        GROUP_NAME,
        "count_rust_mail_smtp_a_z0_78532af4629569be"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_78532af4629569be)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_78532af4629569be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_78532af4629569be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_78532af4629569be)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_78532af4629569be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_78532af4629569be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_78532af4629569be)]
    #[bench::zero_run(args = (7usize), setup = setup_native_78532af4629569be)]
    #[bench::space_run(args = (8usize), setup = setup_native_78532af4629569be)]
    #[bench::newline_run(args = (9usize), setup = setup_native_78532af4629569be)]
    #[bench::alternating(args = (10usize), setup = setup_native_78532af4629569be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_78532af4629569be)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_78532af4629569be)]
    fn native_78532af4629569be(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_78532af4629569be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_78532af4629569be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_78532AF4629569BE,
        GROUP_NAME,
        "count_rust_mail_smtp_a_z0_78532af4629569be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_78532af4629569be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_78532af4629569be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_78532af4629569be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_78532af4629569be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_78532af4629569be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_78532af4629569be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_78532af4629569be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_78532af4629569be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_78532af4629569be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_78532af4629569be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_78532af4629569be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_78532af4629569be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_78532af4629569be)]
    fn reference_78532af4629569be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_78532af4629569be"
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
                criterion::BenchmarkId::new(NATIVE_A7FBC775BC23B750.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a7fbc775bc23b750(regime);
                    bencher.iter(|| native_a7fbc775bc23b750(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A7FBC775BC23B750.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a7fbc775bc23b750(regime);
                    bencher.iter(|| reference_a7fbc775bc23b750(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_18C2C8FA4C7A2EB3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_18c2c8fa4c7a2eb3(regime);
                    bencher.iter(|| native_18c2c8fa4c7a2eb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_18C2C8FA4C7A2EB3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_18c2c8fa4c7a2eb3(regime);
                    bencher.iter(|| reference_18c2c8fa4c7a2eb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4468319CF9DC9E49.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4468319cf9dc9e49(regime);
                    bencher.iter(|| native_4468319cf9dc9e49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4468319CF9DC9E49.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4468319cf9dc9e49(regime);
                    bencher.iter(|| reference_4468319cf9dc9e49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4C5DDE7792CD4FE5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4c5dde7792cd4fe5(regime);
                    bencher.iter(|| native_4c5dde7792cd4fe5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4C5DDE7792CD4FE5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4c5dde7792cd4fe5(regime);
                    bencher.iter(|| reference_4c5dde7792cd4fe5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4CB07B18A7356AC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4cb07b18a7356ac5(regime);
                    bencher.iter(|| native_4cb07b18a7356ac5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4CB07B18A7356AC5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4cb07b18a7356ac5(regime);
                    bencher.iter(|| reference_4cb07b18a7356ac5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5A5FDFC5FD132285.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5a5fdfc5fd132285(regime);
                    bencher.iter(|| native_5a5fdfc5fd132285(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5A5FDFC5FD132285.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5a5fdfc5fd132285(regime);
                    bencher.iter(|| reference_5a5fdfc5fd132285(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C8891CD03482BE52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c8891cd03482be52(regime);
                    bencher.iter(|| native_c8891cd03482be52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C8891CD03482BE52.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c8891cd03482be52(regime);
                    bencher.iter(|| reference_c8891cd03482be52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_89EC08E28E6357F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_89ec08e28e6357f8(regime);
                    bencher.iter(|| native_89ec08e28e6357f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_89EC08E28E6357F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_89ec08e28e6357f8(regime);
                    bencher.iter(|| reference_89ec08e28e6357f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_142C47708135BEA2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_142c47708135bea2(regime);
                    bencher.iter(|| native_142c47708135bea2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_142C47708135BEA2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_142c47708135bea2(regime);
                    bencher.iter(|| reference_142c47708135bea2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A5A526DE769DAE80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a5a526de769dae80(regime);
                    bencher.iter(|| native_a5a526de769dae80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A5A526DE769DAE80.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a5a526de769dae80(regime);
                    bencher.iter(|| reference_a5a526de769dae80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D1B6F8286CA1E24B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d1b6f8286ca1e24b(regime);
                    bencher.iter(|| native_d1b6f8286ca1e24b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D1B6F8286CA1E24B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d1b6f8286ca1e24b(regime);
                    bencher.iter(|| reference_d1b6f8286ca1e24b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3AA24BD72A419A96.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3aa24bd72a419a96(regime);
                    bencher.iter(|| native_3aa24bd72a419a96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3AA24BD72A419A96.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3aa24bd72a419a96(regime);
                    bencher.iter(|| reference_3aa24bd72a419a96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3C07357DAEE870BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3c07357daee870bd(regime);
                    bencher.iter(|| native_3c07357daee870bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3C07357DAEE870BD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3c07357daee870bd(regime);
                    bencher.iter(|| reference_3c07357daee870bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AFE2D07E4444A893.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_afe2d07e4444a893(regime);
                    bencher.iter(|| native_afe2d07e4444a893(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AFE2D07E4444A893.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_afe2d07e4444a893(regime);
                    bencher.iter(|| reference_afe2d07e4444a893(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BB45FDEF5025001E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bb45fdef5025001e(regime);
                    bencher.iter(|| native_bb45fdef5025001e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BB45FDEF5025001E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bb45fdef5025001e(regime);
                    bencher.iter(|| reference_bb45fdef5025001e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EFB4DA3AC3892077.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_efb4da3ac3892077(regime);
                    bencher.iter(|| native_efb4da3ac3892077(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EFB4DA3AC3892077.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_efb4da3ac3892077(regime);
                    bencher.iter(|| reference_efb4da3ac3892077(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7FFAF32904521152.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7ffaf32904521152(regime);
                    bencher.iter(|| native_7ffaf32904521152(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7FFAF32904521152.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7ffaf32904521152(regime);
                    bencher.iter(|| reference_7ffaf32904521152(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_580D5BD50B0D78C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_580d5bd50b0d78c6(regime);
                    bencher.iter(|| native_580d5bd50b0d78c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_580D5BD50B0D78C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_580d5bd50b0d78c6(regime);
                    bencher.iter(|| reference_580d5bd50b0d78c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_16A5C26E134B7557.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_16a5c26e134b7557(regime);
                    bencher.iter(|| native_16a5c26e134b7557(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_16A5C26E134B7557.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_16a5c26e134b7557(regime);
                    bencher.iter(|| reference_16a5c26e134b7557(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EA43EAF1E5A5E81A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ea43eaf1e5a5e81a(regime);
                    bencher.iter(|| native_ea43eaf1e5a5e81a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EA43EAF1E5A5E81A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ea43eaf1e5a5e81a(regime);
                    bencher.iter(|| reference_ea43eaf1e5a5e81a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_52CD3CCF2038430A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_52cd3ccf2038430a(regime);
                    bencher.iter(|| native_52cd3ccf2038430a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_52CD3CCF2038430A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_52cd3ccf2038430a(regime);
                    bencher.iter(|| reference_52cd3ccf2038430a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_856C9296325AA919.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_856c9296325aa919(regime);
                    bencher.iter(|| native_856c9296325aa919(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_856C9296325AA919.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_856c9296325aa919(regime);
                    bencher.iter(|| reference_856c9296325aa919(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4D0555D1DAA1B6E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4d0555d1daa1b6e1(regime);
                    bencher.iter(|| native_4d0555d1daa1b6e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4D0555D1DAA1B6E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4d0555d1daa1b6e1(regime);
                    bencher.iter(|| reference_4d0555d1daa1b6e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_55DD726034E74921.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_55dd726034e74921(regime);
                    bencher.iter(|| native_55dd726034e74921(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_55DD726034E74921.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_55dd726034e74921(regime);
                    bencher.iter(|| reference_55dd726034e74921(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AA05C75727EA07A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aa05c75727ea07a1(regime);
                    bencher.iter(|| native_aa05c75727ea07a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AA05C75727EA07A1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aa05c75727ea07a1(regime);
                    bencher.iter(|| reference_aa05c75727ea07a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1AE2677AEA5EE83C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1ae2677aea5ee83c(regime);
                    bencher.iter(|| native_1ae2677aea5ee83c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1AE2677AEA5EE83C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1ae2677aea5ee83c(regime);
                    bencher.iter(|| reference_1ae2677aea5ee83c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_014BFF5112698030.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_014bff5112698030(regime);
                    bencher.iter(|| native_014bff5112698030(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_014BFF5112698030.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_014bff5112698030(regime);
                    bencher.iter(|| reference_014bff5112698030(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_09D2AE21FA31270C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_09d2ae21fa31270c(regime);
                    bencher.iter(|| native_09d2ae21fa31270c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09D2AE21FA31270C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09d2ae21fa31270c(regime);
                    bencher.iter(|| reference_09d2ae21fa31270c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9394212B23DFDD64.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9394212b23dfdd64(regime);
                    bencher.iter(|| native_9394212b23dfdd64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9394212B23DFDD64.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9394212b23dfdd64(regime);
                    bencher.iter(|| reference_9394212b23dfdd64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_28CF2E3160C36AAF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_28cf2e3160c36aaf(regime);
                    bencher.iter(|| native_28cf2e3160c36aaf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_28CF2E3160C36AAF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_28cf2e3160c36aaf(regime);
                    bencher.iter(|| reference_28cf2e3160c36aaf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_41A0C8F6AE7DF0D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_41a0c8f6ae7df0d9(regime);
                    bencher.iter(|| native_41a0c8f6ae7df0d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_41A0C8F6AE7DF0D9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_41a0c8f6ae7df0d9(regime);
                    bencher.iter(|| reference_41a0c8f6ae7df0d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_78532AF4629569BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_78532af4629569be(regime);
                    bencher.iter(|| native_78532af4629569be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_78532AF4629569BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_78532af4629569be(regime);
                    bencher.iter(|| reference_78532af4629569be(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_A7FBC775BC23B750 , REFERENCE_A7FBC775BC23B750 , NATIVE_18C2C8FA4C7A2EB3 , REFERENCE_18C2C8FA4C7A2EB3 , NATIVE_4468319CF9DC9E49 , REFERENCE_4468319CF9DC9E49 , NATIVE_4C5DDE7792CD4FE5 , REFERENCE_4C5DDE7792CD4FE5 , NATIVE_4CB07B18A7356AC5 , REFERENCE_4CB07B18A7356AC5 , NATIVE_5A5FDFC5FD132285 , REFERENCE_5A5FDFC5FD132285 , NATIVE_C8891CD03482BE52 , REFERENCE_C8891CD03482BE52 , NATIVE_89EC08E28E6357F8 , REFERENCE_89EC08E28E6357F8 , NATIVE_142C47708135BEA2 , REFERENCE_142C47708135BEA2 , NATIVE_A5A526DE769DAE80 , REFERENCE_A5A526DE769DAE80 , NATIVE_D1B6F8286CA1E24B , REFERENCE_D1B6F8286CA1E24B , NATIVE_3AA24BD72A419A96 , REFERENCE_3AA24BD72A419A96 , NATIVE_3C07357DAEE870BD , REFERENCE_3C07357DAEE870BD , NATIVE_AFE2D07E4444A893 , REFERENCE_AFE2D07E4444A893 , NATIVE_BB45FDEF5025001E , REFERENCE_BB45FDEF5025001E , NATIVE_EFB4DA3AC3892077 , REFERENCE_EFB4DA3AC3892077 , NATIVE_7FFAF32904521152 , REFERENCE_7FFAF32904521152 , NATIVE_580D5BD50B0D78C6 , REFERENCE_580D5BD50B0D78C6 , NATIVE_16A5C26E134B7557 , REFERENCE_16A5C26E134B7557 , NATIVE_EA43EAF1E5A5E81A , REFERENCE_EA43EAF1E5A5E81A , NATIVE_52CD3CCF2038430A , REFERENCE_52CD3CCF2038430A , NATIVE_856C9296325AA919 , REFERENCE_856C9296325AA919 , NATIVE_4D0555D1DAA1B6E1 , REFERENCE_4D0555D1DAA1B6E1 , NATIVE_55DD726034E74921 , REFERENCE_55DD726034E74921 , NATIVE_AA05C75727EA07A1 , REFERENCE_AA05C75727EA07A1 , NATIVE_1AE2677AEA5EE83C , REFERENCE_1AE2677AEA5EE83C , NATIVE_014BFF5112698030 , REFERENCE_014BFF5112698030 , NATIVE_09D2AE21FA31270C , REFERENCE_09D2AE21FA31270C , NATIVE_9394212B23DFDD64 , REFERENCE_9394212B23DFDD64 , NATIVE_28CF2E3160C36AAF , REFERENCE_28CF2E3160C36AAF , NATIVE_41A0C8F6AE7DF0D9 , REFERENCE_41A0C8F6AE7DF0D9 , NATIVE_78532AF4629569BE , REFERENCE_78532AF4629569BE] , } , } ,);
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
