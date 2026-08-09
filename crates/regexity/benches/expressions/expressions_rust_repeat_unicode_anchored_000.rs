//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_repeat_unicode_anchored_000";
regexity::regex!(Native0, "(\\d+)x\\b", dialect = Rust);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "([€£$])([0-9]+) (?:and )?¢([0-9]{1,2})\\b",
    dialect = Rust
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native2, "(?i)^(COMMIT(.*))", dialect = Rust);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "(?i)^(ROLLBACK(.*))", dialect = Rust);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "(?i)^(UNLOCK BINLOG(.*))", dialect = Rust);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "(?i)^(UNLOCK TABLES(.*))", dialect = Rust);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "(?i)^(LOCK TABLES(.*))", dialect = Rust);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native7, "^([A-Za-z_]\\w*)\\s*=", dialect = Rust);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, "^([^/\\\\:]+:)(.+)$", dialect = Rust);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "^(\\s*version\\s*=\\s*)[\\\"'][^\\\"']*[\\\"'](.*)$",
    dialect = Rust
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Native10, "(?i)^(START(.*))", dialect = Rust);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Native11, "(?i)^(SELECT @@(.*))", dialect = Rust);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "(?i)^(SELECT LOGFILE_GROUP_NAME, FILE_NAME, TOTAL_EXTENTS, INITIAL_SIZE, ENGINE, EXTRA FROM INFORMATION_SCHEMA.FILES(.*))",
    dialect = Rust
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "(?i)^(SHOW VARIABLES LIKE 'lower_case_table_names'(.*))",
    dialect = Rust
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "(?i)^(SHOW VARIABLES LIKE 'sql_mode'(.*))",
    dialect = Rust
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Native15, "(?i)^(SET PROFILING(.*))", dialect = Rust);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, "(?i)^(SET AUTOCOMMIT(.*))", dialect = Rust);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Native17,
    "(?i)^(SET character_set_results(.*))",
    dialect = Rust
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Native18,
    "(?i)^(SET FOREIGN_KEY_CHECKS(.*))",
    dialect = Rust
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Native19, "(?i)^(SET NAMES(.*))", dialect = Rust);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Native20, "(?i)^(SET TRANSACTION(.*))", dialect = Rust);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Native21, "(?i)^(SET net_write_timeout(.*))", dialect = Rust);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Native22, "(?i)^(SET sql_mode(.*))", dialect = Rust);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "(?i)^(SET SQL_QUOTE_SHOW_CREATE(.*))",
    dialect = Rust
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Native24, "(?i)^(SET SQL_LOG_BIN(.*))", dialect = Rust);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Native25, "(?i)^(SET SQL_SELECT_LIMIT(.*))", dialect = Rust);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Native26,
    "(?i)^(SET SESSION TRANSACTION(.*))",
    dialect = Rust
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Native27,
    "^([^#].*?)[\\s*]+([\\w\\\\:.-]+)\\s*$",
    dialect = Rust
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Native28,
    "(?i)^(/\\* ApplicationName=(.*)SELECT @@(.*))",
    dialect = Rust
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Native29,
    "(?i)^(/\\* ApplicationName=(.*)SHOW @@(.*))",
    dialect = Rust
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Native30,
    "(?i)^(/\\* ApplicationName=(.*)SHOW VARIABLES(.*))",
    dialect = Rust
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Native31,
    "(?i)^(/\\* ApplicationName=(.*)SHOW PLUGINS)",
    dialect = Rust
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 14888usize,
        id: "7edd37d2fee9c6bb",
        pattern: "(\\d+)x\\b",
        engine: "Rust regex",
        url: "https://github.com/Emasoft/AgentlensPro/blob/aeb696fedab8500098a6720fa2a3ce021f993893/rust-core/crates/agentlens-core/src/account_state_timeline.rs#L26",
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
        index: 14759usize,
        id: "81652a2007c37dd7",
        pattern: "([€£$])([0-9]+) (?:and )?¢([0-9]{1,2})\\b",
        engine: "Rust regex",
        url: "https://github.com/akmathur1/Kiku-/blob/cd500ae0f50757d97935d37cc0a43f12261dffc6/src/normalize.rs#L557",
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
        index: 1529usize,
        id: "a82782b507e6b525",
        pattern: "(?i)^(COMMIT(.*))",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L56",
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
        index: 1533usize,
        id: "5c9f08245e08bfda",
        pattern: "(?i)^(ROLLBACK(.*))",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L55",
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
        index: 1557usize,
        id: "c5b732855a2af7b1",
        pattern: "(?i)^(UNLOCK BINLOG(.*))",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L87",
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
        index: 1558usize,
        id: "29f0262f951d5a79",
        pattern: "(?i)^(UNLOCK TABLES(.*))",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L78",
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
        index: 1532usize,
        id: "5bb0d851d20e89da",
        pattern: "(?i)^(LOCK TABLES(.*))",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L77",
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
        index: 14893usize,
        id: "229c1ebda8b23ce0",
        pattern: "^([A-Za-z_]\\w*)\\s*=",
        engine: "Rust regex",
        url: "https://github.com/nitra/7n-rules/blob/40af57694a1eba7dde1dd324e48cebd4a0aade45/crates/rules-core/src/concerns/nginx_default_tpl_template.rs#L166",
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
        index: 14248usize,
        id: "74b216ca8748723c",
        pattern: "^([^/\\\\:]+:)(.+)$",
        engine: "Rust regex",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/turbopack/crates/turbopack-core/src/resolve/parse.rs#L95",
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
        index: 14410usize,
        id: "f2a2681cada09eda",
        pattern: "^(\\s*version\\s*=\\s*)[\\\"'][^\\\"']*[\\\"'](.*)$",
        engine: "Rust regex",
        url: "https://github.com/loopflowstudio/loopflow/blob/ee302c4fea7f3ad9b796c00fb148a5d31f3587c5/rust/loopflow/src/ops/release.rs#L2964",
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
        index: 1556usize,
        id: "cee59c824857e012",
        pattern: "(?i)^(START(.*))",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L57",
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
        index: 1534usize,
        id: "7a2075901d6beece",
        pattern: "(?i)^(SELECT @@(.*))",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L34",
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
        index: 1535usize,
        id: "22a9c59bd66a39ff",
        pattern: "(?i)^(SELECT LOGFILE_GROUP_NAME, FILE_NAME, TOTAL_EXTENTS, INITIAL_SIZE, ENGINE, EXTRA FROM INFORMATION_SCHEMA.FILES(.*))",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L79",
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
        index: 1552usize,
        id: "7cfae3d69bdf13d5",
        pattern: "(?i)^(SHOW VARIABLES LIKE 'lower_case_table_names'(.*))",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L38",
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
        index: 1553usize,
        id: "ff48881e1ef3b8ed",
        pattern: "(?i)^(SHOW VARIABLES LIKE 'sql_mode'(.*))",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L50",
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
        index: 1541usize,
        id: "7d8f1c28a8664638",
        pattern: "(?i)^(SET PROFILING(.*))",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L70",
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
        index: 1538usize,
        id: "947bb5ba88b18a28",
        pattern: "(?i)^(SET AUTOCOMMIT(.*))",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L64",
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
        index: 1547usize,
        id: "da1adb6715cd6795",
        pattern: "(?i)^(SET character_set_results(.*))",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L61",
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
        index: 1539usize,
        id: "6bedae534d83785e",
        pattern: "(?i)^(SET FOREIGN_KEY_CHECKS(.*))",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L63",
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
        index: 1540usize,
        id: "b03aed8ba36b6d86",
        pattern: "(?i)^(SET NAMES(.*))",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L60",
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
        index: 1546usize,
        id: "fd8817912797ccae",
        pattern: "(?i)^(SET TRANSACTION(.*))",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L67",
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
        index: 1548usize,
        id: "fa4803a0b192bdd3",
        pattern: "(?i)^(SET net_write_timeout(.*))",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L62",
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
        index: 1549usize,
        id: "c19ce51c825a4c60",
        pattern: "(?i)^(SET sql_mode(.*))",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L68",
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
        index: 1544usize,
        id: "6ba37be01bc688cc",
        pattern: "(?i)^(SET SQL_QUOTE_SHOW_CREATE(.*))",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L76",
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
        index: 1543usize,
        id: "9bf21c87785fc367",
        pattern: "(?i)^(SET SQL_LOG_BIN(.*))",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L65",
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
        index: 1545usize,
        id: "8bd94c93d9a61381",
        pattern: "(?i)^(SET SQL_SELECT_LIMIT(.*))",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L69",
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
        index: 1542usize,
        id: "f961b88e711f4ce2",
        pattern: "(?i)^(SET SESSION TRANSACTION(.*))",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L66",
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
        index: 9765usize,
        id: "f1711af332c6d0e9",
        pattern: "^([^#].*?)[\\s*]+([\\w\\\\:.-]+)\\s*$",
        engine: "Rust regex",
        url: "https://github.com/PyO3/maturin/blob/479658ad9bce22c6e4955b2e47182111c166e37c/src/python_interpreter/discovery.rs#L223",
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
        index: 1506usize,
        id: "079abf18f3373094",
        pattern: "(?i)^(/\\* ApplicationName=(.*)SELECT @@(.*))",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L93",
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
        index: 1509usize,
        id: "70e5c82901c8bef1",
        pattern: "(?i)^(/\\* ApplicationName=(.*)SHOW @@(.*))",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L94",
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
        index: 1512usize,
        id: "60edc3cff457d878",
        pattern: "(?i)^(/\\* ApplicationName=(.*)SHOW VARIABLES(.*))",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L97",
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
        index: 1511usize,
        id: "050da04e0f0b7e5a",
        pattern: "(?i)^(/\\* ApplicationName=(.*)SHOW PLUGINS)",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L91",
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
    fn setup_native_7edd37d2fee9c6bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7EDD37D2FEE9C6BB,
        GROUP_NAME,
        "count_rust_d_x_b_7edd37d2fee9c6bb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7edd37d2fee9c6bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7edd37d2fee9c6bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7edd37d2fee9c6bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7edd37d2fee9c6bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7edd37d2fee9c6bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7edd37d2fee9c6bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7edd37d2fee9c6bb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7edd37d2fee9c6bb)]
    #[bench::space_run(args = (8usize), setup = setup_native_7edd37d2fee9c6bb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7edd37d2fee9c6bb)]
    #[bench::alternating(args = (10usize), setup = setup_native_7edd37d2fee9c6bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7edd37d2fee9c6bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7edd37d2fee9c6bb)]
    fn native_7edd37d2fee9c6bb(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7edd37d2fee9c6bb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7edd37d2fee9c6bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7EDD37D2FEE9C6BB,
        GROUP_NAME,
        "count_rust_d_x_b_7edd37d2fee9c6bb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7edd37d2fee9c6bb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7edd37d2fee9c6bb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7edd37d2fee9c6bb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7edd37d2fee9c6bb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7edd37d2fee9c6bb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7edd37d2fee9c6bb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7edd37d2fee9c6bb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7edd37d2fee9c6bb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7edd37d2fee9c6bb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7edd37d2fee9c6bb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7edd37d2fee9c6bb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7edd37d2fee9c6bb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7edd37d2fee9c6bb)]
    fn reference_7edd37d2fee9c6bb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7edd37d2fee9c6bb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_81652a2007c37dd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_81652A2007C37DD7,
        GROUP_NAME,
        "count_rust_0_9_and_0_81652a2007c37dd7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_81652a2007c37dd7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_81652a2007c37dd7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_81652a2007c37dd7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_81652a2007c37dd7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_81652a2007c37dd7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_81652a2007c37dd7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_81652a2007c37dd7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_81652a2007c37dd7)]
    #[bench::space_run(args = (8usize), setup = setup_native_81652a2007c37dd7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_81652a2007c37dd7)]
    #[bench::alternating(args = (10usize), setup = setup_native_81652a2007c37dd7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_81652a2007c37dd7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_81652a2007c37dd7)]
    fn native_81652a2007c37dd7(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_81652a2007c37dd7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_81652a2007c37dd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_81652A2007C37DD7,
        GROUP_NAME,
        "count_rust_0_9_and_0_81652a2007c37dd7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_81652a2007c37dd7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_81652a2007c37dd7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_81652a2007c37dd7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_81652a2007c37dd7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_81652a2007c37dd7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_81652a2007c37dd7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_81652a2007c37dd7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_81652a2007c37dd7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_81652a2007c37dd7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_81652a2007c37dd7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_81652a2007c37dd7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_81652a2007c37dd7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_81652a2007c37dd7)]
    fn reference_81652a2007c37dd7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_81652a2007c37dd7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a82782b507e6b525(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A82782B507E6B525,
        GROUP_NAME,
        "count_rust_i_commit_a82782b507e6b525"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a82782b507e6b525)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a82782b507e6b525)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a82782b507e6b525)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a82782b507e6b525)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a82782b507e6b525)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a82782b507e6b525)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a82782b507e6b525)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a82782b507e6b525)]
    #[bench::space_run(args = (8usize), setup = setup_native_a82782b507e6b525)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a82782b507e6b525)]
    #[bench::alternating(args = (10usize), setup = setup_native_a82782b507e6b525)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a82782b507e6b525)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a82782b507e6b525)]
    fn native_a82782b507e6b525(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a82782b507e6b525"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a82782b507e6b525(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A82782B507E6B525,
        GROUP_NAME,
        "count_rust_i_commit_a82782b507e6b525"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a82782b507e6b525)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a82782b507e6b525)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a82782b507e6b525)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a82782b507e6b525)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a82782b507e6b525)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a82782b507e6b525)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a82782b507e6b525)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a82782b507e6b525)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a82782b507e6b525)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a82782b507e6b525)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a82782b507e6b525)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a82782b507e6b525)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a82782b507e6b525)]
    fn reference_a82782b507e6b525(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a82782b507e6b525"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5c9f08245e08bfda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5C9F08245E08BFDA,
        GROUP_NAME,
        "count_rust_i_rollback_5c9f08245e08bfda"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5c9f08245e08bfda)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5c9f08245e08bfda)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5c9f08245e08bfda)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5c9f08245e08bfda)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5c9f08245e08bfda)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5c9f08245e08bfda)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5c9f08245e08bfda)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5c9f08245e08bfda)]
    #[bench::space_run(args = (8usize), setup = setup_native_5c9f08245e08bfda)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5c9f08245e08bfda)]
    #[bench::alternating(args = (10usize), setup = setup_native_5c9f08245e08bfda)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5c9f08245e08bfda)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5c9f08245e08bfda)]
    fn native_5c9f08245e08bfda(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5c9f08245e08bfda"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5c9f08245e08bfda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5C9F08245E08BFDA,
        GROUP_NAME,
        "count_rust_i_rollback_5c9f08245e08bfda"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5c9f08245e08bfda)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5c9f08245e08bfda)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5c9f08245e08bfda)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5c9f08245e08bfda)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5c9f08245e08bfda)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5c9f08245e08bfda)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5c9f08245e08bfda)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5c9f08245e08bfda)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5c9f08245e08bfda)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5c9f08245e08bfda)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5c9f08245e08bfda)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5c9f08245e08bfda)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5c9f08245e08bfda)]
    fn reference_5c9f08245e08bfda(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5c9f08245e08bfda"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c5b732855a2af7b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C5B732855A2AF7B1,
        GROUP_NAME,
        "count_rust_i_unlock_binlog_c5b732855a2af7b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c5b732855a2af7b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c5b732855a2af7b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c5b732855a2af7b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c5b732855a2af7b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c5b732855a2af7b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c5b732855a2af7b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c5b732855a2af7b1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c5b732855a2af7b1)]
    #[bench::space_run(args = (8usize), setup = setup_native_c5b732855a2af7b1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c5b732855a2af7b1)]
    #[bench::alternating(args = (10usize), setup = setup_native_c5b732855a2af7b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c5b732855a2af7b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c5b732855a2af7b1)]
    fn native_c5b732855a2af7b1(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c5b732855a2af7b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c5b732855a2af7b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C5B732855A2AF7B1,
        GROUP_NAME,
        "count_rust_i_unlock_binlog_c5b732855a2af7b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c5b732855a2af7b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c5b732855a2af7b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c5b732855a2af7b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c5b732855a2af7b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c5b732855a2af7b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c5b732855a2af7b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c5b732855a2af7b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c5b732855a2af7b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c5b732855a2af7b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c5b732855a2af7b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c5b732855a2af7b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c5b732855a2af7b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c5b732855a2af7b1)]
    fn reference_c5b732855a2af7b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c5b732855a2af7b1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_29f0262f951d5a79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_29F0262F951D5A79,
        GROUP_NAME,
        "count_rust_i_unlock_tables_29f0262f951d5a79"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_29f0262f951d5a79)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_29f0262f951d5a79)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_29f0262f951d5a79)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_29f0262f951d5a79)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_29f0262f951d5a79)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_29f0262f951d5a79)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_29f0262f951d5a79)]
    #[bench::zero_run(args = (7usize), setup = setup_native_29f0262f951d5a79)]
    #[bench::space_run(args = (8usize), setup = setup_native_29f0262f951d5a79)]
    #[bench::newline_run(args = (9usize), setup = setup_native_29f0262f951d5a79)]
    #[bench::alternating(args = (10usize), setup = setup_native_29f0262f951d5a79)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_29f0262f951d5a79)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_29f0262f951d5a79)]
    fn native_29f0262f951d5a79(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_29f0262f951d5a79"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_29f0262f951d5a79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_29F0262F951D5A79,
        GROUP_NAME,
        "count_rust_i_unlock_tables_29f0262f951d5a79"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_29f0262f951d5a79)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_29f0262f951d5a79)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_29f0262f951d5a79)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_29f0262f951d5a79)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_29f0262f951d5a79)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_29f0262f951d5a79)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_29f0262f951d5a79)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_29f0262f951d5a79)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_29f0262f951d5a79)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_29f0262f951d5a79)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_29f0262f951d5a79)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_29f0262f951d5a79)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_29f0262f951d5a79)]
    fn reference_29f0262f951d5a79(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_29f0262f951d5a79"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5bb0d851d20e89da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5BB0D851D20E89DA,
        GROUP_NAME,
        "count_rust_i_lock_tables_5bb0d851d20e89da"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5bb0d851d20e89da)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5bb0d851d20e89da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5bb0d851d20e89da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5bb0d851d20e89da)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5bb0d851d20e89da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5bb0d851d20e89da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5bb0d851d20e89da)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5bb0d851d20e89da)]
    #[bench::space_run(args = (8usize), setup = setup_native_5bb0d851d20e89da)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5bb0d851d20e89da)]
    #[bench::alternating(args = (10usize), setup = setup_native_5bb0d851d20e89da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5bb0d851d20e89da)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5bb0d851d20e89da)]
    fn native_5bb0d851d20e89da(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5bb0d851d20e89da"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5bb0d851d20e89da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5BB0D851D20E89DA,
        GROUP_NAME,
        "count_rust_i_lock_tables_5bb0d851d20e89da"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5bb0d851d20e89da)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5bb0d851d20e89da)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5bb0d851d20e89da)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5bb0d851d20e89da)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5bb0d851d20e89da)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5bb0d851d20e89da)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5bb0d851d20e89da)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5bb0d851d20e89da)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5bb0d851d20e89da)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5bb0d851d20e89da)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5bb0d851d20e89da)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5bb0d851d20e89da)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5bb0d851d20e89da)]
    fn reference_5bb0d851d20e89da(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5bb0d851d20e89da"
        );
        std::hint::black_box(result)
    }
    fn setup_native_229c1ebda8b23ce0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_229C1EBDA8B23CE0,
        GROUP_NAME,
        "count_rust_a_za_z_w_229c1ebda8b23ce0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_229c1ebda8b23ce0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_229c1ebda8b23ce0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_229c1ebda8b23ce0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_229c1ebda8b23ce0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_229c1ebda8b23ce0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_229c1ebda8b23ce0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_229c1ebda8b23ce0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_229c1ebda8b23ce0)]
    #[bench::space_run(args = (8usize), setup = setup_native_229c1ebda8b23ce0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_229c1ebda8b23ce0)]
    #[bench::alternating(args = (10usize), setup = setup_native_229c1ebda8b23ce0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_229c1ebda8b23ce0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_229c1ebda8b23ce0)]
    fn native_229c1ebda8b23ce0(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_229c1ebda8b23ce0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_229c1ebda8b23ce0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_229C1EBDA8B23CE0,
        GROUP_NAME,
        "count_rust_a_za_z_w_229c1ebda8b23ce0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_229c1ebda8b23ce0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_229c1ebda8b23ce0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_229c1ebda8b23ce0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_229c1ebda8b23ce0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_229c1ebda8b23ce0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_229c1ebda8b23ce0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_229c1ebda8b23ce0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_229c1ebda8b23ce0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_229c1ebda8b23ce0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_229c1ebda8b23ce0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_229c1ebda8b23ce0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_229c1ebda8b23ce0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_229c1ebda8b23ce0)]
    fn reference_229c1ebda8b23ce0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_229c1ebda8b23ce0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_74b216ca8748723c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_74B216CA8748723C,
        GROUP_NAME,
        "count_rust_pattern_74b216ca8748723c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_74b216ca8748723c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_74b216ca8748723c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_74b216ca8748723c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_74b216ca8748723c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_74b216ca8748723c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_74b216ca8748723c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_74b216ca8748723c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_74b216ca8748723c)]
    #[bench::space_run(args = (8usize), setup = setup_native_74b216ca8748723c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_74b216ca8748723c)]
    #[bench::alternating(args = (10usize), setup = setup_native_74b216ca8748723c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_74b216ca8748723c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_74b216ca8748723c)]
    fn native_74b216ca8748723c(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_74b216ca8748723c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_74b216ca8748723c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_74B216CA8748723C,
        GROUP_NAME,
        "count_rust_pattern_74b216ca8748723c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_74b216ca8748723c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_74b216ca8748723c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_74b216ca8748723c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_74b216ca8748723c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_74b216ca8748723c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_74b216ca8748723c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_74b216ca8748723c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_74b216ca8748723c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_74b216ca8748723c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_74b216ca8748723c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_74b216ca8748723c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_74b216ca8748723c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_74b216ca8748723c)]
    fn reference_74b216ca8748723c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_74b216ca8748723c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f2a2681cada09eda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F2A2681CADA09EDA,
        GROUP_NAME,
        "count_rust_s_version_s_s_f2a2681cada09eda"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f2a2681cada09eda)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f2a2681cada09eda)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f2a2681cada09eda)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f2a2681cada09eda)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f2a2681cada09eda)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f2a2681cada09eda)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f2a2681cada09eda)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f2a2681cada09eda)]
    #[bench::space_run(args = (8usize), setup = setup_native_f2a2681cada09eda)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f2a2681cada09eda)]
    #[bench::alternating(args = (10usize), setup = setup_native_f2a2681cada09eda)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f2a2681cada09eda)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f2a2681cada09eda)]
    fn native_f2a2681cada09eda(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f2a2681cada09eda"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f2a2681cada09eda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F2A2681CADA09EDA,
        GROUP_NAME,
        "count_rust_s_version_s_s_f2a2681cada09eda"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f2a2681cada09eda)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f2a2681cada09eda)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f2a2681cada09eda)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f2a2681cada09eda)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f2a2681cada09eda)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f2a2681cada09eda)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f2a2681cada09eda)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f2a2681cada09eda)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f2a2681cada09eda)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f2a2681cada09eda)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f2a2681cada09eda)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f2a2681cada09eda)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f2a2681cada09eda)]
    fn reference_f2a2681cada09eda(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f2a2681cada09eda"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cee59c824857e012(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CEE59C824857E012,
        GROUP_NAME,
        "count_rust_i_start_cee59c824857e012"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cee59c824857e012)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cee59c824857e012)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cee59c824857e012)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cee59c824857e012)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cee59c824857e012)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cee59c824857e012)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cee59c824857e012)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cee59c824857e012)]
    #[bench::space_run(args = (8usize), setup = setup_native_cee59c824857e012)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cee59c824857e012)]
    #[bench::alternating(args = (10usize), setup = setup_native_cee59c824857e012)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cee59c824857e012)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cee59c824857e012)]
    fn native_cee59c824857e012(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cee59c824857e012"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cee59c824857e012(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CEE59C824857E012,
        GROUP_NAME,
        "count_rust_i_start_cee59c824857e012"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cee59c824857e012)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cee59c824857e012)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cee59c824857e012)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cee59c824857e012)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cee59c824857e012)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cee59c824857e012)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cee59c824857e012)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cee59c824857e012)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cee59c824857e012)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cee59c824857e012)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cee59c824857e012)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cee59c824857e012)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cee59c824857e012)]
    fn reference_cee59c824857e012(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cee59c824857e012"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7a2075901d6beece(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7A2075901D6BEECE,
        GROUP_NAME,
        "count_rust_i_select_7a2075901d6beece"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7a2075901d6beece)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7a2075901d6beece)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7a2075901d6beece)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7a2075901d6beece)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7a2075901d6beece)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7a2075901d6beece)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7a2075901d6beece)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7a2075901d6beece)]
    #[bench::space_run(args = (8usize), setup = setup_native_7a2075901d6beece)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7a2075901d6beece)]
    #[bench::alternating(args = (10usize), setup = setup_native_7a2075901d6beece)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7a2075901d6beece)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7a2075901d6beece)]
    fn native_7a2075901d6beece(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7a2075901d6beece"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a2075901d6beece(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A2075901D6BEECE,
        GROUP_NAME,
        "count_rust_i_select_7a2075901d6beece"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a2075901d6beece)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a2075901d6beece)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a2075901d6beece)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a2075901d6beece)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a2075901d6beece)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a2075901d6beece)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a2075901d6beece)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a2075901d6beece)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a2075901d6beece)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a2075901d6beece)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a2075901d6beece)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a2075901d6beece)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a2075901d6beece)]
    fn reference_7a2075901d6beece(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a2075901d6beece"
        );
        std::hint::black_box(result)
    }
    fn setup_native_22a9c59bd66a39ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_22A9C59BD66A39FF,
        GROUP_NAME,
        "count_rust_i_select_logfile_group_22a9c59bd66a39ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_22a9c59bd66a39ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_22a9c59bd66a39ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_22a9c59bd66a39ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_22a9c59bd66a39ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_22a9c59bd66a39ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_22a9c59bd66a39ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_22a9c59bd66a39ff)]
    #[bench::zero_run(args = (7usize), setup = setup_native_22a9c59bd66a39ff)]
    #[bench::space_run(args = (8usize), setup = setup_native_22a9c59bd66a39ff)]
    #[bench::newline_run(args = (9usize), setup = setup_native_22a9c59bd66a39ff)]
    #[bench::alternating(args = (10usize), setup = setup_native_22a9c59bd66a39ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_22a9c59bd66a39ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_22a9c59bd66a39ff)]
    fn native_22a9c59bd66a39ff(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_22a9c59bd66a39ff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_22a9c59bd66a39ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_22A9C59BD66A39FF,
        GROUP_NAME,
        "count_rust_i_select_logfile_group_22a9c59bd66a39ff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_22a9c59bd66a39ff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_22a9c59bd66a39ff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_22a9c59bd66a39ff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_22a9c59bd66a39ff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_22a9c59bd66a39ff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_22a9c59bd66a39ff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_22a9c59bd66a39ff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_22a9c59bd66a39ff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_22a9c59bd66a39ff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_22a9c59bd66a39ff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_22a9c59bd66a39ff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_22a9c59bd66a39ff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_22a9c59bd66a39ff)]
    fn reference_22a9c59bd66a39ff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_22a9c59bd66a39ff"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7cfae3d69bdf13d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7CFAE3D69BDF13D5,
        GROUP_NAME,
        "count_rust_i_show_variables_like_7cfae3d69bdf13d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7cfae3d69bdf13d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7cfae3d69bdf13d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7cfae3d69bdf13d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7cfae3d69bdf13d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7cfae3d69bdf13d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7cfae3d69bdf13d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7cfae3d69bdf13d5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7cfae3d69bdf13d5)]
    #[bench::space_run(args = (8usize), setup = setup_native_7cfae3d69bdf13d5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7cfae3d69bdf13d5)]
    #[bench::alternating(args = (10usize), setup = setup_native_7cfae3d69bdf13d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7cfae3d69bdf13d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7cfae3d69bdf13d5)]
    fn native_7cfae3d69bdf13d5(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7cfae3d69bdf13d5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7cfae3d69bdf13d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7CFAE3D69BDF13D5,
        GROUP_NAME,
        "count_rust_i_show_variables_like_7cfae3d69bdf13d5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7cfae3d69bdf13d5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7cfae3d69bdf13d5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7cfae3d69bdf13d5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7cfae3d69bdf13d5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7cfae3d69bdf13d5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7cfae3d69bdf13d5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7cfae3d69bdf13d5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7cfae3d69bdf13d5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7cfae3d69bdf13d5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7cfae3d69bdf13d5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7cfae3d69bdf13d5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7cfae3d69bdf13d5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7cfae3d69bdf13d5)]
    fn reference_7cfae3d69bdf13d5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7cfae3d69bdf13d5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ff48881e1ef3b8ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FF48881E1EF3B8ED,
        GROUP_NAME,
        "count_rust_i_show_variables_like_ff48881e1ef3b8ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ff48881e1ef3b8ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ff48881e1ef3b8ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ff48881e1ef3b8ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ff48881e1ef3b8ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ff48881e1ef3b8ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ff48881e1ef3b8ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ff48881e1ef3b8ed)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ff48881e1ef3b8ed)]
    #[bench::space_run(args = (8usize), setup = setup_native_ff48881e1ef3b8ed)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ff48881e1ef3b8ed)]
    #[bench::alternating(args = (10usize), setup = setup_native_ff48881e1ef3b8ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ff48881e1ef3b8ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ff48881e1ef3b8ed)]
    fn native_ff48881e1ef3b8ed(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ff48881e1ef3b8ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ff48881e1ef3b8ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FF48881E1EF3B8ED,
        GROUP_NAME,
        "count_rust_i_show_variables_like_ff48881e1ef3b8ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ff48881e1ef3b8ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ff48881e1ef3b8ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ff48881e1ef3b8ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ff48881e1ef3b8ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ff48881e1ef3b8ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ff48881e1ef3b8ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ff48881e1ef3b8ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ff48881e1ef3b8ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ff48881e1ef3b8ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ff48881e1ef3b8ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ff48881e1ef3b8ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ff48881e1ef3b8ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ff48881e1ef3b8ed)]
    fn reference_ff48881e1ef3b8ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ff48881e1ef3b8ed"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7d8f1c28a8664638(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7D8F1C28A8664638,
        GROUP_NAME,
        "count_rust_i_set_profiling_7d8f1c28a8664638"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7d8f1c28a8664638)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7d8f1c28a8664638)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7d8f1c28a8664638)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7d8f1c28a8664638)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7d8f1c28a8664638)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7d8f1c28a8664638)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7d8f1c28a8664638)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7d8f1c28a8664638)]
    #[bench::space_run(args = (8usize), setup = setup_native_7d8f1c28a8664638)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7d8f1c28a8664638)]
    #[bench::alternating(args = (10usize), setup = setup_native_7d8f1c28a8664638)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7d8f1c28a8664638)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7d8f1c28a8664638)]
    fn native_7d8f1c28a8664638(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7d8f1c28a8664638"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7d8f1c28a8664638(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7D8F1C28A8664638,
        GROUP_NAME,
        "count_rust_i_set_profiling_7d8f1c28a8664638"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7d8f1c28a8664638)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7d8f1c28a8664638)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7d8f1c28a8664638)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7d8f1c28a8664638)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7d8f1c28a8664638)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7d8f1c28a8664638)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7d8f1c28a8664638)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7d8f1c28a8664638)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7d8f1c28a8664638)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7d8f1c28a8664638)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7d8f1c28a8664638)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7d8f1c28a8664638)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7d8f1c28a8664638)]
    fn reference_7d8f1c28a8664638(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7d8f1c28a8664638"
        );
        std::hint::black_box(result)
    }
    fn setup_native_947bb5ba88b18a28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_947BB5BA88B18A28,
        GROUP_NAME,
        "count_rust_i_set_autocommit_947bb5ba88b18a28"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_947bb5ba88b18a28)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_947bb5ba88b18a28)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_947bb5ba88b18a28)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_947bb5ba88b18a28)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_947bb5ba88b18a28)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_947bb5ba88b18a28)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_947bb5ba88b18a28)]
    #[bench::zero_run(args = (7usize), setup = setup_native_947bb5ba88b18a28)]
    #[bench::space_run(args = (8usize), setup = setup_native_947bb5ba88b18a28)]
    #[bench::newline_run(args = (9usize), setup = setup_native_947bb5ba88b18a28)]
    #[bench::alternating(args = (10usize), setup = setup_native_947bb5ba88b18a28)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_947bb5ba88b18a28)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_947bb5ba88b18a28)]
    fn native_947bb5ba88b18a28(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_947bb5ba88b18a28"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_947bb5ba88b18a28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_947BB5BA88B18A28,
        GROUP_NAME,
        "count_rust_i_set_autocommit_947bb5ba88b18a28"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_947bb5ba88b18a28)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_947bb5ba88b18a28)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_947bb5ba88b18a28)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_947bb5ba88b18a28)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_947bb5ba88b18a28)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_947bb5ba88b18a28)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_947bb5ba88b18a28)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_947bb5ba88b18a28)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_947bb5ba88b18a28)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_947bb5ba88b18a28)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_947bb5ba88b18a28)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_947bb5ba88b18a28)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_947bb5ba88b18a28)]
    fn reference_947bb5ba88b18a28(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_947bb5ba88b18a28"
        );
        std::hint::black_box(result)
    }
    fn setup_native_da1adb6715cd6795(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DA1ADB6715CD6795,
        GROUP_NAME,
        "count_rust_i_set_character_set_da1adb6715cd6795"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_da1adb6715cd6795)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_da1adb6715cd6795)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_da1adb6715cd6795)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_da1adb6715cd6795)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_da1adb6715cd6795)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_da1adb6715cd6795)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_da1adb6715cd6795)]
    #[bench::zero_run(args = (7usize), setup = setup_native_da1adb6715cd6795)]
    #[bench::space_run(args = (8usize), setup = setup_native_da1adb6715cd6795)]
    #[bench::newline_run(args = (9usize), setup = setup_native_da1adb6715cd6795)]
    #[bench::alternating(args = (10usize), setup = setup_native_da1adb6715cd6795)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_da1adb6715cd6795)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_da1adb6715cd6795)]
    fn native_da1adb6715cd6795(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_da1adb6715cd6795"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_da1adb6715cd6795(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DA1ADB6715CD6795,
        GROUP_NAME,
        "count_rust_i_set_character_set_da1adb6715cd6795"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_da1adb6715cd6795)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_da1adb6715cd6795)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_da1adb6715cd6795)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_da1adb6715cd6795)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_da1adb6715cd6795)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_da1adb6715cd6795)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_da1adb6715cd6795)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_da1adb6715cd6795)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_da1adb6715cd6795)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_da1adb6715cd6795)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_da1adb6715cd6795)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_da1adb6715cd6795)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_da1adb6715cd6795)]
    fn reference_da1adb6715cd6795(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_da1adb6715cd6795"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6bedae534d83785e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6BEDAE534D83785E,
        GROUP_NAME,
        "count_rust_i_set_foreign_key_6bedae534d83785e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6bedae534d83785e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6bedae534d83785e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6bedae534d83785e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6bedae534d83785e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6bedae534d83785e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6bedae534d83785e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6bedae534d83785e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6bedae534d83785e)]
    #[bench::space_run(args = (8usize), setup = setup_native_6bedae534d83785e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6bedae534d83785e)]
    #[bench::alternating(args = (10usize), setup = setup_native_6bedae534d83785e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6bedae534d83785e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6bedae534d83785e)]
    fn native_6bedae534d83785e(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6bedae534d83785e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6bedae534d83785e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6BEDAE534D83785E,
        GROUP_NAME,
        "count_rust_i_set_foreign_key_6bedae534d83785e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6bedae534d83785e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6bedae534d83785e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6bedae534d83785e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6bedae534d83785e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6bedae534d83785e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6bedae534d83785e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6bedae534d83785e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6bedae534d83785e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6bedae534d83785e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6bedae534d83785e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6bedae534d83785e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6bedae534d83785e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6bedae534d83785e)]
    fn reference_6bedae534d83785e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6bedae534d83785e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b03aed8ba36b6d86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B03AED8BA36B6D86,
        GROUP_NAME,
        "count_rust_i_set_names_b03aed8ba36b6d86"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b03aed8ba36b6d86)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b03aed8ba36b6d86)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b03aed8ba36b6d86)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b03aed8ba36b6d86)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b03aed8ba36b6d86)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b03aed8ba36b6d86)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b03aed8ba36b6d86)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b03aed8ba36b6d86)]
    #[bench::space_run(args = (8usize), setup = setup_native_b03aed8ba36b6d86)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b03aed8ba36b6d86)]
    #[bench::alternating(args = (10usize), setup = setup_native_b03aed8ba36b6d86)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b03aed8ba36b6d86)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b03aed8ba36b6d86)]
    fn native_b03aed8ba36b6d86(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b03aed8ba36b6d86"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b03aed8ba36b6d86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B03AED8BA36B6D86,
        GROUP_NAME,
        "count_rust_i_set_names_b03aed8ba36b6d86"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b03aed8ba36b6d86)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b03aed8ba36b6d86)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b03aed8ba36b6d86)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b03aed8ba36b6d86)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b03aed8ba36b6d86)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b03aed8ba36b6d86)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b03aed8ba36b6d86)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b03aed8ba36b6d86)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b03aed8ba36b6d86)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b03aed8ba36b6d86)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b03aed8ba36b6d86)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b03aed8ba36b6d86)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b03aed8ba36b6d86)]
    fn reference_b03aed8ba36b6d86(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b03aed8ba36b6d86"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fd8817912797ccae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FD8817912797CCAE,
        GROUP_NAME,
        "count_rust_i_set_transaction_fd8817912797ccae"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fd8817912797ccae)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fd8817912797ccae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fd8817912797ccae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fd8817912797ccae)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fd8817912797ccae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fd8817912797ccae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fd8817912797ccae)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fd8817912797ccae)]
    #[bench::space_run(args = (8usize), setup = setup_native_fd8817912797ccae)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fd8817912797ccae)]
    #[bench::alternating(args = (10usize), setup = setup_native_fd8817912797ccae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fd8817912797ccae)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fd8817912797ccae)]
    fn native_fd8817912797ccae(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fd8817912797ccae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fd8817912797ccae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FD8817912797CCAE,
        GROUP_NAME,
        "count_rust_i_set_transaction_fd8817912797ccae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fd8817912797ccae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fd8817912797ccae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fd8817912797ccae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fd8817912797ccae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fd8817912797ccae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fd8817912797ccae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fd8817912797ccae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fd8817912797ccae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fd8817912797ccae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fd8817912797ccae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fd8817912797ccae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fd8817912797ccae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fd8817912797ccae)]
    fn reference_fd8817912797ccae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fd8817912797ccae"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fa4803a0b192bdd3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FA4803A0B192BDD3,
        GROUP_NAME,
        "count_rust_i_set_net_write_fa4803a0b192bdd3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fa4803a0b192bdd3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fa4803a0b192bdd3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fa4803a0b192bdd3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fa4803a0b192bdd3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fa4803a0b192bdd3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fa4803a0b192bdd3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fa4803a0b192bdd3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fa4803a0b192bdd3)]
    #[bench::space_run(args = (8usize), setup = setup_native_fa4803a0b192bdd3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fa4803a0b192bdd3)]
    #[bench::alternating(args = (10usize), setup = setup_native_fa4803a0b192bdd3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fa4803a0b192bdd3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fa4803a0b192bdd3)]
    fn native_fa4803a0b192bdd3(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fa4803a0b192bdd3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa4803a0b192bdd3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA4803A0B192BDD3,
        GROUP_NAME,
        "count_rust_i_set_net_write_fa4803a0b192bdd3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa4803a0b192bdd3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa4803a0b192bdd3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa4803a0b192bdd3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa4803a0b192bdd3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa4803a0b192bdd3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa4803a0b192bdd3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa4803a0b192bdd3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa4803a0b192bdd3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa4803a0b192bdd3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa4803a0b192bdd3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa4803a0b192bdd3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa4803a0b192bdd3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa4803a0b192bdd3)]
    fn reference_fa4803a0b192bdd3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa4803a0b192bdd3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c19ce51c825a4c60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C19CE51C825A4C60,
        GROUP_NAME,
        "count_rust_i_set_sql_mode_c19ce51c825a4c60"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c19ce51c825a4c60)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c19ce51c825a4c60)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c19ce51c825a4c60)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c19ce51c825a4c60)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c19ce51c825a4c60)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c19ce51c825a4c60)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c19ce51c825a4c60)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c19ce51c825a4c60)]
    #[bench::space_run(args = (8usize), setup = setup_native_c19ce51c825a4c60)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c19ce51c825a4c60)]
    #[bench::alternating(args = (10usize), setup = setup_native_c19ce51c825a4c60)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c19ce51c825a4c60)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c19ce51c825a4c60)]
    fn native_c19ce51c825a4c60(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c19ce51c825a4c60"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c19ce51c825a4c60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C19CE51C825A4C60,
        GROUP_NAME,
        "count_rust_i_set_sql_mode_c19ce51c825a4c60"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c19ce51c825a4c60)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c19ce51c825a4c60)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c19ce51c825a4c60)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c19ce51c825a4c60)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c19ce51c825a4c60)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c19ce51c825a4c60)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c19ce51c825a4c60)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c19ce51c825a4c60)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c19ce51c825a4c60)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c19ce51c825a4c60)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c19ce51c825a4c60)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c19ce51c825a4c60)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c19ce51c825a4c60)]
    fn reference_c19ce51c825a4c60(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c19ce51c825a4c60"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6ba37be01bc688cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6BA37BE01BC688CC,
        GROUP_NAME,
        "count_rust_i_set_sql_quote_6ba37be01bc688cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6ba37be01bc688cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6ba37be01bc688cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6ba37be01bc688cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6ba37be01bc688cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6ba37be01bc688cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6ba37be01bc688cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6ba37be01bc688cc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6ba37be01bc688cc)]
    #[bench::space_run(args = (8usize), setup = setup_native_6ba37be01bc688cc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6ba37be01bc688cc)]
    #[bench::alternating(args = (10usize), setup = setup_native_6ba37be01bc688cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6ba37be01bc688cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6ba37be01bc688cc)]
    fn native_6ba37be01bc688cc(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6ba37be01bc688cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6ba37be01bc688cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6BA37BE01BC688CC,
        GROUP_NAME,
        "count_rust_i_set_sql_quote_6ba37be01bc688cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6ba37be01bc688cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6ba37be01bc688cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6ba37be01bc688cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6ba37be01bc688cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6ba37be01bc688cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6ba37be01bc688cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6ba37be01bc688cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6ba37be01bc688cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6ba37be01bc688cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6ba37be01bc688cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6ba37be01bc688cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6ba37be01bc688cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6ba37be01bc688cc)]
    fn reference_6ba37be01bc688cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6ba37be01bc688cc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9bf21c87785fc367(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9BF21C87785FC367,
        GROUP_NAME,
        "count_rust_i_set_sql_log_9bf21c87785fc367"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9bf21c87785fc367)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9bf21c87785fc367)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9bf21c87785fc367)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9bf21c87785fc367)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9bf21c87785fc367)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9bf21c87785fc367)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9bf21c87785fc367)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9bf21c87785fc367)]
    #[bench::space_run(args = (8usize), setup = setup_native_9bf21c87785fc367)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9bf21c87785fc367)]
    #[bench::alternating(args = (10usize), setup = setup_native_9bf21c87785fc367)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9bf21c87785fc367)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9bf21c87785fc367)]
    fn native_9bf21c87785fc367(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9bf21c87785fc367"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9bf21c87785fc367(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9BF21C87785FC367,
        GROUP_NAME,
        "count_rust_i_set_sql_log_9bf21c87785fc367"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9bf21c87785fc367)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9bf21c87785fc367)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9bf21c87785fc367)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9bf21c87785fc367)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9bf21c87785fc367)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9bf21c87785fc367)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9bf21c87785fc367)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9bf21c87785fc367)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9bf21c87785fc367)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9bf21c87785fc367)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9bf21c87785fc367)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9bf21c87785fc367)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9bf21c87785fc367)]
    fn reference_9bf21c87785fc367(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9bf21c87785fc367"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8bd94c93d9a61381(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8BD94C93D9A61381,
        GROUP_NAME,
        "count_rust_i_set_sql_select_8bd94c93d9a61381"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8bd94c93d9a61381)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8bd94c93d9a61381)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8bd94c93d9a61381)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8bd94c93d9a61381)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8bd94c93d9a61381)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8bd94c93d9a61381)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8bd94c93d9a61381)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8bd94c93d9a61381)]
    #[bench::space_run(args = (8usize), setup = setup_native_8bd94c93d9a61381)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8bd94c93d9a61381)]
    #[bench::alternating(args = (10usize), setup = setup_native_8bd94c93d9a61381)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8bd94c93d9a61381)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8bd94c93d9a61381)]
    fn native_8bd94c93d9a61381(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8bd94c93d9a61381"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8bd94c93d9a61381(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8BD94C93D9A61381,
        GROUP_NAME,
        "count_rust_i_set_sql_select_8bd94c93d9a61381"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8bd94c93d9a61381)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8bd94c93d9a61381)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8bd94c93d9a61381)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8bd94c93d9a61381)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8bd94c93d9a61381)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8bd94c93d9a61381)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8bd94c93d9a61381)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8bd94c93d9a61381)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8bd94c93d9a61381)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8bd94c93d9a61381)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8bd94c93d9a61381)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8bd94c93d9a61381)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8bd94c93d9a61381)]
    fn reference_8bd94c93d9a61381(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8bd94c93d9a61381"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f961b88e711f4ce2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F961B88E711F4CE2,
        GROUP_NAME,
        "count_rust_i_set_session_transaction_f961b88e711f4ce2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f961b88e711f4ce2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f961b88e711f4ce2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f961b88e711f4ce2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f961b88e711f4ce2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f961b88e711f4ce2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f961b88e711f4ce2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f961b88e711f4ce2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f961b88e711f4ce2)]
    #[bench::space_run(args = (8usize), setup = setup_native_f961b88e711f4ce2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f961b88e711f4ce2)]
    #[bench::alternating(args = (10usize), setup = setup_native_f961b88e711f4ce2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f961b88e711f4ce2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f961b88e711f4ce2)]
    fn native_f961b88e711f4ce2(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f961b88e711f4ce2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f961b88e711f4ce2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F961B88E711F4CE2,
        GROUP_NAME,
        "count_rust_i_set_session_transaction_f961b88e711f4ce2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f961b88e711f4ce2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f961b88e711f4ce2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f961b88e711f4ce2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f961b88e711f4ce2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f961b88e711f4ce2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f961b88e711f4ce2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f961b88e711f4ce2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f961b88e711f4ce2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f961b88e711f4ce2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f961b88e711f4ce2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f961b88e711f4ce2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f961b88e711f4ce2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f961b88e711f4ce2)]
    fn reference_f961b88e711f4ce2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f961b88e711f4ce2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f1711af332c6d0e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F1711AF332C6D0E9,
        GROUP_NAME,
        "count_rust_s_w_s_f1711af332c6d0e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f1711af332c6d0e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f1711af332c6d0e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f1711af332c6d0e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f1711af332c6d0e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f1711af332c6d0e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f1711af332c6d0e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f1711af332c6d0e9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f1711af332c6d0e9)]
    #[bench::space_run(args = (8usize), setup = setup_native_f1711af332c6d0e9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f1711af332c6d0e9)]
    #[bench::alternating(args = (10usize), setup = setup_native_f1711af332c6d0e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f1711af332c6d0e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f1711af332c6d0e9)]
    fn native_f1711af332c6d0e9(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f1711af332c6d0e9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f1711af332c6d0e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F1711AF332C6D0E9,
        GROUP_NAME,
        "count_rust_s_w_s_f1711af332c6d0e9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f1711af332c6d0e9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f1711af332c6d0e9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f1711af332c6d0e9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f1711af332c6d0e9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f1711af332c6d0e9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f1711af332c6d0e9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f1711af332c6d0e9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f1711af332c6d0e9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f1711af332c6d0e9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f1711af332c6d0e9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f1711af332c6d0e9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f1711af332c6d0e9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f1711af332c6d0e9)]
    fn reference_f1711af332c6d0e9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f1711af332c6d0e9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_079abf18f3373094(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_079ABF18F3373094,
        GROUP_NAME,
        "count_rust_i_applicationname_select_079abf18f3373094"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_079abf18f3373094)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_079abf18f3373094)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_079abf18f3373094)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_079abf18f3373094)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_079abf18f3373094)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_079abf18f3373094)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_079abf18f3373094)]
    #[bench::zero_run(args = (7usize), setup = setup_native_079abf18f3373094)]
    #[bench::space_run(args = (8usize), setup = setup_native_079abf18f3373094)]
    #[bench::newline_run(args = (9usize), setup = setup_native_079abf18f3373094)]
    #[bench::alternating(args = (10usize), setup = setup_native_079abf18f3373094)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_079abf18f3373094)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_079abf18f3373094)]
    fn native_079abf18f3373094(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_079abf18f3373094"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_079abf18f3373094(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_079ABF18F3373094,
        GROUP_NAME,
        "count_rust_i_applicationname_select_079abf18f3373094"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_079abf18f3373094)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_079abf18f3373094)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_079abf18f3373094)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_079abf18f3373094)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_079abf18f3373094)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_079abf18f3373094)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_079abf18f3373094)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_079abf18f3373094)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_079abf18f3373094)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_079abf18f3373094)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_079abf18f3373094)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_079abf18f3373094)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_079abf18f3373094)]
    fn reference_079abf18f3373094(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_079abf18f3373094"
        );
        std::hint::black_box(result)
    }
    fn setup_native_70e5c82901c8bef1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_70E5C82901C8BEF1,
        GROUP_NAME,
        "count_rust_i_applicationname_show_70e5c82901c8bef1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_70e5c82901c8bef1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_70e5c82901c8bef1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_70e5c82901c8bef1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_70e5c82901c8bef1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_70e5c82901c8bef1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_70e5c82901c8bef1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_70e5c82901c8bef1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_70e5c82901c8bef1)]
    #[bench::space_run(args = (8usize), setup = setup_native_70e5c82901c8bef1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_70e5c82901c8bef1)]
    #[bench::alternating(args = (10usize), setup = setup_native_70e5c82901c8bef1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_70e5c82901c8bef1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_70e5c82901c8bef1)]
    fn native_70e5c82901c8bef1(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_70e5c82901c8bef1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_70e5c82901c8bef1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_70E5C82901C8BEF1,
        GROUP_NAME,
        "count_rust_i_applicationname_show_70e5c82901c8bef1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_70e5c82901c8bef1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_70e5c82901c8bef1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_70e5c82901c8bef1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_70e5c82901c8bef1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_70e5c82901c8bef1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_70e5c82901c8bef1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_70e5c82901c8bef1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_70e5c82901c8bef1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_70e5c82901c8bef1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_70e5c82901c8bef1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_70e5c82901c8bef1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_70e5c82901c8bef1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_70e5c82901c8bef1)]
    fn reference_70e5c82901c8bef1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_70e5c82901c8bef1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_60edc3cff457d878(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_60EDC3CFF457D878,
        GROUP_NAME,
        "count_rust_i_applicationname_show_varia_60edc3cff457d878"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_60edc3cff457d878)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_60edc3cff457d878)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_60edc3cff457d878)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_60edc3cff457d878)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_60edc3cff457d878)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_60edc3cff457d878)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_60edc3cff457d878)]
    #[bench::zero_run(args = (7usize), setup = setup_native_60edc3cff457d878)]
    #[bench::space_run(args = (8usize), setup = setup_native_60edc3cff457d878)]
    #[bench::newline_run(args = (9usize), setup = setup_native_60edc3cff457d878)]
    #[bench::alternating(args = (10usize), setup = setup_native_60edc3cff457d878)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_60edc3cff457d878)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_60edc3cff457d878)]
    fn native_60edc3cff457d878(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_60edc3cff457d878"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_60edc3cff457d878(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_60EDC3CFF457D878,
        GROUP_NAME,
        "count_rust_i_applicationname_show_varia_60edc3cff457d878"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_60edc3cff457d878)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_60edc3cff457d878)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_60edc3cff457d878)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_60edc3cff457d878)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_60edc3cff457d878)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_60edc3cff457d878)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_60edc3cff457d878)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_60edc3cff457d878)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_60edc3cff457d878)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_60edc3cff457d878)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_60edc3cff457d878)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_60edc3cff457d878)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_60edc3cff457d878)]
    fn reference_60edc3cff457d878(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_60edc3cff457d878"
        );
        std::hint::black_box(result)
    }
    fn setup_native_050da04e0f0b7e5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_050DA04E0F0B7E5A,
        GROUP_NAME,
        "count_rust_i_applicationname_show_plugi_050da04e0f0b7e5a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_050da04e0f0b7e5a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_050da04e0f0b7e5a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_050da04e0f0b7e5a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_050da04e0f0b7e5a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_050da04e0f0b7e5a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_050da04e0f0b7e5a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_050da04e0f0b7e5a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_050da04e0f0b7e5a)]
    #[bench::space_run(args = (8usize), setup = setup_native_050da04e0f0b7e5a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_050da04e0f0b7e5a)]
    #[bench::alternating(args = (10usize), setup = setup_native_050da04e0f0b7e5a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_050da04e0f0b7e5a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_050da04e0f0b7e5a)]
    fn native_050da04e0f0b7e5a(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_050da04e0f0b7e5a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_050da04e0f0b7e5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_050DA04E0F0B7E5A,
        GROUP_NAME,
        "count_rust_i_applicationname_show_plugi_050da04e0f0b7e5a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_050da04e0f0b7e5a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_050da04e0f0b7e5a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_050da04e0f0b7e5a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_050da04e0f0b7e5a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_050da04e0f0b7e5a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_050da04e0f0b7e5a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_050da04e0f0b7e5a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_050da04e0f0b7e5a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_050da04e0f0b7e5a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_050da04e0f0b7e5a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_050da04e0f0b7e5a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_050da04e0f0b7e5a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_050da04e0f0b7e5a)]
    fn reference_050da04e0f0b7e5a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_050da04e0f0b7e5a"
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
                criterion::BenchmarkId::new(NATIVE_7EDD37D2FEE9C6BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7edd37d2fee9c6bb(regime);
                    bencher.iter(|| native_7edd37d2fee9c6bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7EDD37D2FEE9C6BB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7edd37d2fee9c6bb(regime);
                    bencher.iter(|| reference_7edd37d2fee9c6bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_81652A2007C37DD7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_81652a2007c37dd7(regime);
                    bencher.iter(|| native_81652a2007c37dd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_81652A2007C37DD7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_81652a2007c37dd7(regime);
                    bencher.iter(|| reference_81652a2007c37dd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A82782B507E6B525.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a82782b507e6b525(regime);
                    bencher.iter(|| native_a82782b507e6b525(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A82782B507E6B525.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a82782b507e6b525(regime);
                    bencher.iter(|| reference_a82782b507e6b525(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5C9F08245E08BFDA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5c9f08245e08bfda(regime);
                    bencher.iter(|| native_5c9f08245e08bfda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5C9F08245E08BFDA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5c9f08245e08bfda(regime);
                    bencher.iter(|| reference_5c9f08245e08bfda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C5B732855A2AF7B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c5b732855a2af7b1(regime);
                    bencher.iter(|| native_c5b732855a2af7b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C5B732855A2AF7B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c5b732855a2af7b1(regime);
                    bencher.iter(|| reference_c5b732855a2af7b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_29F0262F951D5A79.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_29f0262f951d5a79(regime);
                    bencher.iter(|| native_29f0262f951d5a79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_29F0262F951D5A79.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_29f0262f951d5a79(regime);
                    bencher.iter(|| reference_29f0262f951d5a79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5BB0D851D20E89DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5bb0d851d20e89da(regime);
                    bencher.iter(|| native_5bb0d851d20e89da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5BB0D851D20E89DA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5bb0d851d20e89da(regime);
                    bencher.iter(|| reference_5bb0d851d20e89da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_229C1EBDA8B23CE0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_229c1ebda8b23ce0(regime);
                    bencher.iter(|| native_229c1ebda8b23ce0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_229C1EBDA8B23CE0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_229c1ebda8b23ce0(regime);
                    bencher.iter(|| reference_229c1ebda8b23ce0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_74B216CA8748723C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_74b216ca8748723c(regime);
                    bencher.iter(|| native_74b216ca8748723c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_74B216CA8748723C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_74b216ca8748723c(regime);
                    bencher.iter(|| reference_74b216ca8748723c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F2A2681CADA09EDA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f2a2681cada09eda(regime);
                    bencher.iter(|| native_f2a2681cada09eda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F2A2681CADA09EDA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f2a2681cada09eda(regime);
                    bencher.iter(|| reference_f2a2681cada09eda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CEE59C824857E012.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cee59c824857e012(regime);
                    bencher.iter(|| native_cee59c824857e012(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CEE59C824857E012.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cee59c824857e012(regime);
                    bencher.iter(|| reference_cee59c824857e012(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7A2075901D6BEECE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7a2075901d6beece(regime);
                    bencher.iter(|| native_7a2075901d6beece(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A2075901D6BEECE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a2075901d6beece(regime);
                    bencher.iter(|| reference_7a2075901d6beece(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_22A9C59BD66A39FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_22a9c59bd66a39ff(regime);
                    bencher.iter(|| native_22a9c59bd66a39ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_22A9C59BD66A39FF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_22a9c59bd66a39ff(regime);
                    bencher.iter(|| reference_22a9c59bd66a39ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7CFAE3D69BDF13D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7cfae3d69bdf13d5(regime);
                    bencher.iter(|| native_7cfae3d69bdf13d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7CFAE3D69BDF13D5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7cfae3d69bdf13d5(regime);
                    bencher.iter(|| reference_7cfae3d69bdf13d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FF48881E1EF3B8ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ff48881e1ef3b8ed(regime);
                    bencher.iter(|| native_ff48881e1ef3b8ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FF48881E1EF3B8ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ff48881e1ef3b8ed(regime);
                    bencher.iter(|| reference_ff48881e1ef3b8ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7D8F1C28A8664638.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7d8f1c28a8664638(regime);
                    bencher.iter(|| native_7d8f1c28a8664638(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7D8F1C28A8664638.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7d8f1c28a8664638(regime);
                    bencher.iter(|| reference_7d8f1c28a8664638(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_947BB5BA88B18A28.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_947bb5ba88b18a28(regime);
                    bencher.iter(|| native_947bb5ba88b18a28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_947BB5BA88B18A28.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_947bb5ba88b18a28(regime);
                    bencher.iter(|| reference_947bb5ba88b18a28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DA1ADB6715CD6795.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_da1adb6715cd6795(regime);
                    bencher.iter(|| native_da1adb6715cd6795(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DA1ADB6715CD6795.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_da1adb6715cd6795(regime);
                    bencher.iter(|| reference_da1adb6715cd6795(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6BEDAE534D83785E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6bedae534d83785e(regime);
                    bencher.iter(|| native_6bedae534d83785e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6BEDAE534D83785E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6bedae534d83785e(regime);
                    bencher.iter(|| reference_6bedae534d83785e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B03AED8BA36B6D86.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b03aed8ba36b6d86(regime);
                    bencher.iter(|| native_b03aed8ba36b6d86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B03AED8BA36B6D86.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b03aed8ba36b6d86(regime);
                    bencher.iter(|| reference_b03aed8ba36b6d86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FD8817912797CCAE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fd8817912797ccae(regime);
                    bencher.iter(|| native_fd8817912797ccae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FD8817912797CCAE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fd8817912797ccae(regime);
                    bencher.iter(|| reference_fd8817912797ccae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FA4803A0B192BDD3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fa4803a0b192bdd3(regime);
                    bencher.iter(|| native_fa4803a0b192bdd3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA4803A0B192BDD3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa4803a0b192bdd3(regime);
                    bencher.iter(|| reference_fa4803a0b192bdd3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C19CE51C825A4C60.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c19ce51c825a4c60(regime);
                    bencher.iter(|| native_c19ce51c825a4c60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C19CE51C825A4C60.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c19ce51c825a4c60(regime);
                    bencher.iter(|| reference_c19ce51c825a4c60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6BA37BE01BC688CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6ba37be01bc688cc(regime);
                    bencher.iter(|| native_6ba37be01bc688cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6BA37BE01BC688CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6ba37be01bc688cc(regime);
                    bencher.iter(|| reference_6ba37be01bc688cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9BF21C87785FC367.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9bf21c87785fc367(regime);
                    bencher.iter(|| native_9bf21c87785fc367(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9BF21C87785FC367.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9bf21c87785fc367(regime);
                    bencher.iter(|| reference_9bf21c87785fc367(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8BD94C93D9A61381.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8bd94c93d9a61381(regime);
                    bencher.iter(|| native_8bd94c93d9a61381(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8BD94C93D9A61381.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8bd94c93d9a61381(regime);
                    bencher.iter(|| reference_8bd94c93d9a61381(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F961B88E711F4CE2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f961b88e711f4ce2(regime);
                    bencher.iter(|| native_f961b88e711f4ce2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F961B88E711F4CE2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f961b88e711f4ce2(regime);
                    bencher.iter(|| reference_f961b88e711f4ce2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F1711AF332C6D0E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f1711af332c6d0e9(regime);
                    bencher.iter(|| native_f1711af332c6d0e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F1711AF332C6D0E9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f1711af332c6d0e9(regime);
                    bencher.iter(|| reference_f1711af332c6d0e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_079ABF18F3373094.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_079abf18f3373094(regime);
                    bencher.iter(|| native_079abf18f3373094(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_079ABF18F3373094.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_079abf18f3373094(regime);
                    bencher.iter(|| reference_079abf18f3373094(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_70E5C82901C8BEF1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_70e5c82901c8bef1(regime);
                    bencher.iter(|| native_70e5c82901c8bef1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_70E5C82901C8BEF1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_70e5c82901c8bef1(regime);
                    bencher.iter(|| reference_70e5c82901c8bef1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_60EDC3CFF457D878.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_60edc3cff457d878(regime);
                    bencher.iter(|| native_60edc3cff457d878(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_60EDC3CFF457D878.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_60edc3cff457d878(regime);
                    bencher.iter(|| reference_60edc3cff457d878(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_050DA04E0F0B7E5A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_050da04e0f0b7e5a(regime);
                    bencher.iter(|| native_050da04e0f0b7e5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_050DA04E0F0B7E5A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_050da04e0f0b7e5a(regime);
                    bencher.iter(|| reference_050da04e0f0b7e5a(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_7EDD37D2FEE9C6BB , REFERENCE_7EDD37D2FEE9C6BB , NATIVE_81652A2007C37DD7 , REFERENCE_81652A2007C37DD7 , NATIVE_A82782B507E6B525 , REFERENCE_A82782B507E6B525 , NATIVE_5C9F08245E08BFDA , REFERENCE_5C9F08245E08BFDA , NATIVE_C5B732855A2AF7B1 , REFERENCE_C5B732855A2AF7B1 , NATIVE_29F0262F951D5A79 , REFERENCE_29F0262F951D5A79 , NATIVE_5BB0D851D20E89DA , REFERENCE_5BB0D851D20E89DA , NATIVE_229C1EBDA8B23CE0 , REFERENCE_229C1EBDA8B23CE0 , NATIVE_74B216CA8748723C , REFERENCE_74B216CA8748723C , NATIVE_F2A2681CADA09EDA , REFERENCE_F2A2681CADA09EDA , NATIVE_CEE59C824857E012 , REFERENCE_CEE59C824857E012 , NATIVE_7A2075901D6BEECE , REFERENCE_7A2075901D6BEECE , NATIVE_22A9C59BD66A39FF , REFERENCE_22A9C59BD66A39FF , NATIVE_7CFAE3D69BDF13D5 , REFERENCE_7CFAE3D69BDF13D5 , NATIVE_FF48881E1EF3B8ED , REFERENCE_FF48881E1EF3B8ED , NATIVE_7D8F1C28A8664638 , REFERENCE_7D8F1C28A8664638 , NATIVE_947BB5BA88B18A28 , REFERENCE_947BB5BA88B18A28 , NATIVE_DA1ADB6715CD6795 , REFERENCE_DA1ADB6715CD6795 , NATIVE_6BEDAE534D83785E , REFERENCE_6BEDAE534D83785E , NATIVE_B03AED8BA36B6D86 , REFERENCE_B03AED8BA36B6D86 , NATIVE_FD8817912797CCAE , REFERENCE_FD8817912797CCAE , NATIVE_FA4803A0B192BDD3 , REFERENCE_FA4803A0B192BDD3 , NATIVE_C19CE51C825A4C60 , REFERENCE_C19CE51C825A4C60 , NATIVE_6BA37BE01BC688CC , REFERENCE_6BA37BE01BC688CC , NATIVE_9BF21C87785FC367 , REFERENCE_9BF21C87785FC367 , NATIVE_8BD94C93D9A61381 , REFERENCE_8BD94C93D9A61381 , NATIVE_F961B88E711F4CE2 , REFERENCE_F961B88E711F4CE2 , NATIVE_F1711AF332C6D0E9 , REFERENCE_F1711AF332C6D0E9 , NATIVE_079ABF18F3373094 , REFERENCE_079ABF18F3373094 , NATIVE_70E5C82901C8BEF1 , REFERENCE_70E5C82901C8BEF1 , NATIVE_60EDC3CFF457D878 , REFERENCE_60EDC3CFF457D878 , NATIVE_050DA04E0F0B7E5A , REFERENCE_050DA04E0F0B7E5A] , } , } ,);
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
