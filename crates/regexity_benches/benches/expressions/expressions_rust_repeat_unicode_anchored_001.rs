//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_repeat_unicode_anchored_001";
regexity::regex!(
    Native0,
    "(?i)^(/\\* ApplicationName=(.*)SHOW ENGINES)",
    dialect = Rust
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "(?i)^(/\\* ApplicationName=(.*)SET net_write_timeout(.*))",
    dialect = Rust
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "(?i)^(/\\* ApplicationName=(.*)SET SQL_SELECT_LIMIT(.*))",
    dialect = Rust
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "(?i)^(/\\* mysql-connector-j(.*))", dialect = Rust);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "(?i)^(/\\*!40000 SET(.*) \\*/)$", dialect = Rust);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "(?i)^(/\\*!40100 SET(.*) \\*/)$", dialect = Rust);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "(?i)^(/\\*!80003 SET(.*) \\*/)$", dialect = Rust);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native7, "(?i)^(/\\*!40111 SET(.*) \\*/)$", dialect = Rust);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, "(?i)^(/\\*!40101 SET(.*) \\*/)$", dialect = Rust);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "(?i)^(/\\*!40103 SET(.*) \\*/)$", dialect = Rust);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Native10, "(?i)^(/\\*!40014 SET(.*) \\*/)$", dialect = Rust);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Native11, "^(.+?)\\s*<([^>]+)>$", dialect = Rust);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "^([a-zA-Z\\-]+)\\d+.*", dialect = Rust);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "^(\\S+)\\s", dialect = Rust);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Native14, "^(\\w+)\\.(\\w+)$", dialect = Rust);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "^(?<block>\\d+)_(?<sequence>\\d+)_(?<circuit>\\d+)_BasicCircuits_(?<depth>\\d+)\\.",
    dialect = Rust
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, "^(\\S+)\\((\\d+),(\\d+)\\):", dialect = Rust);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Native17,
    "^(\\S+) on (.+) \\(([^,]+),.*\\)$",
    dialect = Rust
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Native18, "^([^:]+):", dialect = Rust);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Native19, "^([\\w -]+):\\s*$", dialect = Rust);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Native20,
    "^(#+)\\s+(.+?)\\s+([-#=]{4,})\\s*$",
    dialect = Rust
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Native21, "^(#{1,6})\\s+(.+?)\\s*$", dialect = Rust);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Native22, "^(#{1,6})\\s+(.+)$", dialect = Rust);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Native23, "^(#{1,6})\\s+.+?\\s*$", dialect = Rust);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Native24, "^(.*?):(.+)$", dialect = Rust);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Native25,
    "^(\\s*)([-*+])\\s+\\[([ xX])\\](\\s+)(.*)$",
    dialect = Rust
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Native26,
    "^(\\s*)([0-9]+)\\s+([0-9]+)\\s+([0-9]+)\\s*:\\s*(.+)\\s*$",
    dialect = Rust
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Native27, "^([^:]*):$", dialect = Rust);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Native28,
    "^(\\s*)dynamic\\s*=\\s*\\[(?P<items>[^\\]]*)\\]\\s*$",
    dialect = Rust
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Native29, "(?i)^([a-z]):/(.*)$", dialect = Rust);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Native30, "(?i)^checksums?\\.txt$", dialect = Rust);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Native31, "^[A-Za-z_]\\w*$", dialect = Rust);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 1510usize,
        id: "53dcf79f7ec6a63f",
        pattern: "(?i)^(/\\* ApplicationName=(.*)SHOW ENGINES)",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L92",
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
        index: 1508usize,
        id: "90258f18764d1b25",
        pattern: "(?i)^(/\\* ApplicationName=(.*)SET net_write_timeout(.*))",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L95",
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
        index: 1507usize,
        id: "f14503d0dd41df0b",
        pattern: "(?i)^(/\\* ApplicationName=(.*)SET SQL_SELECT_LIMIT(.*))",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L96",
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
        index: 1514usize,
        id: "ebfa8fcde0915e02",
        pattern: "(?i)^(/\\* mysql-connector-j(.*))",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L36",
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
        index: 1515usize,
        id: "04387ac3faf652ff",
        pattern: "(?i)^(/\\*!40000 SET(.*) \\*/)$",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L108",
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
        index: 1517usize,
        id: "25a981017ceb0ccc",
        pattern: "(?i)^(/\\*!40100 SET(.*) \\*/)$",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L103",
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
        index: 1521usize,
        id: "3d185ef6a46c47ee",
        pattern: "(?i)^(/\\*!80003 SET(.*) \\*/)$",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L82",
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
        index: 1520usize,
        id: "84901d5c25bbac92",
        pattern: "(?i)^(/\\*!40111 SET(.*) \\*/)$",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L105",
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
        index: 1518usize,
        id: "afd85a28ec7a0717",
        pattern: "(?i)^(/\\*!40101 SET(.*) \\*/)$",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L88",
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
        index: 1519usize,
        id: "b4a3b494d07df785",
        pattern: "(?i)^(/\\*!40103 SET(.*) \\*/)$",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L104",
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
        index: 1516usize,
        id: "bc2a9bb95109adba",
        pattern: "(?i)^(/\\*!40014 SET(.*) \\*/)$",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L107",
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
        index: 14360usize,
        id: "07765d8786774e93",
        pattern: "^(.+?)\\s*<([^>]+)>$",
        engine: "Rust regex",
        url: "https://github.com/VeraTools/Vera/blob/6caae4c1f01da99fe89619b119c6dbd4268f29b7/crates/vera-core/src/parsing/sphinx.rs#L91",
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
        index: 9849usize,
        id: "80f6f21a51c530bb",
        pattern: "^([a-zA-Z\\-]+)\\d+.*",
        engine: "Rust regex",
        url: "https://github.com/facebook/sapling/blob/ec5a6d75a0f6cccccdeeb78195281fcc4b532f93/eden/fs/cli_rs/edenfs-utils/src/hostname.rs#L40",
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
        index: 14754usize,
        id: "f571265ecfbc20f7",
        pattern: "^(\\S+)\\s",
        engine: "Rust regex",
        url: "https://github.com/jedarden/NEEDLE/blob/ca6e10969dac18e6d12625979508f112177c472f/src/bead_store/backend.rs#L197",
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
        index: 14352usize,
        id: "829648f36a0a7a2f",
        pattern: "^(\\w+)\\.(\\w+)$",
        engine: "Rust regex",
        url: "https://github.com/pinoox/neuromesh/blob/0748fe05c36ffcd75d1c1490f68ee815f5f6d915/crates/neuromesh-parser/src/vue.rs#L146",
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
        index: 14489usize,
        id: "b3f696c0e8c3fd27",
        pattern: "^(?<block>\\d+)_(?<sequence>\\d+)_(?<circuit>\\d+)_BasicCircuits_(?<depth>\\d+)\\.",
        engine: "Rust regex",
        url: "https://github.com/matter-labs/zksync-era/blob/ff5f519b11cff863edcfa0f75af10fea113806b0/prover/crates/bin/gpu_checker/src/main.rs#L150",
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
        index: 14375usize,
        id: "88d581e840591c21",
        pattern: "^(\\S+)\\((\\d+),(\\d+)\\):",
        engine: "Rust regex",
        url: "https://github.com/LHagfoss/rustcode/blob/adc236b05135e64a09d8c816b15b9792c65b8199/src/network/compiler.rs#L203",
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
        index: 9920usize,
        id: "df7f3583fdf1f1e8",
        pattern: "^(\\S+) on (.+) \\(([^,]+),.*\\)$",
        engine: "Rust regex",
        url: "https://github.com/facebook/sapling/blob/ec5a6d75a0f6cccccdeeb78195281fcc4b532f93/eden/fs/cli_rs/edenfs-client/src/mounttable.rs#L54",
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
        index: 9785usize,
        id: "d6ed455b3ac45627",
        pattern: "^([^:]+):",
        engine: "Rust regex",
        url: "https://github.com/PyO3/maturin/blob/479658ad9bce22c6e4955b2e47182111c166e37c/src/auditwheel/whichprovides.rs#L35",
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
        index: 9731usize,
        id: "58eb27e2c29dcfe2",
        pattern: "^([\\w -]+):\\s*$",
        engine: "Rust regex",
        url: "https://github.com/facebook/buck2/blob/6200659522f23add84a9cd842e6689ba7556caca/starlark-rust/starlark/src/docs/parse.rs#L264",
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
        index: 14504usize,
        id: "7b1641a0d52a092e",
        pattern: "^(#+)\\s+(.+?)\\s+([-#=]{4,})\\s*$",
        engine: "Rust regex",
        url: "https://github.com/facebook/pyrefly/blob/176b1fb95b0540f83560bb2a64392cdaabe79486/crates/pyrefly_python/src/comment_section.rs#L39",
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
        index: 14794usize,
        id: "1ed9d180f4dc6e52",
        pattern: "^(#{1,6})\\s+(.+?)\\s*$",
        engine: "Rust regex",
        url: "https://github.com/LucaNerlich/obsidian-daily-qs/blob/23932f6e0487fab372cb90022b12dbd5cc9033b5/src/todos.rs#L124",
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
        index: 14616usize,
        id: "fdce023c2433ce9c",
        pattern: "^(#{1,6})\\s+(.+)$",
        engine: "Rust regex",
        url: "https://github.com/byteowlz/ingestr/blob/a403bfe1b3b1fd5f408d6b21a22b4da38eb7c60a/ingestr-cli/src/main.rs#L1285",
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
        index: 14795usize,
        id: "cf8765f76aab9621",
        pattern: "^(#{1,6})\\s+.+?\\s*$",
        engine: "Rust regex",
        url: "https://github.com/LucaNerlich/obsidian-daily-qs/blob/23932f6e0487fab372cb90022b12dbd5cc9033b5/src/todos.rs#L713",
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
        index: 8886usize,
        id: "471900fbc903d76f",
        pattern: "^(.*?):(.+)$",
        engine: "Rust regex",
        url: "https://github.com/ducaale/xh/blob/3255393e10e5d2ed4c49eb036c0c7679d4653796/src/auth.rs#L51",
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
        index: 14792usize,
        id: "3a40cfdf8bdd53c5",
        pattern: "^(\\s*)([-*+])\\s+\\[([ xX])\\](\\s+)(.*)$",
        engine: "Rust regex",
        url: "https://github.com/LucaNerlich/obsidian-daily-qs/blob/23932f6e0487fab372cb90022b12dbd5cc9033b5/src/todos.rs#L15",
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
        index: 14604usize,
        id: "fd6351619fc0358e",
        pattern: "^(\\s*)([0-9]+)\\s+([0-9]+)\\s+([0-9]+)\\s*:\\s*(.+)\\s*$",
        engine: "Rust regex",
        url: "https://github.com/zsrv/zed-runescript/blob/5878154e45b6215df28eb4dc84b532fccc681927/server/src/maps/parser.rs#L131",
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
        index: 9782usize,
        id: "87f47b0d27d62e1c",
        pattern: "^([^:]*):$",
        engine: "Rust regex",
        url: "https://github.com/ducaale/xh/blob/3255393e10e5d2ed4c49eb036c0c7679d4653796/src/auth.rs#L49",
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
        index: 14411usize,
        id: "a46c237bb86f32a9",
        pattern: "^(\\s*)dynamic\\s*=\\s*\\[(?P<items>[^\\]]*)\\]\\s*$",
        engine: "Rust regex",
        url: "https://github.com/loopflowstudio/loopflow/blob/ee302c4fea7f3ad9b796c00fb148a5d31f3587c5/rust/loopflow/src/ops/release.rs#L3000",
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
        index: 14722usize,
        id: "7587d75f17f34827",
        pattern: "(?i)^([a-z]):/(.*)$",
        engine: "Rust regex",
        url: "https://github.com/0xSero/litter/blob/e5138f495f94a74d2897417404209fadd4213450/shared/rust-bridge/codex-mobile-client/src/parser.rs#L429",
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
        index: 1580usize,
        id: "25a7808fc8f93653",
        pattern: "(?i)^checksums?\\.txt$",
        engine: "Rust regex",
        url: "https://github.com/jdx/mise/blob/1b78447a2850cd245dcf1636ebd699fc09cdc989/src/backend/asset_matcher.rs#L888",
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
        index: 14695usize,
        id: "3d6735c1bc48cab1",
        pattern: "^[A-Za-z_]\\w*$",
        engine: "Rust regex",
        url: "https://github.com/colbymchenry/codegraph/blob/6a056ec5db35172f9dc348f87b54ea415aa5169e/codegraph-kernel/src/dart.rs#L74",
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
    fn setup_native_53dcf79f7ec6a63f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_53DCF79F7EC6A63F,
        GROUP_NAME,
        "count_rust_i_applicationname_show_engin_53dcf79f7ec6a63f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_53dcf79f7ec6a63f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_53dcf79f7ec6a63f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_53dcf79f7ec6a63f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_53dcf79f7ec6a63f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_53dcf79f7ec6a63f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_53dcf79f7ec6a63f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_53dcf79f7ec6a63f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_53dcf79f7ec6a63f)]
    #[bench::space_run(args = (8usize), setup = setup_native_53dcf79f7ec6a63f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_53dcf79f7ec6a63f)]
    #[bench::alternating(args = (10usize), setup = setup_native_53dcf79f7ec6a63f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_53dcf79f7ec6a63f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_53dcf79f7ec6a63f)]
    fn native_53dcf79f7ec6a63f(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_53dcf79f7ec6a63f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_53dcf79f7ec6a63f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_53DCF79F7EC6A63F,
        GROUP_NAME,
        "count_rust_i_applicationname_show_engin_53dcf79f7ec6a63f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_53dcf79f7ec6a63f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_53dcf79f7ec6a63f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_53dcf79f7ec6a63f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_53dcf79f7ec6a63f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_53dcf79f7ec6a63f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_53dcf79f7ec6a63f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_53dcf79f7ec6a63f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_53dcf79f7ec6a63f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_53dcf79f7ec6a63f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_53dcf79f7ec6a63f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_53dcf79f7ec6a63f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_53dcf79f7ec6a63f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_53dcf79f7ec6a63f)]
    fn reference_53dcf79f7ec6a63f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_53dcf79f7ec6a63f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_90258f18764d1b25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_90258F18764D1B25,
        GROUP_NAME,
        "count_rust_i_applicationname_set_net_90258f18764d1b25"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_90258f18764d1b25)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_90258f18764d1b25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_90258f18764d1b25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_90258f18764d1b25)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_90258f18764d1b25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_90258f18764d1b25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_90258f18764d1b25)]
    #[bench::zero_run(args = (7usize), setup = setup_native_90258f18764d1b25)]
    #[bench::space_run(args = (8usize), setup = setup_native_90258f18764d1b25)]
    #[bench::newline_run(args = (9usize), setup = setup_native_90258f18764d1b25)]
    #[bench::alternating(args = (10usize), setup = setup_native_90258f18764d1b25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_90258f18764d1b25)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_90258f18764d1b25)]
    fn native_90258f18764d1b25(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_90258f18764d1b25"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_90258f18764d1b25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_90258F18764D1B25,
        GROUP_NAME,
        "count_rust_i_applicationname_set_net_90258f18764d1b25"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_90258f18764d1b25)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_90258f18764d1b25)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_90258f18764d1b25)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_90258f18764d1b25)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_90258f18764d1b25)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_90258f18764d1b25)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_90258f18764d1b25)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_90258f18764d1b25)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_90258f18764d1b25)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_90258f18764d1b25)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_90258f18764d1b25)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_90258f18764d1b25)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_90258f18764d1b25)]
    fn reference_90258f18764d1b25(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_90258f18764d1b25"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f14503d0dd41df0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F14503D0DD41DF0B,
        GROUP_NAME,
        "count_rust_i_applicationname_set_sql_f14503d0dd41df0b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f14503d0dd41df0b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f14503d0dd41df0b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f14503d0dd41df0b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f14503d0dd41df0b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f14503d0dd41df0b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f14503d0dd41df0b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f14503d0dd41df0b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f14503d0dd41df0b)]
    #[bench::space_run(args = (8usize), setup = setup_native_f14503d0dd41df0b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f14503d0dd41df0b)]
    #[bench::alternating(args = (10usize), setup = setup_native_f14503d0dd41df0b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f14503d0dd41df0b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f14503d0dd41df0b)]
    fn native_f14503d0dd41df0b(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f14503d0dd41df0b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f14503d0dd41df0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F14503D0DD41DF0B,
        GROUP_NAME,
        "count_rust_i_applicationname_set_sql_f14503d0dd41df0b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f14503d0dd41df0b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f14503d0dd41df0b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f14503d0dd41df0b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f14503d0dd41df0b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f14503d0dd41df0b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f14503d0dd41df0b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f14503d0dd41df0b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f14503d0dd41df0b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f14503d0dd41df0b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f14503d0dd41df0b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f14503d0dd41df0b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f14503d0dd41df0b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f14503d0dd41df0b)]
    fn reference_f14503d0dd41df0b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f14503d0dd41df0b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ebfa8fcde0915e02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EBFA8FCDE0915E02,
        GROUP_NAME,
        "count_rust_i_mysql_connector_j_ebfa8fcde0915e02"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ebfa8fcde0915e02)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ebfa8fcde0915e02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ebfa8fcde0915e02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ebfa8fcde0915e02)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ebfa8fcde0915e02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ebfa8fcde0915e02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ebfa8fcde0915e02)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ebfa8fcde0915e02)]
    #[bench::space_run(args = (8usize), setup = setup_native_ebfa8fcde0915e02)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ebfa8fcde0915e02)]
    #[bench::alternating(args = (10usize), setup = setup_native_ebfa8fcde0915e02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ebfa8fcde0915e02)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ebfa8fcde0915e02)]
    fn native_ebfa8fcde0915e02(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ebfa8fcde0915e02"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ebfa8fcde0915e02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EBFA8FCDE0915E02,
        GROUP_NAME,
        "count_rust_i_mysql_connector_j_ebfa8fcde0915e02"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ebfa8fcde0915e02)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ebfa8fcde0915e02)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ebfa8fcde0915e02)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ebfa8fcde0915e02)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ebfa8fcde0915e02)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ebfa8fcde0915e02)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ebfa8fcde0915e02)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ebfa8fcde0915e02)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ebfa8fcde0915e02)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ebfa8fcde0915e02)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ebfa8fcde0915e02)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ebfa8fcde0915e02)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ebfa8fcde0915e02)]
    fn reference_ebfa8fcde0915e02(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ebfa8fcde0915e02"
        );
        std::hint::black_box(result)
    }
    fn setup_native_04387ac3faf652ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_04387AC3FAF652FF,
        GROUP_NAME,
        "count_rust_i_40000_set_04387ac3faf652ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_04387ac3faf652ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_04387ac3faf652ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_04387ac3faf652ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_04387ac3faf652ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_04387ac3faf652ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_04387ac3faf652ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_04387ac3faf652ff)]
    #[bench::zero_run(args = (7usize), setup = setup_native_04387ac3faf652ff)]
    #[bench::space_run(args = (8usize), setup = setup_native_04387ac3faf652ff)]
    #[bench::newline_run(args = (9usize), setup = setup_native_04387ac3faf652ff)]
    #[bench::alternating(args = (10usize), setup = setup_native_04387ac3faf652ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_04387ac3faf652ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_04387ac3faf652ff)]
    fn native_04387ac3faf652ff(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_04387ac3faf652ff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_04387ac3faf652ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_04387AC3FAF652FF,
        GROUP_NAME,
        "count_rust_i_40000_set_04387ac3faf652ff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_04387ac3faf652ff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_04387ac3faf652ff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_04387ac3faf652ff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_04387ac3faf652ff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_04387ac3faf652ff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_04387ac3faf652ff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_04387ac3faf652ff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_04387ac3faf652ff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_04387ac3faf652ff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_04387ac3faf652ff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_04387ac3faf652ff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_04387ac3faf652ff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_04387ac3faf652ff)]
    fn reference_04387ac3faf652ff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_04387ac3faf652ff"
        );
        std::hint::black_box(result)
    }
    fn setup_native_25a981017ceb0ccc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_25A981017CEB0CCC,
        GROUP_NAME,
        "count_rust_i_40100_set_25a981017ceb0ccc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_25a981017ceb0ccc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_25a981017ceb0ccc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_25a981017ceb0ccc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_25a981017ceb0ccc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_25a981017ceb0ccc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_25a981017ceb0ccc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_25a981017ceb0ccc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_25a981017ceb0ccc)]
    #[bench::space_run(args = (8usize), setup = setup_native_25a981017ceb0ccc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_25a981017ceb0ccc)]
    #[bench::alternating(args = (10usize), setup = setup_native_25a981017ceb0ccc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_25a981017ceb0ccc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_25a981017ceb0ccc)]
    fn native_25a981017ceb0ccc(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_25a981017ceb0ccc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_25a981017ceb0ccc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_25A981017CEB0CCC,
        GROUP_NAME,
        "count_rust_i_40100_set_25a981017ceb0ccc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_25a981017ceb0ccc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_25a981017ceb0ccc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_25a981017ceb0ccc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_25a981017ceb0ccc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_25a981017ceb0ccc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_25a981017ceb0ccc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_25a981017ceb0ccc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_25a981017ceb0ccc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_25a981017ceb0ccc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_25a981017ceb0ccc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_25a981017ceb0ccc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_25a981017ceb0ccc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_25a981017ceb0ccc)]
    fn reference_25a981017ceb0ccc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_25a981017ceb0ccc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3d185ef6a46c47ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3D185EF6A46C47EE,
        GROUP_NAME,
        "count_rust_i_80003_set_3d185ef6a46c47ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3d185ef6a46c47ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3d185ef6a46c47ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3d185ef6a46c47ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3d185ef6a46c47ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3d185ef6a46c47ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3d185ef6a46c47ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3d185ef6a46c47ee)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3d185ef6a46c47ee)]
    #[bench::space_run(args = (8usize), setup = setup_native_3d185ef6a46c47ee)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3d185ef6a46c47ee)]
    #[bench::alternating(args = (10usize), setup = setup_native_3d185ef6a46c47ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3d185ef6a46c47ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3d185ef6a46c47ee)]
    fn native_3d185ef6a46c47ee(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3d185ef6a46c47ee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3d185ef6a46c47ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3D185EF6A46C47EE,
        GROUP_NAME,
        "count_rust_i_80003_set_3d185ef6a46c47ee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3d185ef6a46c47ee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3d185ef6a46c47ee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3d185ef6a46c47ee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3d185ef6a46c47ee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3d185ef6a46c47ee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3d185ef6a46c47ee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3d185ef6a46c47ee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3d185ef6a46c47ee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3d185ef6a46c47ee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3d185ef6a46c47ee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3d185ef6a46c47ee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3d185ef6a46c47ee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3d185ef6a46c47ee)]
    fn reference_3d185ef6a46c47ee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3d185ef6a46c47ee"
        );
        std::hint::black_box(result)
    }
    fn setup_native_84901d5c25bbac92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_84901D5C25BBAC92,
        GROUP_NAME,
        "count_rust_i_40111_set_84901d5c25bbac92"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_84901d5c25bbac92)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_84901d5c25bbac92)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_84901d5c25bbac92)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_84901d5c25bbac92)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_84901d5c25bbac92)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_84901d5c25bbac92)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_84901d5c25bbac92)]
    #[bench::zero_run(args = (7usize), setup = setup_native_84901d5c25bbac92)]
    #[bench::space_run(args = (8usize), setup = setup_native_84901d5c25bbac92)]
    #[bench::newline_run(args = (9usize), setup = setup_native_84901d5c25bbac92)]
    #[bench::alternating(args = (10usize), setup = setup_native_84901d5c25bbac92)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_84901d5c25bbac92)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_84901d5c25bbac92)]
    fn native_84901d5c25bbac92(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_84901d5c25bbac92"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_84901d5c25bbac92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_84901D5C25BBAC92,
        GROUP_NAME,
        "count_rust_i_40111_set_84901d5c25bbac92"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_84901d5c25bbac92)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_84901d5c25bbac92)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_84901d5c25bbac92)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_84901d5c25bbac92)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_84901d5c25bbac92)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_84901d5c25bbac92)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_84901d5c25bbac92)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_84901d5c25bbac92)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_84901d5c25bbac92)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_84901d5c25bbac92)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_84901d5c25bbac92)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_84901d5c25bbac92)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_84901d5c25bbac92)]
    fn reference_84901d5c25bbac92(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_84901d5c25bbac92"
        );
        std::hint::black_box(result)
    }
    fn setup_native_afd85a28ec7a0717(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AFD85A28EC7A0717,
        GROUP_NAME,
        "count_rust_i_40101_set_afd85a28ec7a0717"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_afd85a28ec7a0717)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_afd85a28ec7a0717)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_afd85a28ec7a0717)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_afd85a28ec7a0717)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_afd85a28ec7a0717)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_afd85a28ec7a0717)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_afd85a28ec7a0717)]
    #[bench::zero_run(args = (7usize), setup = setup_native_afd85a28ec7a0717)]
    #[bench::space_run(args = (8usize), setup = setup_native_afd85a28ec7a0717)]
    #[bench::newline_run(args = (9usize), setup = setup_native_afd85a28ec7a0717)]
    #[bench::alternating(args = (10usize), setup = setup_native_afd85a28ec7a0717)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_afd85a28ec7a0717)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_afd85a28ec7a0717)]
    fn native_afd85a28ec7a0717(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_afd85a28ec7a0717"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_afd85a28ec7a0717(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AFD85A28EC7A0717,
        GROUP_NAME,
        "count_rust_i_40101_set_afd85a28ec7a0717"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_afd85a28ec7a0717)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_afd85a28ec7a0717)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_afd85a28ec7a0717)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_afd85a28ec7a0717)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_afd85a28ec7a0717)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_afd85a28ec7a0717)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_afd85a28ec7a0717)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_afd85a28ec7a0717)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_afd85a28ec7a0717)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_afd85a28ec7a0717)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_afd85a28ec7a0717)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_afd85a28ec7a0717)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_afd85a28ec7a0717)]
    fn reference_afd85a28ec7a0717(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_afd85a28ec7a0717"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b4a3b494d07df785(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B4A3B494D07DF785,
        GROUP_NAME,
        "count_rust_i_40103_set_b4a3b494d07df785"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b4a3b494d07df785)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b4a3b494d07df785)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b4a3b494d07df785)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b4a3b494d07df785)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b4a3b494d07df785)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b4a3b494d07df785)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b4a3b494d07df785)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b4a3b494d07df785)]
    #[bench::space_run(args = (8usize), setup = setup_native_b4a3b494d07df785)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b4a3b494d07df785)]
    #[bench::alternating(args = (10usize), setup = setup_native_b4a3b494d07df785)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b4a3b494d07df785)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b4a3b494d07df785)]
    fn native_b4a3b494d07df785(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b4a3b494d07df785"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b4a3b494d07df785(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B4A3B494D07DF785,
        GROUP_NAME,
        "count_rust_i_40103_set_b4a3b494d07df785"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b4a3b494d07df785)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b4a3b494d07df785)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b4a3b494d07df785)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b4a3b494d07df785)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b4a3b494d07df785)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b4a3b494d07df785)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b4a3b494d07df785)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b4a3b494d07df785)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b4a3b494d07df785)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b4a3b494d07df785)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b4a3b494d07df785)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b4a3b494d07df785)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b4a3b494d07df785)]
    fn reference_b4a3b494d07df785(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b4a3b494d07df785"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bc2a9bb95109adba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BC2A9BB95109ADBA,
        GROUP_NAME,
        "count_rust_i_40014_set_bc2a9bb95109adba"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bc2a9bb95109adba)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bc2a9bb95109adba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bc2a9bb95109adba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bc2a9bb95109adba)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bc2a9bb95109adba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bc2a9bb95109adba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bc2a9bb95109adba)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bc2a9bb95109adba)]
    #[bench::space_run(args = (8usize), setup = setup_native_bc2a9bb95109adba)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bc2a9bb95109adba)]
    #[bench::alternating(args = (10usize), setup = setup_native_bc2a9bb95109adba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bc2a9bb95109adba)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bc2a9bb95109adba)]
    fn native_bc2a9bb95109adba(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bc2a9bb95109adba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bc2a9bb95109adba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BC2A9BB95109ADBA,
        GROUP_NAME,
        "count_rust_i_40014_set_bc2a9bb95109adba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bc2a9bb95109adba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bc2a9bb95109adba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bc2a9bb95109adba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bc2a9bb95109adba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bc2a9bb95109adba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bc2a9bb95109adba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bc2a9bb95109adba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bc2a9bb95109adba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bc2a9bb95109adba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bc2a9bb95109adba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bc2a9bb95109adba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bc2a9bb95109adba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bc2a9bb95109adba)]
    fn reference_bc2a9bb95109adba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bc2a9bb95109adba"
        );
        std::hint::black_box(result)
    }
    fn setup_native_07765d8786774e93(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_07765D8786774E93, GROUP_NAME, "count_rust_s_07765d8786774e93")]
    #[bench::empty(args = (0usize), setup = setup_native_07765d8786774e93)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_07765d8786774e93)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_07765d8786774e93)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_07765d8786774e93)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_07765d8786774e93)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_07765d8786774e93)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_07765d8786774e93)]
    #[bench::zero_run(args = (7usize), setup = setup_native_07765d8786774e93)]
    #[bench::space_run(args = (8usize), setup = setup_native_07765d8786774e93)]
    #[bench::newline_run(args = (9usize), setup = setup_native_07765d8786774e93)]
    #[bench::alternating(args = (10usize), setup = setup_native_07765d8786774e93)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_07765d8786774e93)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_07765d8786774e93)]
    fn native_07765d8786774e93(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_07765d8786774e93"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_07765d8786774e93(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_07765D8786774E93,
        GROUP_NAME,
        "count_rust_s_07765d8786774e93"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_07765d8786774e93)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_07765d8786774e93)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_07765d8786774e93)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_07765d8786774e93)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_07765d8786774e93)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_07765d8786774e93)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_07765d8786774e93)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_07765d8786774e93)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_07765d8786774e93)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_07765d8786774e93)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_07765d8786774e93)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_07765d8786774e93)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_07765d8786774e93)]
    fn reference_07765d8786774e93(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_07765d8786774e93"
        );
        std::hint::black_box(result)
    }
    fn setup_native_80f6f21a51c530bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_80F6F21A51C530BB,
        GROUP_NAME,
        "count_rust_a_za_z_d_80f6f21a51c530bb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_80f6f21a51c530bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_80f6f21a51c530bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_80f6f21a51c530bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_80f6f21a51c530bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_80f6f21a51c530bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_80f6f21a51c530bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_80f6f21a51c530bb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_80f6f21a51c530bb)]
    #[bench::space_run(args = (8usize), setup = setup_native_80f6f21a51c530bb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_80f6f21a51c530bb)]
    #[bench::alternating(args = (10usize), setup = setup_native_80f6f21a51c530bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_80f6f21a51c530bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_80f6f21a51c530bb)]
    fn native_80f6f21a51c530bb(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_80f6f21a51c530bb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_80f6f21a51c530bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_80F6F21A51C530BB,
        GROUP_NAME,
        "count_rust_a_za_z_d_80f6f21a51c530bb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_80f6f21a51c530bb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_80f6f21a51c530bb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_80f6f21a51c530bb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_80f6f21a51c530bb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_80f6f21a51c530bb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_80f6f21a51c530bb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_80f6f21a51c530bb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_80f6f21a51c530bb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_80f6f21a51c530bb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_80f6f21a51c530bb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_80f6f21a51c530bb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_80f6f21a51c530bb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_80f6f21a51c530bb)]
    fn reference_80f6f21a51c530bb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_80f6f21a51c530bb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f571265ecfbc20f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_F571265ECFBC20F7, GROUP_NAME, "count_rust_s_s_f571265ecfbc20f7")]
    #[bench::empty(args = (0usize), setup = setup_native_f571265ecfbc20f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f571265ecfbc20f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f571265ecfbc20f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f571265ecfbc20f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f571265ecfbc20f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f571265ecfbc20f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f571265ecfbc20f7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f571265ecfbc20f7)]
    #[bench::space_run(args = (8usize), setup = setup_native_f571265ecfbc20f7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f571265ecfbc20f7)]
    #[bench::alternating(args = (10usize), setup = setup_native_f571265ecfbc20f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f571265ecfbc20f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f571265ecfbc20f7)]
    fn native_f571265ecfbc20f7(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f571265ecfbc20f7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f571265ecfbc20f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F571265ECFBC20F7,
        GROUP_NAME,
        "count_rust_s_s_f571265ecfbc20f7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f571265ecfbc20f7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f571265ecfbc20f7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f571265ecfbc20f7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f571265ecfbc20f7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f571265ecfbc20f7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f571265ecfbc20f7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f571265ecfbc20f7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f571265ecfbc20f7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f571265ecfbc20f7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f571265ecfbc20f7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f571265ecfbc20f7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f571265ecfbc20f7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f571265ecfbc20f7)]
    fn reference_f571265ecfbc20f7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f571265ecfbc20f7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_829648f36a0a7a2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_829648F36A0A7A2F, GROUP_NAME, "count_rust_w_w_829648f36a0a7a2f")]
    #[bench::empty(args = (0usize), setup = setup_native_829648f36a0a7a2f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_829648f36a0a7a2f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_829648f36a0a7a2f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_829648f36a0a7a2f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_829648f36a0a7a2f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_829648f36a0a7a2f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_829648f36a0a7a2f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_829648f36a0a7a2f)]
    #[bench::space_run(args = (8usize), setup = setup_native_829648f36a0a7a2f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_829648f36a0a7a2f)]
    #[bench::alternating(args = (10usize), setup = setup_native_829648f36a0a7a2f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_829648f36a0a7a2f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_829648f36a0a7a2f)]
    fn native_829648f36a0a7a2f(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_829648f36a0a7a2f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_829648f36a0a7a2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_829648F36A0A7A2F,
        GROUP_NAME,
        "count_rust_w_w_829648f36a0a7a2f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_829648f36a0a7a2f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_829648f36a0a7a2f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_829648f36a0a7a2f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_829648f36a0a7a2f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_829648f36a0a7a2f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_829648f36a0a7a2f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_829648f36a0a7a2f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_829648f36a0a7a2f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_829648f36a0a7a2f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_829648f36a0a7a2f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_829648f36a0a7a2f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_829648f36a0a7a2f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_829648f36a0a7a2f)]
    fn reference_829648f36a0a7a2f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_829648f36a0a7a2f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b3f696c0e8c3fd27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B3F696C0E8C3FD27,
        GROUP_NAME,
        "count_rust_block_d_sequence_d_b3f696c0e8c3fd27"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b3f696c0e8c3fd27)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b3f696c0e8c3fd27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b3f696c0e8c3fd27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b3f696c0e8c3fd27)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b3f696c0e8c3fd27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b3f696c0e8c3fd27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b3f696c0e8c3fd27)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b3f696c0e8c3fd27)]
    #[bench::space_run(args = (8usize), setup = setup_native_b3f696c0e8c3fd27)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b3f696c0e8c3fd27)]
    #[bench::alternating(args = (10usize), setup = setup_native_b3f696c0e8c3fd27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b3f696c0e8c3fd27)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b3f696c0e8c3fd27)]
    fn native_b3f696c0e8c3fd27(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b3f696c0e8c3fd27"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b3f696c0e8c3fd27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B3F696C0E8C3FD27,
        GROUP_NAME,
        "count_rust_block_d_sequence_d_b3f696c0e8c3fd27"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b3f696c0e8c3fd27)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b3f696c0e8c3fd27)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b3f696c0e8c3fd27)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b3f696c0e8c3fd27)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b3f696c0e8c3fd27)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b3f696c0e8c3fd27)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b3f696c0e8c3fd27)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b3f696c0e8c3fd27)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b3f696c0e8c3fd27)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b3f696c0e8c3fd27)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b3f696c0e8c3fd27)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b3f696c0e8c3fd27)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b3f696c0e8c3fd27)]
    fn reference_b3f696c0e8c3fd27(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b3f696c0e8c3fd27"
        );
        std::hint::black_box(result)
    }
    fn setup_native_88d581e840591c21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_88D581E840591C21,
        GROUP_NAME,
        "count_rust_s_d_d_88d581e840591c21"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_88d581e840591c21)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_88d581e840591c21)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_88d581e840591c21)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_88d581e840591c21)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_88d581e840591c21)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_88d581e840591c21)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_88d581e840591c21)]
    #[bench::zero_run(args = (7usize), setup = setup_native_88d581e840591c21)]
    #[bench::space_run(args = (8usize), setup = setup_native_88d581e840591c21)]
    #[bench::newline_run(args = (9usize), setup = setup_native_88d581e840591c21)]
    #[bench::alternating(args = (10usize), setup = setup_native_88d581e840591c21)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_88d581e840591c21)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_88d581e840591c21)]
    fn native_88d581e840591c21(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_88d581e840591c21"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_88d581e840591c21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_88D581E840591C21,
        GROUP_NAME,
        "count_rust_s_d_d_88d581e840591c21"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_88d581e840591c21)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_88d581e840591c21)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_88d581e840591c21)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_88d581e840591c21)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_88d581e840591c21)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_88d581e840591c21)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_88d581e840591c21)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_88d581e840591c21)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_88d581e840591c21)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_88d581e840591c21)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_88d581e840591c21)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_88d581e840591c21)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_88d581e840591c21)]
    fn reference_88d581e840591c21(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_88d581e840591c21"
        );
        std::hint::black_box(result)
    }
    fn setup_native_df7f3583fdf1f1e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DF7F3583FDF1F1E8,
        GROUP_NAME,
        "count_rust_s_on_df7f3583fdf1f1e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_df7f3583fdf1f1e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_df7f3583fdf1f1e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_df7f3583fdf1f1e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_df7f3583fdf1f1e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_df7f3583fdf1f1e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_df7f3583fdf1f1e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_df7f3583fdf1f1e8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_df7f3583fdf1f1e8)]
    #[bench::space_run(args = (8usize), setup = setup_native_df7f3583fdf1f1e8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_df7f3583fdf1f1e8)]
    #[bench::alternating(args = (10usize), setup = setup_native_df7f3583fdf1f1e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_df7f3583fdf1f1e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_df7f3583fdf1f1e8)]
    fn native_df7f3583fdf1f1e8(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_df7f3583fdf1f1e8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df7f3583fdf1f1e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF7F3583FDF1F1E8,
        GROUP_NAME,
        "count_rust_s_on_df7f3583fdf1f1e8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df7f3583fdf1f1e8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df7f3583fdf1f1e8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df7f3583fdf1f1e8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df7f3583fdf1f1e8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df7f3583fdf1f1e8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df7f3583fdf1f1e8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df7f3583fdf1f1e8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df7f3583fdf1f1e8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df7f3583fdf1f1e8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df7f3583fdf1f1e8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df7f3583fdf1f1e8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df7f3583fdf1f1e8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df7f3583fdf1f1e8)]
    fn reference_df7f3583fdf1f1e8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df7f3583fdf1f1e8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d6ed455b3ac45627(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D6ED455B3AC45627,
        GROUP_NAME,
        "count_rust_pattern_d6ed455b3ac45627"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d6ed455b3ac45627)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d6ed455b3ac45627)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d6ed455b3ac45627)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d6ed455b3ac45627)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d6ed455b3ac45627)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d6ed455b3ac45627)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d6ed455b3ac45627)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d6ed455b3ac45627)]
    #[bench::space_run(args = (8usize), setup = setup_native_d6ed455b3ac45627)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d6ed455b3ac45627)]
    #[bench::alternating(args = (10usize), setup = setup_native_d6ed455b3ac45627)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d6ed455b3ac45627)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d6ed455b3ac45627)]
    fn native_d6ed455b3ac45627(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d6ed455b3ac45627"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d6ed455b3ac45627(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D6ED455B3AC45627,
        GROUP_NAME,
        "count_rust_pattern_d6ed455b3ac45627"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d6ed455b3ac45627)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d6ed455b3ac45627)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d6ed455b3ac45627)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d6ed455b3ac45627)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d6ed455b3ac45627)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d6ed455b3ac45627)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d6ed455b3ac45627)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d6ed455b3ac45627)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d6ed455b3ac45627)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d6ed455b3ac45627)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d6ed455b3ac45627)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d6ed455b3ac45627)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d6ed455b3ac45627)]
    fn reference_d6ed455b3ac45627(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d6ed455b3ac45627"
        );
        std::hint::black_box(result)
    }
    fn setup_native_58eb27e2c29dcfe2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_58EB27E2C29DCFE2, GROUP_NAME, "count_rust_w_s_58eb27e2c29dcfe2")]
    #[bench::empty(args = (0usize), setup = setup_native_58eb27e2c29dcfe2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_58eb27e2c29dcfe2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_58eb27e2c29dcfe2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_58eb27e2c29dcfe2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_58eb27e2c29dcfe2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_58eb27e2c29dcfe2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_58eb27e2c29dcfe2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_58eb27e2c29dcfe2)]
    #[bench::space_run(args = (8usize), setup = setup_native_58eb27e2c29dcfe2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_58eb27e2c29dcfe2)]
    #[bench::alternating(args = (10usize), setup = setup_native_58eb27e2c29dcfe2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_58eb27e2c29dcfe2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_58eb27e2c29dcfe2)]
    fn native_58eb27e2c29dcfe2(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_58eb27e2c29dcfe2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_58eb27e2c29dcfe2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_58EB27E2C29DCFE2,
        GROUP_NAME,
        "count_rust_w_s_58eb27e2c29dcfe2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_58eb27e2c29dcfe2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_58eb27e2c29dcfe2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_58eb27e2c29dcfe2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_58eb27e2c29dcfe2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_58eb27e2c29dcfe2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_58eb27e2c29dcfe2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_58eb27e2c29dcfe2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_58eb27e2c29dcfe2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_58eb27e2c29dcfe2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_58eb27e2c29dcfe2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_58eb27e2c29dcfe2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_58eb27e2c29dcfe2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_58eb27e2c29dcfe2)]
    fn reference_58eb27e2c29dcfe2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_58eb27e2c29dcfe2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7b1641a0d52a092e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7B1641A0D52A092E,
        GROUP_NAME,
        "count_rust_s_s_4_s_7b1641a0d52a092e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7b1641a0d52a092e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7b1641a0d52a092e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7b1641a0d52a092e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7b1641a0d52a092e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7b1641a0d52a092e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7b1641a0d52a092e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7b1641a0d52a092e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7b1641a0d52a092e)]
    #[bench::space_run(args = (8usize), setup = setup_native_7b1641a0d52a092e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7b1641a0d52a092e)]
    #[bench::alternating(args = (10usize), setup = setup_native_7b1641a0d52a092e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7b1641a0d52a092e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7b1641a0d52a092e)]
    fn native_7b1641a0d52a092e(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7b1641a0d52a092e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b1641a0d52a092e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B1641A0D52A092E,
        GROUP_NAME,
        "count_rust_s_s_4_s_7b1641a0d52a092e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b1641a0d52a092e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b1641a0d52a092e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b1641a0d52a092e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b1641a0d52a092e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b1641a0d52a092e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b1641a0d52a092e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b1641a0d52a092e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b1641a0d52a092e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b1641a0d52a092e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b1641a0d52a092e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b1641a0d52a092e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b1641a0d52a092e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b1641a0d52a092e)]
    fn reference_7b1641a0d52a092e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b1641a0d52a092e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1ed9d180f4dc6e52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1ED9D180F4DC6E52,
        GROUP_NAME,
        "count_rust_1_6_s_s_1ed9d180f4dc6e52"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1ed9d180f4dc6e52)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1ed9d180f4dc6e52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1ed9d180f4dc6e52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1ed9d180f4dc6e52)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1ed9d180f4dc6e52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1ed9d180f4dc6e52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1ed9d180f4dc6e52)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1ed9d180f4dc6e52)]
    #[bench::space_run(args = (8usize), setup = setup_native_1ed9d180f4dc6e52)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1ed9d180f4dc6e52)]
    #[bench::alternating(args = (10usize), setup = setup_native_1ed9d180f4dc6e52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1ed9d180f4dc6e52)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1ed9d180f4dc6e52)]
    fn native_1ed9d180f4dc6e52(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1ed9d180f4dc6e52"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1ed9d180f4dc6e52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1ED9D180F4DC6E52,
        GROUP_NAME,
        "count_rust_1_6_s_s_1ed9d180f4dc6e52"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1ed9d180f4dc6e52)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1ed9d180f4dc6e52)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1ed9d180f4dc6e52)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1ed9d180f4dc6e52)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1ed9d180f4dc6e52)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1ed9d180f4dc6e52)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1ed9d180f4dc6e52)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1ed9d180f4dc6e52)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1ed9d180f4dc6e52)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1ed9d180f4dc6e52)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1ed9d180f4dc6e52)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1ed9d180f4dc6e52)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1ed9d180f4dc6e52)]
    fn reference_1ed9d180f4dc6e52(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1ed9d180f4dc6e52"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fdce023c2433ce9c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FDCE023C2433CE9C,
        GROUP_NAME,
        "count_rust_1_6_s_fdce023c2433ce9c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fdce023c2433ce9c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fdce023c2433ce9c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fdce023c2433ce9c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fdce023c2433ce9c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fdce023c2433ce9c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fdce023c2433ce9c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fdce023c2433ce9c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fdce023c2433ce9c)]
    #[bench::space_run(args = (8usize), setup = setup_native_fdce023c2433ce9c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fdce023c2433ce9c)]
    #[bench::alternating(args = (10usize), setup = setup_native_fdce023c2433ce9c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fdce023c2433ce9c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fdce023c2433ce9c)]
    fn native_fdce023c2433ce9c(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fdce023c2433ce9c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fdce023c2433ce9c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FDCE023C2433CE9C,
        GROUP_NAME,
        "count_rust_1_6_s_fdce023c2433ce9c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fdce023c2433ce9c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fdce023c2433ce9c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fdce023c2433ce9c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fdce023c2433ce9c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fdce023c2433ce9c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fdce023c2433ce9c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fdce023c2433ce9c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fdce023c2433ce9c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fdce023c2433ce9c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fdce023c2433ce9c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fdce023c2433ce9c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fdce023c2433ce9c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fdce023c2433ce9c)]
    fn reference_fdce023c2433ce9c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fdce023c2433ce9c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cf8765f76aab9621(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CF8765F76AAB9621,
        GROUP_NAME,
        "count_rust_1_6_s_s_cf8765f76aab9621"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cf8765f76aab9621)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cf8765f76aab9621)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cf8765f76aab9621)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cf8765f76aab9621)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cf8765f76aab9621)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cf8765f76aab9621)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cf8765f76aab9621)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cf8765f76aab9621)]
    #[bench::space_run(args = (8usize), setup = setup_native_cf8765f76aab9621)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cf8765f76aab9621)]
    #[bench::alternating(args = (10usize), setup = setup_native_cf8765f76aab9621)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cf8765f76aab9621)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cf8765f76aab9621)]
    fn native_cf8765f76aab9621(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cf8765f76aab9621"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf8765f76aab9621(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF8765F76AAB9621,
        GROUP_NAME,
        "count_rust_1_6_s_s_cf8765f76aab9621"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf8765f76aab9621)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf8765f76aab9621)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf8765f76aab9621)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf8765f76aab9621)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf8765f76aab9621)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf8765f76aab9621)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf8765f76aab9621)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf8765f76aab9621)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf8765f76aab9621)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf8765f76aab9621)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf8765f76aab9621)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf8765f76aab9621)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf8765f76aab9621)]
    fn reference_cf8765f76aab9621(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf8765f76aab9621"
        );
        std::hint::black_box(result)
    }
    fn setup_native_471900fbc903d76f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_471900FBC903D76F,
        GROUP_NAME,
        "count_rust_pattern_471900fbc903d76f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_471900fbc903d76f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_471900fbc903d76f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_471900fbc903d76f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_471900fbc903d76f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_471900fbc903d76f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_471900fbc903d76f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_471900fbc903d76f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_471900fbc903d76f)]
    #[bench::space_run(args = (8usize), setup = setup_native_471900fbc903d76f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_471900fbc903d76f)]
    #[bench::alternating(args = (10usize), setup = setup_native_471900fbc903d76f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_471900fbc903d76f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_471900fbc903d76f)]
    fn native_471900fbc903d76f(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_471900fbc903d76f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_471900fbc903d76f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_471900FBC903D76F,
        GROUP_NAME,
        "count_rust_pattern_471900fbc903d76f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_471900fbc903d76f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_471900fbc903d76f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_471900fbc903d76f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_471900fbc903d76f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_471900fbc903d76f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_471900fbc903d76f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_471900fbc903d76f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_471900fbc903d76f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_471900fbc903d76f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_471900fbc903d76f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_471900fbc903d76f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_471900fbc903d76f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_471900fbc903d76f)]
    fn reference_471900fbc903d76f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_471900fbc903d76f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3a40cfdf8bdd53c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3A40CFDF8BDD53C5,
        GROUP_NAME,
        "count_rust_s_s_xx_s_3a40cfdf8bdd53c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3a40cfdf8bdd53c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3a40cfdf8bdd53c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3a40cfdf8bdd53c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3a40cfdf8bdd53c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3a40cfdf8bdd53c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3a40cfdf8bdd53c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3a40cfdf8bdd53c5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3a40cfdf8bdd53c5)]
    #[bench::space_run(args = (8usize), setup = setup_native_3a40cfdf8bdd53c5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3a40cfdf8bdd53c5)]
    #[bench::alternating(args = (10usize), setup = setup_native_3a40cfdf8bdd53c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3a40cfdf8bdd53c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3a40cfdf8bdd53c5)]
    fn native_3a40cfdf8bdd53c5(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3a40cfdf8bdd53c5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3a40cfdf8bdd53c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3A40CFDF8BDD53C5,
        GROUP_NAME,
        "count_rust_s_s_xx_s_3a40cfdf8bdd53c5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3a40cfdf8bdd53c5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3a40cfdf8bdd53c5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3a40cfdf8bdd53c5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3a40cfdf8bdd53c5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3a40cfdf8bdd53c5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3a40cfdf8bdd53c5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3a40cfdf8bdd53c5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3a40cfdf8bdd53c5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3a40cfdf8bdd53c5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3a40cfdf8bdd53c5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3a40cfdf8bdd53c5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3a40cfdf8bdd53c5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3a40cfdf8bdd53c5)]
    fn reference_3a40cfdf8bdd53c5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3a40cfdf8bdd53c5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fd6351619fc0358e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FD6351619FC0358E,
        GROUP_NAME,
        "count_rust_s_0_9_s_fd6351619fc0358e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fd6351619fc0358e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fd6351619fc0358e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fd6351619fc0358e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fd6351619fc0358e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fd6351619fc0358e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fd6351619fc0358e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fd6351619fc0358e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fd6351619fc0358e)]
    #[bench::space_run(args = (8usize), setup = setup_native_fd6351619fc0358e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fd6351619fc0358e)]
    #[bench::alternating(args = (10usize), setup = setup_native_fd6351619fc0358e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fd6351619fc0358e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fd6351619fc0358e)]
    fn native_fd6351619fc0358e(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fd6351619fc0358e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fd6351619fc0358e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FD6351619FC0358E,
        GROUP_NAME,
        "count_rust_s_0_9_s_fd6351619fc0358e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fd6351619fc0358e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fd6351619fc0358e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fd6351619fc0358e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fd6351619fc0358e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fd6351619fc0358e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fd6351619fc0358e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fd6351619fc0358e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fd6351619fc0358e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fd6351619fc0358e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fd6351619fc0358e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fd6351619fc0358e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fd6351619fc0358e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fd6351619fc0358e)]
    fn reference_fd6351619fc0358e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fd6351619fc0358e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_87f47b0d27d62e1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_87F47B0D27D62E1C,
        GROUP_NAME,
        "count_rust_pattern_87f47b0d27d62e1c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_87f47b0d27d62e1c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_87f47b0d27d62e1c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_87f47b0d27d62e1c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_87f47b0d27d62e1c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_87f47b0d27d62e1c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_87f47b0d27d62e1c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_87f47b0d27d62e1c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_87f47b0d27d62e1c)]
    #[bench::space_run(args = (8usize), setup = setup_native_87f47b0d27d62e1c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_87f47b0d27d62e1c)]
    #[bench::alternating(args = (10usize), setup = setup_native_87f47b0d27d62e1c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_87f47b0d27d62e1c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_87f47b0d27d62e1c)]
    fn native_87f47b0d27d62e1c(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_87f47b0d27d62e1c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_87f47b0d27d62e1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_87F47B0D27D62E1C,
        GROUP_NAME,
        "count_rust_pattern_87f47b0d27d62e1c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_87f47b0d27d62e1c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_87f47b0d27d62e1c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_87f47b0d27d62e1c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_87f47b0d27d62e1c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_87f47b0d27d62e1c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_87f47b0d27d62e1c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_87f47b0d27d62e1c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_87f47b0d27d62e1c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_87f47b0d27d62e1c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_87f47b0d27d62e1c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_87f47b0d27d62e1c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_87f47b0d27d62e1c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_87f47b0d27d62e1c)]
    fn reference_87f47b0d27d62e1c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_87f47b0d27d62e1c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a46c237bb86f32a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A46C237BB86F32A9,
        GROUP_NAME,
        "count_rust_s_dynamic_s_s_a46c237bb86f32a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a46c237bb86f32a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a46c237bb86f32a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a46c237bb86f32a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a46c237bb86f32a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a46c237bb86f32a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a46c237bb86f32a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a46c237bb86f32a9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a46c237bb86f32a9)]
    #[bench::space_run(args = (8usize), setup = setup_native_a46c237bb86f32a9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a46c237bb86f32a9)]
    #[bench::alternating(args = (10usize), setup = setup_native_a46c237bb86f32a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a46c237bb86f32a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a46c237bb86f32a9)]
    fn native_a46c237bb86f32a9(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a46c237bb86f32a9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a46c237bb86f32a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A46C237BB86F32A9,
        GROUP_NAME,
        "count_rust_s_dynamic_s_s_a46c237bb86f32a9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a46c237bb86f32a9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a46c237bb86f32a9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a46c237bb86f32a9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a46c237bb86f32a9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a46c237bb86f32a9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a46c237bb86f32a9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a46c237bb86f32a9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a46c237bb86f32a9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a46c237bb86f32a9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a46c237bb86f32a9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a46c237bb86f32a9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a46c237bb86f32a9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a46c237bb86f32a9)]
    fn reference_a46c237bb86f32a9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a46c237bb86f32a9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7587d75f17f34827(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7587D75F17F34827,
        GROUP_NAME,
        "count_rust_i_a_z_7587d75f17f34827"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7587d75f17f34827)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7587d75f17f34827)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7587d75f17f34827)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7587d75f17f34827)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7587d75f17f34827)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7587d75f17f34827)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7587d75f17f34827)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7587d75f17f34827)]
    #[bench::space_run(args = (8usize), setup = setup_native_7587d75f17f34827)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7587d75f17f34827)]
    #[bench::alternating(args = (10usize), setup = setup_native_7587d75f17f34827)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7587d75f17f34827)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7587d75f17f34827)]
    fn native_7587d75f17f34827(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7587d75f17f34827"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7587d75f17f34827(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7587D75F17F34827,
        GROUP_NAME,
        "count_rust_i_a_z_7587d75f17f34827"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7587d75f17f34827)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7587d75f17f34827)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7587d75f17f34827)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7587d75f17f34827)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7587d75f17f34827)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7587d75f17f34827)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7587d75f17f34827)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7587d75f17f34827)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7587d75f17f34827)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7587d75f17f34827)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7587d75f17f34827)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7587d75f17f34827)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7587d75f17f34827)]
    fn reference_7587d75f17f34827(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7587d75f17f34827"
        );
        std::hint::black_box(result)
    }
    fn setup_native_25a7808fc8f93653(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_25A7808FC8F93653,
        GROUP_NAME,
        "count_rust_i_checksums_txt_25a7808fc8f93653"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_25a7808fc8f93653)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_25a7808fc8f93653)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_25a7808fc8f93653)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_25a7808fc8f93653)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_25a7808fc8f93653)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_25a7808fc8f93653)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_25a7808fc8f93653)]
    #[bench::zero_run(args = (7usize), setup = setup_native_25a7808fc8f93653)]
    #[bench::space_run(args = (8usize), setup = setup_native_25a7808fc8f93653)]
    #[bench::newline_run(args = (9usize), setup = setup_native_25a7808fc8f93653)]
    #[bench::alternating(args = (10usize), setup = setup_native_25a7808fc8f93653)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_25a7808fc8f93653)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_25a7808fc8f93653)]
    fn native_25a7808fc8f93653(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_25a7808fc8f93653"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_25a7808fc8f93653(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_25A7808FC8F93653,
        GROUP_NAME,
        "count_rust_i_checksums_txt_25a7808fc8f93653"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_25a7808fc8f93653)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_25a7808fc8f93653)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_25a7808fc8f93653)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_25a7808fc8f93653)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_25a7808fc8f93653)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_25a7808fc8f93653)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_25a7808fc8f93653)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_25a7808fc8f93653)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_25a7808fc8f93653)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_25a7808fc8f93653)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_25a7808fc8f93653)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_25a7808fc8f93653)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_25a7808fc8f93653)]
    fn reference_25a7808fc8f93653(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_25a7808fc8f93653"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3d6735c1bc48cab1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3D6735C1BC48CAB1,
        GROUP_NAME,
        "count_rust_a_za_z_w_3d6735c1bc48cab1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3d6735c1bc48cab1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3d6735c1bc48cab1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3d6735c1bc48cab1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3d6735c1bc48cab1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3d6735c1bc48cab1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3d6735c1bc48cab1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3d6735c1bc48cab1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3d6735c1bc48cab1)]
    #[bench::space_run(args = (8usize), setup = setup_native_3d6735c1bc48cab1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3d6735c1bc48cab1)]
    #[bench::alternating(args = (10usize), setup = setup_native_3d6735c1bc48cab1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3d6735c1bc48cab1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3d6735c1bc48cab1)]
    fn native_3d6735c1bc48cab1(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3d6735c1bc48cab1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3d6735c1bc48cab1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3D6735C1BC48CAB1,
        GROUP_NAME,
        "count_rust_a_za_z_w_3d6735c1bc48cab1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3d6735c1bc48cab1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3d6735c1bc48cab1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3d6735c1bc48cab1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3d6735c1bc48cab1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3d6735c1bc48cab1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3d6735c1bc48cab1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3d6735c1bc48cab1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3d6735c1bc48cab1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3d6735c1bc48cab1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3d6735c1bc48cab1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3d6735c1bc48cab1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3d6735c1bc48cab1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3d6735c1bc48cab1)]
    fn reference_3d6735c1bc48cab1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3d6735c1bc48cab1"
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
                criterion::BenchmarkId::new(NATIVE_53DCF79F7EC6A63F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_53dcf79f7ec6a63f(regime);
                    bencher.iter(|| native_53dcf79f7ec6a63f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_53DCF79F7EC6A63F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_53dcf79f7ec6a63f(regime);
                    bencher.iter(|| reference_53dcf79f7ec6a63f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_90258F18764D1B25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_90258f18764d1b25(regime);
                    bencher.iter(|| native_90258f18764d1b25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_90258F18764D1B25.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_90258f18764d1b25(regime);
                    bencher.iter(|| reference_90258f18764d1b25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F14503D0DD41DF0B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f14503d0dd41df0b(regime);
                    bencher.iter(|| native_f14503d0dd41df0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F14503D0DD41DF0B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f14503d0dd41df0b(regime);
                    bencher.iter(|| reference_f14503d0dd41df0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EBFA8FCDE0915E02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ebfa8fcde0915e02(regime);
                    bencher.iter(|| native_ebfa8fcde0915e02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EBFA8FCDE0915E02.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ebfa8fcde0915e02(regime);
                    bencher.iter(|| reference_ebfa8fcde0915e02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_04387AC3FAF652FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_04387ac3faf652ff(regime);
                    bencher.iter(|| native_04387ac3faf652ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_04387AC3FAF652FF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_04387ac3faf652ff(regime);
                    bencher.iter(|| reference_04387ac3faf652ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_25A981017CEB0CCC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_25a981017ceb0ccc(regime);
                    bencher.iter(|| native_25a981017ceb0ccc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_25A981017CEB0CCC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_25a981017ceb0ccc(regime);
                    bencher.iter(|| reference_25a981017ceb0ccc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3D185EF6A46C47EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3d185ef6a46c47ee(regime);
                    bencher.iter(|| native_3d185ef6a46c47ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3D185EF6A46C47EE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3d185ef6a46c47ee(regime);
                    bencher.iter(|| reference_3d185ef6a46c47ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_84901D5C25BBAC92.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_84901d5c25bbac92(regime);
                    bencher.iter(|| native_84901d5c25bbac92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_84901D5C25BBAC92.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_84901d5c25bbac92(regime);
                    bencher.iter(|| reference_84901d5c25bbac92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AFD85A28EC7A0717.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_afd85a28ec7a0717(regime);
                    bencher.iter(|| native_afd85a28ec7a0717(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AFD85A28EC7A0717.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_afd85a28ec7a0717(regime);
                    bencher.iter(|| reference_afd85a28ec7a0717(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B4A3B494D07DF785.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b4a3b494d07df785(regime);
                    bencher.iter(|| native_b4a3b494d07df785(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B4A3B494D07DF785.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b4a3b494d07df785(regime);
                    bencher.iter(|| reference_b4a3b494d07df785(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BC2A9BB95109ADBA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bc2a9bb95109adba(regime);
                    bencher.iter(|| native_bc2a9bb95109adba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BC2A9BB95109ADBA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bc2a9bb95109adba(regime);
                    bencher.iter(|| reference_bc2a9bb95109adba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_07765D8786774E93.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_07765d8786774e93(regime);
                    bencher.iter(|| native_07765d8786774e93(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_07765D8786774E93.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_07765d8786774e93(regime);
                    bencher.iter(|| reference_07765d8786774e93(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_80F6F21A51C530BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_80f6f21a51c530bb(regime);
                    bencher.iter(|| native_80f6f21a51c530bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_80F6F21A51C530BB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_80f6f21a51c530bb(regime);
                    bencher.iter(|| reference_80f6f21a51c530bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F571265ECFBC20F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f571265ecfbc20f7(regime);
                    bencher.iter(|| native_f571265ecfbc20f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F571265ECFBC20F7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f571265ecfbc20f7(regime);
                    bencher.iter(|| reference_f571265ecfbc20f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_829648F36A0A7A2F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_829648f36a0a7a2f(regime);
                    bencher.iter(|| native_829648f36a0a7a2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_829648F36A0A7A2F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_829648f36a0a7a2f(regime);
                    bencher.iter(|| reference_829648f36a0a7a2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B3F696C0E8C3FD27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b3f696c0e8c3fd27(regime);
                    bencher.iter(|| native_b3f696c0e8c3fd27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B3F696C0E8C3FD27.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b3f696c0e8c3fd27(regime);
                    bencher.iter(|| reference_b3f696c0e8c3fd27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_88D581E840591C21.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_88d581e840591c21(regime);
                    bencher.iter(|| native_88d581e840591c21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_88D581E840591C21.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_88d581e840591c21(regime);
                    bencher.iter(|| reference_88d581e840591c21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DF7F3583FDF1F1E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_df7f3583fdf1f1e8(regime);
                    bencher.iter(|| native_df7f3583fdf1f1e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF7F3583FDF1F1E8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df7f3583fdf1f1e8(regime);
                    bencher.iter(|| reference_df7f3583fdf1f1e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D6ED455B3AC45627.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d6ed455b3ac45627(regime);
                    bencher.iter(|| native_d6ed455b3ac45627(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D6ED455B3AC45627.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d6ed455b3ac45627(regime);
                    bencher.iter(|| reference_d6ed455b3ac45627(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_58EB27E2C29DCFE2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_58eb27e2c29dcfe2(regime);
                    bencher.iter(|| native_58eb27e2c29dcfe2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_58EB27E2C29DCFE2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_58eb27e2c29dcfe2(regime);
                    bencher.iter(|| reference_58eb27e2c29dcfe2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7B1641A0D52A092E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7b1641a0d52a092e(regime);
                    bencher.iter(|| native_7b1641a0d52a092e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B1641A0D52A092E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b1641a0d52a092e(regime);
                    bencher.iter(|| reference_7b1641a0d52a092e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1ED9D180F4DC6E52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1ed9d180f4dc6e52(regime);
                    bencher.iter(|| native_1ed9d180f4dc6e52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1ED9D180F4DC6E52.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1ed9d180f4dc6e52(regime);
                    bencher.iter(|| reference_1ed9d180f4dc6e52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FDCE023C2433CE9C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fdce023c2433ce9c(regime);
                    bencher.iter(|| native_fdce023c2433ce9c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FDCE023C2433CE9C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fdce023c2433ce9c(regime);
                    bencher.iter(|| reference_fdce023c2433ce9c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CF8765F76AAB9621.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cf8765f76aab9621(regime);
                    bencher.iter(|| native_cf8765f76aab9621(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF8765F76AAB9621.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf8765f76aab9621(regime);
                    bencher.iter(|| reference_cf8765f76aab9621(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_471900FBC903D76F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_471900fbc903d76f(regime);
                    bencher.iter(|| native_471900fbc903d76f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_471900FBC903D76F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_471900fbc903d76f(regime);
                    bencher.iter(|| reference_471900fbc903d76f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3A40CFDF8BDD53C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3a40cfdf8bdd53c5(regime);
                    bencher.iter(|| native_3a40cfdf8bdd53c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3A40CFDF8BDD53C5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3a40cfdf8bdd53c5(regime);
                    bencher.iter(|| reference_3a40cfdf8bdd53c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FD6351619FC0358E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fd6351619fc0358e(regime);
                    bencher.iter(|| native_fd6351619fc0358e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FD6351619FC0358E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fd6351619fc0358e(regime);
                    bencher.iter(|| reference_fd6351619fc0358e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_87F47B0D27D62E1C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_87f47b0d27d62e1c(regime);
                    bencher.iter(|| native_87f47b0d27d62e1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_87F47B0D27D62E1C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_87f47b0d27d62e1c(regime);
                    bencher.iter(|| reference_87f47b0d27d62e1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A46C237BB86F32A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a46c237bb86f32a9(regime);
                    bencher.iter(|| native_a46c237bb86f32a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A46C237BB86F32A9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a46c237bb86f32a9(regime);
                    bencher.iter(|| reference_a46c237bb86f32a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7587D75F17F34827.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7587d75f17f34827(regime);
                    bencher.iter(|| native_7587d75f17f34827(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7587D75F17F34827.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7587d75f17f34827(regime);
                    bencher.iter(|| reference_7587d75f17f34827(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_25A7808FC8F93653.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_25a7808fc8f93653(regime);
                    bencher.iter(|| native_25a7808fc8f93653(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_25A7808FC8F93653.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_25a7808fc8f93653(regime);
                    bencher.iter(|| reference_25a7808fc8f93653(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3D6735C1BC48CAB1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3d6735c1bc48cab1(regime);
                    bencher.iter(|| native_3d6735c1bc48cab1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3D6735C1BC48CAB1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3d6735c1bc48cab1(regime);
                    bencher.iter(|| reference_3d6735c1bc48cab1(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_53DCF79F7EC6A63F , REFERENCE_53DCF79F7EC6A63F , NATIVE_90258F18764D1B25 , REFERENCE_90258F18764D1B25 , NATIVE_F14503D0DD41DF0B , REFERENCE_F14503D0DD41DF0B , NATIVE_EBFA8FCDE0915E02 , REFERENCE_EBFA8FCDE0915E02 , NATIVE_04387AC3FAF652FF , REFERENCE_04387AC3FAF652FF , NATIVE_25A981017CEB0CCC , REFERENCE_25A981017CEB0CCC , NATIVE_3D185EF6A46C47EE , REFERENCE_3D185EF6A46C47EE , NATIVE_84901D5C25BBAC92 , REFERENCE_84901D5C25BBAC92 , NATIVE_AFD85A28EC7A0717 , REFERENCE_AFD85A28EC7A0717 , NATIVE_B4A3B494D07DF785 , REFERENCE_B4A3B494D07DF785 , NATIVE_BC2A9BB95109ADBA , REFERENCE_BC2A9BB95109ADBA , NATIVE_07765D8786774E93 , REFERENCE_07765D8786774E93 , NATIVE_80F6F21A51C530BB , REFERENCE_80F6F21A51C530BB , NATIVE_F571265ECFBC20F7 , REFERENCE_F571265ECFBC20F7 , NATIVE_829648F36A0A7A2F , REFERENCE_829648F36A0A7A2F , NATIVE_B3F696C0E8C3FD27 , REFERENCE_B3F696C0E8C3FD27 , NATIVE_88D581E840591C21 , REFERENCE_88D581E840591C21 , NATIVE_DF7F3583FDF1F1E8 , REFERENCE_DF7F3583FDF1F1E8 , NATIVE_D6ED455B3AC45627 , REFERENCE_D6ED455B3AC45627 , NATIVE_58EB27E2C29DCFE2 , REFERENCE_58EB27E2C29DCFE2 , NATIVE_7B1641A0D52A092E , REFERENCE_7B1641A0D52A092E , NATIVE_1ED9D180F4DC6E52 , REFERENCE_1ED9D180F4DC6E52 , NATIVE_FDCE023C2433CE9C , REFERENCE_FDCE023C2433CE9C , NATIVE_CF8765F76AAB9621 , REFERENCE_CF8765F76AAB9621 , NATIVE_471900FBC903D76F , REFERENCE_471900FBC903D76F , NATIVE_3A40CFDF8BDD53C5 , REFERENCE_3A40CFDF8BDD53C5 , NATIVE_FD6351619FC0358E , REFERENCE_FD6351619FC0358E , NATIVE_87F47B0D27D62E1C , REFERENCE_87F47B0D27D62E1C , NATIVE_A46C237BB86F32A9 , REFERENCE_A46C237BB86F32A9 , NATIVE_7587D75F17F34827 , REFERENCE_7587D75F17F34827 , NATIVE_25A7808FC8F93653 , REFERENCE_25A7808FC8F93653 , NATIVE_3D6735C1BC48CAB1 , REFERENCE_3D6735C1BC48CAB1] , } , } ,);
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
