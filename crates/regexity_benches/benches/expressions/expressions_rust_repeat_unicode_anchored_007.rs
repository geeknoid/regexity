//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_repeat_unicode_anchored_007";
regexity::regex!(
    Native0,
    "\\b(\\d{4})[/\\-.](\\d{1,2})[/\\-.](\\d{1,2})\\b",
    dialect = Rust
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "\\b(\\d{4})-(\\d{1,2})-(\\d{1,2})\\b",
    dialect = Rust
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "(?i)\\bbearer\\s+[a-z0-9._~+/=-]{6,}",
    dialect = Rust
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "(?i)\\bbearer\\s+[a-z0-9._~+/=-]{8,}",
    dialect = Rust
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "(?i)\\bnext steps?\\b", dialect = Rust);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "(?i)\\btháng\\s+tháng\\s+(\\S+)", dialect = Rust);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "(?i)\\bngày\\s+ngày\\s+(\\S+)", dialect = Rust);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "(?i)\\bWHSE\\s*:\\s*([0-9]{2,5})\\b",
    dialect = Rust
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, "(?i)\\bhôm\\s+ngày\\s+(\\S+)", dialect = Rust);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "(?i)\\bnăm\\s+năm\\s+(\\S+)", dialect = Rust);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Native10, "(?i)\\blúc\\s*(\\d+)g\\b", dialect = Rust);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Native11, "(?i)\\bassert(?:ion)?\\b", dialect = Rust);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "\\b\\d{4,}\\b", dialect = Rust);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "\\b\\d+\\b", dialect = Rust);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Native14, "\\b[\\w-]+\\b", dialect = Rust);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "(?i)\\b[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\\.[A-Z|a-z]{2,}\\b",
    dialect = Rust
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, "\\b\\d+\\.\\d{3}\\b", dialect = Rust);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Native17, "\\b\\d+\\.\\d%", dialect = Rust);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Native18, "\\b\\d{4}\\b", dialect = Rust);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Native19,
    "\\b\\d{3}[-\\s]?\\d{2}[-\\s]?\\d{4}\\b",
    dialect = Rust
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Native20,
    "(?i)\\bST\\s*:\\s*([0-9]{3,4})\\b",
    dialect = Rust
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Native21,
    "(?i)\\b[A-Z]:[\\\\/]Users[\\\\/][^\\\\/\\r\\n\\s]+",
    dialect = Rust
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Native22,
    "(?i)\\b[A-Z]:[\\\\/]Users[\\\\/][^\\\\/\\r\\n\\s]+[\\\\/]\\.unsloth[\\\\/]studio",
    dialect = Rust
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "\\bviewBox=\"[-+0-9.eE]+\\s+[-+0-9.eE]+\\s+([-+0-9.eE]+)\\s+([-+0-9.eE]+)\"",
    dialect = Rust
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Native24,
    "\\bChange Date:\\s+\\d{4}-\\d{2}-\\d{2}\\b",
    dialect = Rust
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Native25, "\\band\\s+a\\s+half\\b", dialect = Rust);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Native26,
    "\\bSpacetimeDB \\d+\\.\\d+\\.\\d+\\b",
    dialect = Rust
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Native27,
    "\\bUri\\.parse\\(\\s*r?['\"]([^'\"]+)['\"]",
    dialect = Rust
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Native28, "(?i)checksums?\\.sha256$", dialect = Rust);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Native29, ".+(\\.[^.\\[\\]]+)$", dialect = Rust);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Native30, "\\s+#*\\s*$", dialect = Rust);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Native31, "[^.!?]*$", dialect = Rust);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 14778usize,
        id: "d52bd3095f8255d2",
        pattern: "\\b(\\d{4})[/\\-.](\\d{1,2})[/\\-.](\\d{1,2})\\b",
        engine: "Rust regex",
        url: "https://github.com/Revolab-Sdn-Bhd/revo-norm/blob/7842f290a19ba3e0f35e8a8de40aad510454604d/revonorm-core/src/normalize.rs#L84",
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
        index: 14825usize,
        id: "a1e01b54892454de",
        pattern: "\\b(\\d{4})-(\\d{1,2})-(\\d{1,2})\\b",
        engine: "Rust regex",
        url: "https://github.com/Revolab-Sdn-Bhd/revo-norm/blob/7842f290a19ba3e0f35e8a8de40aad510454604d/revonorm-core/src/entities.rs#L449",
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
        index: 14610usize,
        id: "3e3f159e49ffa70c",
        pattern: "(?i)\\bbearer\\s+[a-z0-9._~+/=-]{6,}",
        engine: "Rust regex",
        url: "https://github.com/blissito/ghostycode/blob/955b860e146f8f78ad4215a4748b19d8354cde61/crates/tui/src/commands/groups/session/export.rs#L776",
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
        index: 14472usize,
        id: "72890f9e67b41efe",
        pattern: "(?i)\\bbearer\\s+[a-z0-9._~+/=-]{8,}",
        engine: "Rust regex",
        url: "https://github.com/microsoft/agent-governance-toolkit/blob/46463ef8689433817fcc0c582a7881f515d4df15/agent-governance-rust/agentmesh-mcp/src/mcp/redactor.rs#L84",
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
        index: 14708usize,
        id: "ac7e82b78da956c1",
        pattern: "(?i)\\bnext steps?\\b",
        engine: "Rust regex",
        url: "https://github.com/fluree/db/blob/54ab2f7c1b071f02aafdbeb660318f1859617a97/fluree-db-memory/src/audit.rs#L355",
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
        index: 14336usize,
        id: "05dbf69c8731e71f",
        pattern: "(?i)\\btháng\\s+tháng\\s+(\\S+)",
        engine: "Rust regex",
        url: "https://github.com/pnnbao97/sea-g2p/blob/ee2e80b0ac47f1d9403f5c5fd88ecd6265e4e6b1/src/lang/vi/datestime.rs#L127",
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
        index: 14335usize,
        id: "3e1da7e0685b844d",
        pattern: "(?i)\\bngày\\s+ngày\\s+(\\S+)",
        engine: "Rust regex",
        url: "https://github.com/pnnbao97/sea-g2p/blob/ee2e80b0ac47f1d9403f5c5fd88ecd6265e4e6b1/src/lang/vi/datestime.rs#L123",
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
        index: 14589usize,
        id: "5446eab55526e101",
        pattern: "(?i)\\bWHSE\\s*:\\s*([0-9]{2,5})\\b",
        engine: "Rust regex",
        url: "https://github.com/Endle/beanbeaver-core/blob/9e5ec225c24611bb62ad28c8a8ba47ae05da3628/crates/receipt-core/src/merchant_details.rs#L89",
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
        index: 14338usize,
        id: "05558a070150e828",
        pattern: "(?i)\\bhôm\\s+ngày\\s+(\\S+)",
        engine: "Rust regex",
        url: "https://github.com/pnnbao97/sea-g2p/blob/ee2e80b0ac47f1d9403f5c5fd88ecd6265e4e6b1/src/lang/vi/datestime.rs#L137",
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
        index: 14337usize,
        id: "da3897bc52fe00ad",
        pattern: "(?i)\\bnăm\\s+năm\\s+(\\S+)",
        engine: "Rust regex",
        url: "https://github.com/pnnbao97/sea-g2p/blob/ee2e80b0ac47f1d9403f5c5fd88ecd6265e4e6b1/src/lang/vi/datestime.rs#L131",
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
        index: 14333usize,
        id: "3544f778e33e66f8",
        pattern: "(?i)\\blúc\\s*(\\d+)g\\b",
        engine: "Rust regex",
        url: "https://github.com/pnnbao97/sea-g2p/blob/ee2e80b0ac47f1d9403f5c5fd88ecd6265e4e6b1/src/lang/vi/datestime.rs#L92",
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
        index: 14047usize,
        id: "a40d83f642c2cb0d",
        pattern: "(?i)\\bassert(?:ion)?\\b",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/python/uv_cmd.rs#L33",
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
        index: 14057usize,
        id: "4450b63352596ca1",
        pattern: "\\b\\d{4,}\\b",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/system/log_cmd.rs#L22",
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
        index: 14789usize,
        id: "fa70bb6162ba1a3a",
        pattern: "\\b\\d+\\b",
        engine: "Rust regex",
        url: "https://github.com/Revolab-Sdn-Bhd/revo-norm/blob/7842f290a19ba3e0f35e8a8de40aad510454604d/revonorm-core/src/normalize.rs#L108",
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
        index: 14790usize,
        id: "fc3afac83d60439a",
        pattern: "\\b[\\w-]+\\b",
        engine: "Rust regex",
        url: "https://github.com/Revolab-Sdn-Bhd/revo-norm/blob/7842f290a19ba3e0f35e8a8de40aad510454604d/revonorm-core/src/normalize.rs#L109",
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
        index: 14817usize,
        id: "907599067cd8cbc5",
        pattern: "(?i)\\b[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\\.[A-Z|a-z]{2,}\\b",
        engine: "Rust regex",
        url: "https://github.com/Revolab-Sdn-Bhd/revo-norm/blob/7842f290a19ba3e0f35e8a8de40aad510454604d/revonorm-core/src/entities.rs#L109",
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
        index: 7851usize,
        id: "3f156bd926cc5415",
        pattern: "\\b\\d+\\.\\d{3}\\b",
        engine: "Rust regex",
        url: "https://github.com/oxc-project/oxc/blob/d5d3c76cf6ba69c197c3030aa7a18d5bf9f4066c/apps/oxlint/src/tester.rs#L127",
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
        index: 7847usize,
        id: "8ce794df92276d71",
        pattern: "\\b\\d+\\.\\d%",
        engine: "Rust regex",
        url: "https://github.com/oxc-project/oxc/blob/d5d3c76cf6ba69c197c3030aa7a18d5bf9f4066c/apps/oxlint/src/tester.rs#L129",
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
        index: 14122usize,
        id: "81b42a7d27363565",
        pattern: "\\b\\d{4}\\b",
        engine: "Rust regex",
        url: "https://github.com/AppFlowy-IO/AppFlowy/blob/5cf3a365dec0d59f64bad1ee4bb1050471a39b93/frontend/rust-lib/flowy-date/src/event_handler.rs#L13",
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
        index: 14128usize,
        id: "968cd2d8de15490e",
        pattern: "\\b\\d{3}[-\\s]?\\d{2}[-\\s]?\\d{4}\\b",
        engine: "Rust regex",
        url: "https://github.com/memvid/memvid/blob/e6bd9f7b9c38cd8d5370fa0fc936ac1dcd751813/src/pii.rs#L91",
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
        index: 14588usize,
        id: "5723e4d665612ebd",
        pattern: "(?i)\\bST\\s*:\\s*([0-9]{3,4})\\b",
        engine: "Rust regex",
        url: "https://github.com/Endle/beanbeaver-core/blob/9e5ec225c24611bb62ad28c8a8ba47ae05da3628/crates/receipt-core/src/merchant_details.rs#L83",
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
        index: 14101usize,
        id: "64fb4f569abfc993",
        pattern: "(?i)\\b[A-Z]:[\\\\/]Users[\\\\/][^\\\\/\\r\\n\\s]+",
        engine: "Rust regex",
        url: "https://github.com/unslothai/unsloth/blob/e1653bcd1da874466da48ee5360ff60fc10d7973/studio/src-tauri/src/diagnostics/redaction.rs#L166",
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
        index: 14100usize,
        id: "fbcc7b20380cfd06",
        pattern: "(?i)\\b[A-Z]:[\\\\/]Users[\\\\/][^\\\\/\\r\\n\\s]+[\\\\/]\\.unsloth[\\\\/]studio",
        engine: "Rust regex",
        url: "https://github.com/unslothai/unsloth/blob/e1653bcd1da874466da48ee5360ff60fc10d7973/studio/src-tauri/src/diagnostics/redaction.rs#L160",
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
        index: 14601usize,
        id: "fb036335fa618a4c",
        pattern: "\\bviewBox=\"[-+0-9.eE]+\\s+[-+0-9.eE]+\\s+([-+0-9.eE]+)\\s+([-+0-9.eE]+)\"",
        engine: "Rust regex",
        url: "https://github.com/oriclabs/biolang/blob/51bc2129ada607c48e55e7a1a2cefcb6334fc21d/crates/bl-runtime/src/plot/spec.rs#L680",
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
        index: 14288usize,
        id: "e93be29be50c48bf",
        pattern: "\\bChange Date:\\s+\\d{4}-\\d{2}-\\d{2}\\b",
        engine: "Rust regex",
        url: "https://github.com/clockworklabs/SpacetimeDB/blob/9e0d92412ff2248f401a8ad12d535f2b5ac30912/tools/ci/commands/codeowners-check/src/main.rs#L207",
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
        index: 14756usize,
        id: "420df82c2e97175a",
        pattern: "\\band\\s+a\\s+half\\b",
        engine: "Rust regex",
        url: "https://github.com/akmathur1/Kiku-/blob/cd500ae0f50757d97935d37cc0a43f12261dffc6/src/normalize.rs#L553",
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
        index: 14287usize,
        id: "5bc5b6bae841e285",
        pattern: "\\bSpacetimeDB \\d+\\.\\d+\\.\\d+\\b",
        engine: "Rust regex",
        url: "https://github.com/clockworklabs/SpacetimeDB/blob/9e0d92412ff2248f401a8ad12d535f2b5ac30912/tools/ci/commands/codeowners-check/src/main.rs#L199",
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
        index: 14797usize,
        id: "a700429ecd7ba289",
        pattern: "\\bUri\\.parse\\(\\s*r?['\"]([^'\"]+)['\"]",
        engine: "Rust regex",
        url: "https://github.com/jonathanong/no-mistakes/blob/e691b8cfed84cae682b0713e9299157201cc0557/crates/no-mistakes/src/codebase/lang_frontends/dart_http.rs#L38",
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
        index: 1589usize,
        id: "af8e77cce83b2a86",
        pattern: "(?i)checksums?\\.sha256$",
        engine: "Rust regex",
        url: "https://github.com/jdx/mise/blob/1b78447a2850cd245dcf1636ebd699fc09cdc989/src/backend/asset_matcher.rs#L890",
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
        index: 3528usize,
        id: "14be2e2c11d8fa9e",
        pattern: ".+(\\.[^.\\[\\]]+)$",
        engine: "Rust regex",
        url: "https://github.com/web-infra-dev/rspack/blob/19f07b50cccabb05ec3eae47c79fb4d0a6889d11/crates/rspack_plugin_esm_library/src/preserve_modules.rs#L18",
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
        index: 14844usize,
        id: "fd6065e4073c93e7",
        pattern: "\\s+#*\\s*$",
        engine: "Rust regex",
        url: "https://github.com/kawagami/api-server-axum/blob/998c94075871ed5b1d02b8c294ef5ee67f4087fa/backend/src/services/blogs.rs#L68",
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
        index: 14257usize,
        id: "d9e3589e2801e787",
        pattern: "[^.!?]*$",
        engine: "Rust regex",
        url: "https://github.com/warpdotdev/warp/blob/066ec71b736fc3755e29f58f733deadbdac3d1af/crates/ai/src/skills/parse_skill.rs#L21",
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
    fn setup_native_d52bd3095f8255d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D52BD3095F8255D2,
        GROUP_NAME,
        "count_rust_b_d_4_d_d52bd3095f8255d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d52bd3095f8255d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d52bd3095f8255d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d52bd3095f8255d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d52bd3095f8255d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d52bd3095f8255d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d52bd3095f8255d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d52bd3095f8255d2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d52bd3095f8255d2)]
    #[bench::space_run(args = (8usize), setup = setup_native_d52bd3095f8255d2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d52bd3095f8255d2)]
    #[bench::alternating(args = (10usize), setup = setup_native_d52bd3095f8255d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d52bd3095f8255d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d52bd3095f8255d2)]
    fn native_d52bd3095f8255d2(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d52bd3095f8255d2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d52bd3095f8255d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D52BD3095F8255D2,
        GROUP_NAME,
        "count_rust_b_d_4_d_d52bd3095f8255d2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d52bd3095f8255d2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d52bd3095f8255d2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d52bd3095f8255d2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d52bd3095f8255d2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d52bd3095f8255d2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d52bd3095f8255d2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d52bd3095f8255d2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d52bd3095f8255d2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d52bd3095f8255d2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d52bd3095f8255d2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d52bd3095f8255d2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d52bd3095f8255d2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d52bd3095f8255d2)]
    fn reference_d52bd3095f8255d2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d52bd3095f8255d2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a1e01b54892454de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A1E01B54892454DE,
        GROUP_NAME,
        "count_rust_b_d_4_d_a1e01b54892454de"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a1e01b54892454de)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a1e01b54892454de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a1e01b54892454de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a1e01b54892454de)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a1e01b54892454de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a1e01b54892454de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a1e01b54892454de)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a1e01b54892454de)]
    #[bench::space_run(args = (8usize), setup = setup_native_a1e01b54892454de)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a1e01b54892454de)]
    #[bench::alternating(args = (10usize), setup = setup_native_a1e01b54892454de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a1e01b54892454de)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a1e01b54892454de)]
    fn native_a1e01b54892454de(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a1e01b54892454de"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a1e01b54892454de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A1E01B54892454DE,
        GROUP_NAME,
        "count_rust_b_d_4_d_a1e01b54892454de"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a1e01b54892454de)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a1e01b54892454de)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a1e01b54892454de)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a1e01b54892454de)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a1e01b54892454de)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a1e01b54892454de)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a1e01b54892454de)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a1e01b54892454de)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a1e01b54892454de)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a1e01b54892454de)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a1e01b54892454de)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a1e01b54892454de)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a1e01b54892454de)]
    fn reference_a1e01b54892454de(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a1e01b54892454de"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3e3f159e49ffa70c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3E3F159E49FFA70C,
        GROUP_NAME,
        "count_rust_i_bbearer_s_a_3e3f159e49ffa70c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3e3f159e49ffa70c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3e3f159e49ffa70c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3e3f159e49ffa70c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3e3f159e49ffa70c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3e3f159e49ffa70c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3e3f159e49ffa70c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3e3f159e49ffa70c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3e3f159e49ffa70c)]
    #[bench::space_run(args = (8usize), setup = setup_native_3e3f159e49ffa70c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3e3f159e49ffa70c)]
    #[bench::alternating(args = (10usize), setup = setup_native_3e3f159e49ffa70c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3e3f159e49ffa70c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3e3f159e49ffa70c)]
    fn native_3e3f159e49ffa70c(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3e3f159e49ffa70c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3e3f159e49ffa70c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3E3F159E49FFA70C,
        GROUP_NAME,
        "count_rust_i_bbearer_s_a_3e3f159e49ffa70c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3e3f159e49ffa70c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3e3f159e49ffa70c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3e3f159e49ffa70c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3e3f159e49ffa70c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3e3f159e49ffa70c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3e3f159e49ffa70c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3e3f159e49ffa70c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3e3f159e49ffa70c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3e3f159e49ffa70c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3e3f159e49ffa70c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3e3f159e49ffa70c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3e3f159e49ffa70c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3e3f159e49ffa70c)]
    fn reference_3e3f159e49ffa70c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3e3f159e49ffa70c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_72890f9e67b41efe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_72890F9E67B41EFE,
        GROUP_NAME,
        "count_rust_i_bbearer_s_a_72890f9e67b41efe"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_72890f9e67b41efe)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_72890f9e67b41efe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_72890f9e67b41efe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_72890f9e67b41efe)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_72890f9e67b41efe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_72890f9e67b41efe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_72890f9e67b41efe)]
    #[bench::zero_run(args = (7usize), setup = setup_native_72890f9e67b41efe)]
    #[bench::space_run(args = (8usize), setup = setup_native_72890f9e67b41efe)]
    #[bench::newline_run(args = (9usize), setup = setup_native_72890f9e67b41efe)]
    #[bench::alternating(args = (10usize), setup = setup_native_72890f9e67b41efe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_72890f9e67b41efe)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_72890f9e67b41efe)]
    fn native_72890f9e67b41efe(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_72890f9e67b41efe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_72890f9e67b41efe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_72890F9E67B41EFE,
        GROUP_NAME,
        "count_rust_i_bbearer_s_a_72890f9e67b41efe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_72890f9e67b41efe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_72890f9e67b41efe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_72890f9e67b41efe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_72890f9e67b41efe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_72890f9e67b41efe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_72890f9e67b41efe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_72890f9e67b41efe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_72890f9e67b41efe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_72890f9e67b41efe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_72890f9e67b41efe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_72890f9e67b41efe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_72890f9e67b41efe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_72890f9e67b41efe)]
    fn reference_72890f9e67b41efe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_72890f9e67b41efe"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ac7e82b78da956c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AC7E82B78DA956C1,
        GROUP_NAME,
        "count_rust_i_bnext_steps_b_ac7e82b78da956c1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ac7e82b78da956c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ac7e82b78da956c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ac7e82b78da956c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ac7e82b78da956c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ac7e82b78da956c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ac7e82b78da956c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ac7e82b78da956c1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ac7e82b78da956c1)]
    #[bench::space_run(args = (8usize), setup = setup_native_ac7e82b78da956c1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ac7e82b78da956c1)]
    #[bench::alternating(args = (10usize), setup = setup_native_ac7e82b78da956c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ac7e82b78da956c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ac7e82b78da956c1)]
    fn native_ac7e82b78da956c1(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ac7e82b78da956c1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ac7e82b78da956c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AC7E82B78DA956C1,
        GROUP_NAME,
        "count_rust_i_bnext_steps_b_ac7e82b78da956c1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ac7e82b78da956c1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ac7e82b78da956c1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ac7e82b78da956c1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ac7e82b78da956c1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ac7e82b78da956c1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ac7e82b78da956c1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ac7e82b78da956c1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ac7e82b78da956c1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ac7e82b78da956c1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ac7e82b78da956c1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ac7e82b78da956c1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ac7e82b78da956c1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ac7e82b78da956c1)]
    fn reference_ac7e82b78da956c1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ac7e82b78da956c1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_05dbf69c8731e71f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_05DBF69C8731E71F,
        GROUP_NAME,
        "count_rust_i_bth_ng_s_05dbf69c8731e71f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_05dbf69c8731e71f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_05dbf69c8731e71f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_05dbf69c8731e71f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_05dbf69c8731e71f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_05dbf69c8731e71f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_05dbf69c8731e71f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_05dbf69c8731e71f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_05dbf69c8731e71f)]
    #[bench::space_run(args = (8usize), setup = setup_native_05dbf69c8731e71f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_05dbf69c8731e71f)]
    #[bench::alternating(args = (10usize), setup = setup_native_05dbf69c8731e71f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_05dbf69c8731e71f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_05dbf69c8731e71f)]
    fn native_05dbf69c8731e71f(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_05dbf69c8731e71f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_05dbf69c8731e71f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_05DBF69C8731E71F,
        GROUP_NAME,
        "count_rust_i_bth_ng_s_05dbf69c8731e71f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_05dbf69c8731e71f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_05dbf69c8731e71f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_05dbf69c8731e71f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_05dbf69c8731e71f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_05dbf69c8731e71f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_05dbf69c8731e71f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_05dbf69c8731e71f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_05dbf69c8731e71f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_05dbf69c8731e71f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_05dbf69c8731e71f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_05dbf69c8731e71f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_05dbf69c8731e71f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_05dbf69c8731e71f)]
    fn reference_05dbf69c8731e71f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_05dbf69c8731e71f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3e1da7e0685b844d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3E1DA7E0685B844D,
        GROUP_NAME,
        "count_rust_i_bng_y_s_3e1da7e0685b844d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3e1da7e0685b844d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3e1da7e0685b844d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3e1da7e0685b844d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3e1da7e0685b844d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3e1da7e0685b844d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3e1da7e0685b844d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3e1da7e0685b844d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3e1da7e0685b844d)]
    #[bench::space_run(args = (8usize), setup = setup_native_3e1da7e0685b844d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3e1da7e0685b844d)]
    #[bench::alternating(args = (10usize), setup = setup_native_3e1da7e0685b844d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3e1da7e0685b844d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3e1da7e0685b844d)]
    fn native_3e1da7e0685b844d(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3e1da7e0685b844d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3e1da7e0685b844d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3E1DA7E0685B844D,
        GROUP_NAME,
        "count_rust_i_bng_y_s_3e1da7e0685b844d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3e1da7e0685b844d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3e1da7e0685b844d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3e1da7e0685b844d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3e1da7e0685b844d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3e1da7e0685b844d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3e1da7e0685b844d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3e1da7e0685b844d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3e1da7e0685b844d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3e1da7e0685b844d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3e1da7e0685b844d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3e1da7e0685b844d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3e1da7e0685b844d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3e1da7e0685b844d)]
    fn reference_3e1da7e0685b844d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3e1da7e0685b844d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5446eab55526e101(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5446EAB55526E101,
        GROUP_NAME,
        "count_rust_i_bwhse_s_s_5446eab55526e101"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5446eab55526e101)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5446eab55526e101)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5446eab55526e101)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5446eab55526e101)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5446eab55526e101)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5446eab55526e101)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5446eab55526e101)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5446eab55526e101)]
    #[bench::space_run(args = (8usize), setup = setup_native_5446eab55526e101)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5446eab55526e101)]
    #[bench::alternating(args = (10usize), setup = setup_native_5446eab55526e101)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5446eab55526e101)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5446eab55526e101)]
    fn native_5446eab55526e101(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5446eab55526e101"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5446eab55526e101(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5446EAB55526E101,
        GROUP_NAME,
        "count_rust_i_bwhse_s_s_5446eab55526e101"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5446eab55526e101)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5446eab55526e101)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5446eab55526e101)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5446eab55526e101)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5446eab55526e101)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5446eab55526e101)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5446eab55526e101)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5446eab55526e101)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5446eab55526e101)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5446eab55526e101)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5446eab55526e101)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5446eab55526e101)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5446eab55526e101)]
    fn reference_5446eab55526e101(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5446eab55526e101"
        );
        std::hint::black_box(result)
    }
    fn setup_native_05558a070150e828(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_05558A070150E828,
        GROUP_NAME,
        "count_rust_i_bh_m_s_05558a070150e828"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_05558a070150e828)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_05558a070150e828)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_05558a070150e828)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_05558a070150e828)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_05558a070150e828)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_05558a070150e828)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_05558a070150e828)]
    #[bench::zero_run(args = (7usize), setup = setup_native_05558a070150e828)]
    #[bench::space_run(args = (8usize), setup = setup_native_05558a070150e828)]
    #[bench::newline_run(args = (9usize), setup = setup_native_05558a070150e828)]
    #[bench::alternating(args = (10usize), setup = setup_native_05558a070150e828)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_05558a070150e828)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_05558a070150e828)]
    fn native_05558a070150e828(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_05558a070150e828"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_05558a070150e828(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_05558A070150E828,
        GROUP_NAME,
        "count_rust_i_bh_m_s_05558a070150e828"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_05558a070150e828)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_05558a070150e828)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_05558a070150e828)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_05558a070150e828)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_05558a070150e828)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_05558a070150e828)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_05558a070150e828)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_05558a070150e828)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_05558a070150e828)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_05558a070150e828)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_05558a070150e828)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_05558a070150e828)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_05558a070150e828)]
    fn reference_05558a070150e828(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_05558a070150e828"
        );
        std::hint::black_box(result)
    }
    fn setup_native_da3897bc52fe00ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DA3897BC52FE00AD,
        GROUP_NAME,
        "count_rust_i_bn_m_s_da3897bc52fe00ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_da3897bc52fe00ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_da3897bc52fe00ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_da3897bc52fe00ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_da3897bc52fe00ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_da3897bc52fe00ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_da3897bc52fe00ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_da3897bc52fe00ad)]
    #[bench::zero_run(args = (7usize), setup = setup_native_da3897bc52fe00ad)]
    #[bench::space_run(args = (8usize), setup = setup_native_da3897bc52fe00ad)]
    #[bench::newline_run(args = (9usize), setup = setup_native_da3897bc52fe00ad)]
    #[bench::alternating(args = (10usize), setup = setup_native_da3897bc52fe00ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_da3897bc52fe00ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_da3897bc52fe00ad)]
    fn native_da3897bc52fe00ad(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_da3897bc52fe00ad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_da3897bc52fe00ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DA3897BC52FE00AD,
        GROUP_NAME,
        "count_rust_i_bn_m_s_da3897bc52fe00ad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_da3897bc52fe00ad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_da3897bc52fe00ad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_da3897bc52fe00ad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_da3897bc52fe00ad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_da3897bc52fe00ad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_da3897bc52fe00ad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_da3897bc52fe00ad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_da3897bc52fe00ad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_da3897bc52fe00ad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_da3897bc52fe00ad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_da3897bc52fe00ad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_da3897bc52fe00ad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_da3897bc52fe00ad)]
    fn reference_da3897bc52fe00ad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_da3897bc52fe00ad"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3544f778e33e66f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3544F778E33E66F8,
        GROUP_NAME,
        "count_rust_i_bl_c_s_3544f778e33e66f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3544f778e33e66f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3544f778e33e66f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3544f778e33e66f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3544f778e33e66f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3544f778e33e66f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3544f778e33e66f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3544f778e33e66f8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3544f778e33e66f8)]
    #[bench::space_run(args = (8usize), setup = setup_native_3544f778e33e66f8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3544f778e33e66f8)]
    #[bench::alternating(args = (10usize), setup = setup_native_3544f778e33e66f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3544f778e33e66f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3544f778e33e66f8)]
    fn native_3544f778e33e66f8(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3544f778e33e66f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3544f778e33e66f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3544F778E33E66F8,
        GROUP_NAME,
        "count_rust_i_bl_c_s_3544f778e33e66f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3544f778e33e66f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3544f778e33e66f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3544f778e33e66f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3544f778e33e66f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3544f778e33e66f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3544f778e33e66f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3544f778e33e66f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3544f778e33e66f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3544f778e33e66f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3544f778e33e66f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3544f778e33e66f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3544f778e33e66f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3544f778e33e66f8)]
    fn reference_3544f778e33e66f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3544f778e33e66f8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a40d83f642c2cb0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A40D83F642C2CB0D,
        GROUP_NAME,
        "count_rust_i_bassert_ion_b_a40d83f642c2cb0d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a40d83f642c2cb0d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a40d83f642c2cb0d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a40d83f642c2cb0d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a40d83f642c2cb0d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a40d83f642c2cb0d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a40d83f642c2cb0d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a40d83f642c2cb0d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a40d83f642c2cb0d)]
    #[bench::space_run(args = (8usize), setup = setup_native_a40d83f642c2cb0d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a40d83f642c2cb0d)]
    #[bench::alternating(args = (10usize), setup = setup_native_a40d83f642c2cb0d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a40d83f642c2cb0d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a40d83f642c2cb0d)]
    fn native_a40d83f642c2cb0d(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a40d83f642c2cb0d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a40d83f642c2cb0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A40D83F642C2CB0D,
        GROUP_NAME,
        "count_rust_i_bassert_ion_b_a40d83f642c2cb0d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a40d83f642c2cb0d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a40d83f642c2cb0d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a40d83f642c2cb0d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a40d83f642c2cb0d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a40d83f642c2cb0d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a40d83f642c2cb0d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a40d83f642c2cb0d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a40d83f642c2cb0d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a40d83f642c2cb0d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a40d83f642c2cb0d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a40d83f642c2cb0d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a40d83f642c2cb0d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a40d83f642c2cb0d)]
    fn reference_a40d83f642c2cb0d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a40d83f642c2cb0d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4450b63352596ca1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4450B63352596CA1,
        GROUP_NAME,
        "count_rust_b_d_4_b_4450b63352596ca1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4450b63352596ca1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4450b63352596ca1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4450b63352596ca1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4450b63352596ca1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4450b63352596ca1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4450b63352596ca1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4450b63352596ca1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4450b63352596ca1)]
    #[bench::space_run(args = (8usize), setup = setup_native_4450b63352596ca1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4450b63352596ca1)]
    #[bench::alternating(args = (10usize), setup = setup_native_4450b63352596ca1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4450b63352596ca1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4450b63352596ca1)]
    fn native_4450b63352596ca1(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4450b63352596ca1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4450b63352596ca1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4450B63352596CA1,
        GROUP_NAME,
        "count_rust_b_d_4_b_4450b63352596ca1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4450b63352596ca1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4450b63352596ca1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4450b63352596ca1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4450b63352596ca1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4450b63352596ca1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4450b63352596ca1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4450b63352596ca1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4450b63352596ca1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4450b63352596ca1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4450b63352596ca1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4450b63352596ca1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4450b63352596ca1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4450b63352596ca1)]
    fn reference_4450b63352596ca1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4450b63352596ca1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fa70bb6162ba1a3a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FA70BB6162BA1A3A,
        GROUP_NAME,
        "count_rust_b_d_b_fa70bb6162ba1a3a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fa70bb6162ba1a3a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fa70bb6162ba1a3a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fa70bb6162ba1a3a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fa70bb6162ba1a3a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fa70bb6162ba1a3a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fa70bb6162ba1a3a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fa70bb6162ba1a3a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fa70bb6162ba1a3a)]
    #[bench::space_run(args = (8usize), setup = setup_native_fa70bb6162ba1a3a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fa70bb6162ba1a3a)]
    #[bench::alternating(args = (10usize), setup = setup_native_fa70bb6162ba1a3a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fa70bb6162ba1a3a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fa70bb6162ba1a3a)]
    fn native_fa70bb6162ba1a3a(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fa70bb6162ba1a3a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa70bb6162ba1a3a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA70BB6162BA1A3A,
        GROUP_NAME,
        "count_rust_b_d_b_fa70bb6162ba1a3a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa70bb6162ba1a3a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa70bb6162ba1a3a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa70bb6162ba1a3a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa70bb6162ba1a3a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa70bb6162ba1a3a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa70bb6162ba1a3a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa70bb6162ba1a3a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa70bb6162ba1a3a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa70bb6162ba1a3a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa70bb6162ba1a3a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa70bb6162ba1a3a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa70bb6162ba1a3a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa70bb6162ba1a3a)]
    fn reference_fa70bb6162ba1a3a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa70bb6162ba1a3a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fc3afac83d60439a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FC3AFAC83D60439A,
        GROUP_NAME,
        "count_rust_b_w_b_fc3afac83d60439a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fc3afac83d60439a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fc3afac83d60439a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fc3afac83d60439a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fc3afac83d60439a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fc3afac83d60439a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fc3afac83d60439a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fc3afac83d60439a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fc3afac83d60439a)]
    #[bench::space_run(args = (8usize), setup = setup_native_fc3afac83d60439a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fc3afac83d60439a)]
    #[bench::alternating(args = (10usize), setup = setup_native_fc3afac83d60439a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fc3afac83d60439a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fc3afac83d60439a)]
    fn native_fc3afac83d60439a(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fc3afac83d60439a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fc3afac83d60439a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FC3AFAC83D60439A,
        GROUP_NAME,
        "count_rust_b_w_b_fc3afac83d60439a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fc3afac83d60439a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fc3afac83d60439a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fc3afac83d60439a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fc3afac83d60439a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fc3afac83d60439a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fc3afac83d60439a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fc3afac83d60439a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fc3afac83d60439a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fc3afac83d60439a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fc3afac83d60439a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fc3afac83d60439a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fc3afac83d60439a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fc3afac83d60439a)]
    fn reference_fc3afac83d60439a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fc3afac83d60439a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_907599067cd8cbc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_907599067CD8CBC5,
        GROUP_NAME,
        "count_rust_i_b_a_za_907599067cd8cbc5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_907599067cd8cbc5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_907599067cd8cbc5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_907599067cd8cbc5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_907599067cd8cbc5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_907599067cd8cbc5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_907599067cd8cbc5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_907599067cd8cbc5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_907599067cd8cbc5)]
    #[bench::space_run(args = (8usize), setup = setup_native_907599067cd8cbc5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_907599067cd8cbc5)]
    #[bench::alternating(args = (10usize), setup = setup_native_907599067cd8cbc5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_907599067cd8cbc5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_907599067cd8cbc5)]
    fn native_907599067cd8cbc5(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_907599067cd8cbc5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_907599067cd8cbc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_907599067CD8CBC5,
        GROUP_NAME,
        "count_rust_i_b_a_za_907599067cd8cbc5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_907599067cd8cbc5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_907599067cd8cbc5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_907599067cd8cbc5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_907599067cd8cbc5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_907599067cd8cbc5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_907599067cd8cbc5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_907599067cd8cbc5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_907599067cd8cbc5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_907599067cd8cbc5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_907599067cd8cbc5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_907599067cd8cbc5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_907599067cd8cbc5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_907599067cd8cbc5)]
    fn reference_907599067cd8cbc5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_907599067cd8cbc5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3f156bd926cc5415(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3F156BD926CC5415,
        GROUP_NAME,
        "count_rust_b_d_d_3_3f156bd926cc5415"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3f156bd926cc5415)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3f156bd926cc5415)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3f156bd926cc5415)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3f156bd926cc5415)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3f156bd926cc5415)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3f156bd926cc5415)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3f156bd926cc5415)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3f156bd926cc5415)]
    #[bench::space_run(args = (8usize), setup = setup_native_3f156bd926cc5415)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3f156bd926cc5415)]
    #[bench::alternating(args = (10usize), setup = setup_native_3f156bd926cc5415)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3f156bd926cc5415)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3f156bd926cc5415)]
    fn native_3f156bd926cc5415(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3f156bd926cc5415"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3f156bd926cc5415(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3F156BD926CC5415,
        GROUP_NAME,
        "count_rust_b_d_d_3_3f156bd926cc5415"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3f156bd926cc5415)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3f156bd926cc5415)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3f156bd926cc5415)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3f156bd926cc5415)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3f156bd926cc5415)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3f156bd926cc5415)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3f156bd926cc5415)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3f156bd926cc5415)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3f156bd926cc5415)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3f156bd926cc5415)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3f156bd926cc5415)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3f156bd926cc5415)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3f156bd926cc5415)]
    fn reference_3f156bd926cc5415(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3f156bd926cc5415"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8ce794df92276d71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8CE794DF92276D71,
        GROUP_NAME,
        "count_rust_b_d_d_8ce794df92276d71"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8ce794df92276d71)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8ce794df92276d71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8ce794df92276d71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8ce794df92276d71)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8ce794df92276d71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8ce794df92276d71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8ce794df92276d71)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8ce794df92276d71)]
    #[bench::space_run(args = (8usize), setup = setup_native_8ce794df92276d71)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8ce794df92276d71)]
    #[bench::alternating(args = (10usize), setup = setup_native_8ce794df92276d71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8ce794df92276d71)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8ce794df92276d71)]
    fn native_8ce794df92276d71(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8ce794df92276d71"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8ce794df92276d71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8CE794DF92276D71,
        GROUP_NAME,
        "count_rust_b_d_d_8ce794df92276d71"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8ce794df92276d71)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8ce794df92276d71)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8ce794df92276d71)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8ce794df92276d71)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8ce794df92276d71)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8ce794df92276d71)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8ce794df92276d71)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8ce794df92276d71)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8ce794df92276d71)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8ce794df92276d71)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8ce794df92276d71)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8ce794df92276d71)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8ce794df92276d71)]
    fn reference_8ce794df92276d71(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8ce794df92276d71"
        );
        std::hint::black_box(result)
    }
    fn setup_native_81b42a7d27363565(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_81B42A7D27363565,
        GROUP_NAME,
        "count_rust_b_d_4_b_81b42a7d27363565"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_81b42a7d27363565)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_81b42a7d27363565)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_81b42a7d27363565)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_81b42a7d27363565)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_81b42a7d27363565)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_81b42a7d27363565)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_81b42a7d27363565)]
    #[bench::zero_run(args = (7usize), setup = setup_native_81b42a7d27363565)]
    #[bench::space_run(args = (8usize), setup = setup_native_81b42a7d27363565)]
    #[bench::newline_run(args = (9usize), setup = setup_native_81b42a7d27363565)]
    #[bench::alternating(args = (10usize), setup = setup_native_81b42a7d27363565)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_81b42a7d27363565)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_81b42a7d27363565)]
    fn native_81b42a7d27363565(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_81b42a7d27363565"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_81b42a7d27363565(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_81B42A7D27363565,
        GROUP_NAME,
        "count_rust_b_d_4_b_81b42a7d27363565"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_81b42a7d27363565)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_81b42a7d27363565)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_81b42a7d27363565)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_81b42a7d27363565)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_81b42a7d27363565)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_81b42a7d27363565)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_81b42a7d27363565)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_81b42a7d27363565)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_81b42a7d27363565)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_81b42a7d27363565)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_81b42a7d27363565)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_81b42a7d27363565)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_81b42a7d27363565)]
    fn reference_81b42a7d27363565(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_81b42a7d27363565"
        );
        std::hint::black_box(result)
    }
    fn setup_native_968cd2d8de15490e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_968CD2D8DE15490E,
        GROUP_NAME,
        "count_rust_b_d_3_s_968cd2d8de15490e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_968cd2d8de15490e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_968cd2d8de15490e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_968cd2d8de15490e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_968cd2d8de15490e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_968cd2d8de15490e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_968cd2d8de15490e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_968cd2d8de15490e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_968cd2d8de15490e)]
    #[bench::space_run(args = (8usize), setup = setup_native_968cd2d8de15490e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_968cd2d8de15490e)]
    #[bench::alternating(args = (10usize), setup = setup_native_968cd2d8de15490e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_968cd2d8de15490e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_968cd2d8de15490e)]
    fn native_968cd2d8de15490e(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_968cd2d8de15490e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_968cd2d8de15490e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_968CD2D8DE15490E,
        GROUP_NAME,
        "count_rust_b_d_3_s_968cd2d8de15490e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_968cd2d8de15490e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_968cd2d8de15490e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_968cd2d8de15490e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_968cd2d8de15490e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_968cd2d8de15490e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_968cd2d8de15490e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_968cd2d8de15490e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_968cd2d8de15490e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_968cd2d8de15490e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_968cd2d8de15490e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_968cd2d8de15490e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_968cd2d8de15490e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_968cd2d8de15490e)]
    fn reference_968cd2d8de15490e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_968cd2d8de15490e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5723e4d665612ebd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5723E4D665612EBD,
        GROUP_NAME,
        "count_rust_i_bst_s_s_5723e4d665612ebd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5723e4d665612ebd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5723e4d665612ebd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5723e4d665612ebd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5723e4d665612ebd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5723e4d665612ebd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5723e4d665612ebd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5723e4d665612ebd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5723e4d665612ebd)]
    #[bench::space_run(args = (8usize), setup = setup_native_5723e4d665612ebd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5723e4d665612ebd)]
    #[bench::alternating(args = (10usize), setup = setup_native_5723e4d665612ebd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5723e4d665612ebd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5723e4d665612ebd)]
    fn native_5723e4d665612ebd(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5723e4d665612ebd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5723e4d665612ebd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5723E4D665612EBD,
        GROUP_NAME,
        "count_rust_i_bst_s_s_5723e4d665612ebd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5723e4d665612ebd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5723e4d665612ebd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5723e4d665612ebd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5723e4d665612ebd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5723e4d665612ebd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5723e4d665612ebd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5723e4d665612ebd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5723e4d665612ebd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5723e4d665612ebd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5723e4d665612ebd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5723e4d665612ebd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5723e4d665612ebd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5723e4d665612ebd)]
    fn reference_5723e4d665612ebd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5723e4d665612ebd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_64fb4f569abfc993(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_64FB4F569ABFC993,
        GROUP_NAME,
        "count_rust_i_b_a_z_64fb4f569abfc993"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_64fb4f569abfc993)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_64fb4f569abfc993)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_64fb4f569abfc993)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_64fb4f569abfc993)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_64fb4f569abfc993)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_64fb4f569abfc993)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_64fb4f569abfc993)]
    #[bench::zero_run(args = (7usize), setup = setup_native_64fb4f569abfc993)]
    #[bench::space_run(args = (8usize), setup = setup_native_64fb4f569abfc993)]
    #[bench::newline_run(args = (9usize), setup = setup_native_64fb4f569abfc993)]
    #[bench::alternating(args = (10usize), setup = setup_native_64fb4f569abfc993)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_64fb4f569abfc993)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_64fb4f569abfc993)]
    fn native_64fb4f569abfc993(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_64fb4f569abfc993"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_64fb4f569abfc993(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_64FB4F569ABFC993,
        GROUP_NAME,
        "count_rust_i_b_a_z_64fb4f569abfc993"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_64fb4f569abfc993)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_64fb4f569abfc993)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_64fb4f569abfc993)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_64fb4f569abfc993)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_64fb4f569abfc993)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_64fb4f569abfc993)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_64fb4f569abfc993)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_64fb4f569abfc993)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_64fb4f569abfc993)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_64fb4f569abfc993)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_64fb4f569abfc993)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_64fb4f569abfc993)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_64fb4f569abfc993)]
    fn reference_64fb4f569abfc993(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_64fb4f569abfc993"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fbcc7b20380cfd06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FBCC7B20380CFD06,
        GROUP_NAME,
        "count_rust_i_b_a_z_fbcc7b20380cfd06"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fbcc7b20380cfd06)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fbcc7b20380cfd06)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fbcc7b20380cfd06)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fbcc7b20380cfd06)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fbcc7b20380cfd06)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fbcc7b20380cfd06)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fbcc7b20380cfd06)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fbcc7b20380cfd06)]
    #[bench::space_run(args = (8usize), setup = setup_native_fbcc7b20380cfd06)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fbcc7b20380cfd06)]
    #[bench::alternating(args = (10usize), setup = setup_native_fbcc7b20380cfd06)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fbcc7b20380cfd06)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fbcc7b20380cfd06)]
    fn native_fbcc7b20380cfd06(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fbcc7b20380cfd06"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fbcc7b20380cfd06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FBCC7B20380CFD06,
        GROUP_NAME,
        "count_rust_i_b_a_z_fbcc7b20380cfd06"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fbcc7b20380cfd06)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fbcc7b20380cfd06)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fbcc7b20380cfd06)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fbcc7b20380cfd06)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fbcc7b20380cfd06)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fbcc7b20380cfd06)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fbcc7b20380cfd06)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fbcc7b20380cfd06)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fbcc7b20380cfd06)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fbcc7b20380cfd06)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fbcc7b20380cfd06)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fbcc7b20380cfd06)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fbcc7b20380cfd06)]
    fn reference_fbcc7b20380cfd06(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fbcc7b20380cfd06"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fb036335fa618a4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FB036335FA618A4C,
        GROUP_NAME,
        "count_rust_bviewbox_0_9_ee_fb036335fa618a4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fb036335fa618a4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fb036335fa618a4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fb036335fa618a4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fb036335fa618a4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fb036335fa618a4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fb036335fa618a4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fb036335fa618a4c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fb036335fa618a4c)]
    #[bench::space_run(args = (8usize), setup = setup_native_fb036335fa618a4c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fb036335fa618a4c)]
    #[bench::alternating(args = (10usize), setup = setup_native_fb036335fa618a4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fb036335fa618a4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fb036335fa618a4c)]
    fn native_fb036335fa618a4c(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fb036335fa618a4c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fb036335fa618a4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FB036335FA618A4C,
        GROUP_NAME,
        "count_rust_bviewbox_0_9_ee_fb036335fa618a4c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fb036335fa618a4c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fb036335fa618a4c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fb036335fa618a4c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fb036335fa618a4c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fb036335fa618a4c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fb036335fa618a4c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fb036335fa618a4c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fb036335fa618a4c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fb036335fa618a4c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fb036335fa618a4c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fb036335fa618a4c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fb036335fa618a4c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fb036335fa618a4c)]
    fn reference_fb036335fa618a4c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fb036335fa618a4c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e93be29be50c48bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E93BE29BE50C48BF,
        GROUP_NAME,
        "count_rust_bchange_date_s_d_e93be29be50c48bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e93be29be50c48bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e93be29be50c48bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e93be29be50c48bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e93be29be50c48bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e93be29be50c48bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e93be29be50c48bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e93be29be50c48bf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e93be29be50c48bf)]
    #[bench::space_run(args = (8usize), setup = setup_native_e93be29be50c48bf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e93be29be50c48bf)]
    #[bench::alternating(args = (10usize), setup = setup_native_e93be29be50c48bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e93be29be50c48bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e93be29be50c48bf)]
    fn native_e93be29be50c48bf(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e93be29be50c48bf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e93be29be50c48bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E93BE29BE50C48BF,
        GROUP_NAME,
        "count_rust_bchange_date_s_d_e93be29be50c48bf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e93be29be50c48bf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e93be29be50c48bf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e93be29be50c48bf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e93be29be50c48bf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e93be29be50c48bf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e93be29be50c48bf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e93be29be50c48bf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e93be29be50c48bf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e93be29be50c48bf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e93be29be50c48bf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e93be29be50c48bf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e93be29be50c48bf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e93be29be50c48bf)]
    fn reference_e93be29be50c48bf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e93be29be50c48bf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_420df82c2e97175a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_420DF82C2E97175A,
        GROUP_NAME,
        "count_rust_band_s_a_s_420df82c2e97175a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_420df82c2e97175a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_420df82c2e97175a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_420df82c2e97175a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_420df82c2e97175a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_420df82c2e97175a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_420df82c2e97175a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_420df82c2e97175a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_420df82c2e97175a)]
    #[bench::space_run(args = (8usize), setup = setup_native_420df82c2e97175a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_420df82c2e97175a)]
    #[bench::alternating(args = (10usize), setup = setup_native_420df82c2e97175a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_420df82c2e97175a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_420df82c2e97175a)]
    fn native_420df82c2e97175a(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_420df82c2e97175a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_420df82c2e97175a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_420DF82C2E97175A,
        GROUP_NAME,
        "count_rust_band_s_a_s_420df82c2e97175a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_420df82c2e97175a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_420df82c2e97175a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_420df82c2e97175a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_420df82c2e97175a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_420df82c2e97175a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_420df82c2e97175a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_420df82c2e97175a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_420df82c2e97175a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_420df82c2e97175a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_420df82c2e97175a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_420df82c2e97175a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_420df82c2e97175a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_420df82c2e97175a)]
    fn reference_420df82c2e97175a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_420df82c2e97175a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5bc5b6bae841e285(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5BC5B6BAE841E285,
        GROUP_NAME,
        "count_rust_bspacetimedb_d_d_d_5bc5b6bae841e285"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5bc5b6bae841e285)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5bc5b6bae841e285)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5bc5b6bae841e285)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5bc5b6bae841e285)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5bc5b6bae841e285)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5bc5b6bae841e285)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5bc5b6bae841e285)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5bc5b6bae841e285)]
    #[bench::space_run(args = (8usize), setup = setup_native_5bc5b6bae841e285)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5bc5b6bae841e285)]
    #[bench::alternating(args = (10usize), setup = setup_native_5bc5b6bae841e285)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5bc5b6bae841e285)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5bc5b6bae841e285)]
    fn native_5bc5b6bae841e285(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5bc5b6bae841e285"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5bc5b6bae841e285(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5BC5B6BAE841E285,
        GROUP_NAME,
        "count_rust_bspacetimedb_d_d_d_5bc5b6bae841e285"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5bc5b6bae841e285)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5bc5b6bae841e285)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5bc5b6bae841e285)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5bc5b6bae841e285)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5bc5b6bae841e285)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5bc5b6bae841e285)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5bc5b6bae841e285)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5bc5b6bae841e285)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5bc5b6bae841e285)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5bc5b6bae841e285)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5bc5b6bae841e285)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5bc5b6bae841e285)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5bc5b6bae841e285)]
    fn reference_5bc5b6bae841e285(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5bc5b6bae841e285"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a700429ecd7ba289(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A700429ECD7BA289,
        GROUP_NAME,
        "count_rust_buri_parse_s_r_a700429ecd7ba289"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a700429ecd7ba289)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a700429ecd7ba289)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a700429ecd7ba289)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a700429ecd7ba289)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a700429ecd7ba289)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a700429ecd7ba289)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a700429ecd7ba289)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a700429ecd7ba289)]
    #[bench::space_run(args = (8usize), setup = setup_native_a700429ecd7ba289)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a700429ecd7ba289)]
    #[bench::alternating(args = (10usize), setup = setup_native_a700429ecd7ba289)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a700429ecd7ba289)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a700429ecd7ba289)]
    fn native_a700429ecd7ba289(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a700429ecd7ba289"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a700429ecd7ba289(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A700429ECD7BA289,
        GROUP_NAME,
        "count_rust_buri_parse_s_r_a700429ecd7ba289"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a700429ecd7ba289)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a700429ecd7ba289)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a700429ecd7ba289)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a700429ecd7ba289)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a700429ecd7ba289)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a700429ecd7ba289)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a700429ecd7ba289)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a700429ecd7ba289)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a700429ecd7ba289)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a700429ecd7ba289)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a700429ecd7ba289)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a700429ecd7ba289)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a700429ecd7ba289)]
    fn reference_a700429ecd7ba289(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a700429ecd7ba289"
        );
        std::hint::black_box(result)
    }
    fn setup_native_af8e77cce83b2a86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AF8E77CCE83B2A86,
        GROUP_NAME,
        "count_rust_i_checksums_sha256_af8e77cce83b2a86"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_af8e77cce83b2a86)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_af8e77cce83b2a86)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_af8e77cce83b2a86)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_af8e77cce83b2a86)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_af8e77cce83b2a86)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_af8e77cce83b2a86)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_af8e77cce83b2a86)]
    #[bench::zero_run(args = (7usize), setup = setup_native_af8e77cce83b2a86)]
    #[bench::space_run(args = (8usize), setup = setup_native_af8e77cce83b2a86)]
    #[bench::newline_run(args = (9usize), setup = setup_native_af8e77cce83b2a86)]
    #[bench::alternating(args = (10usize), setup = setup_native_af8e77cce83b2a86)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_af8e77cce83b2a86)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_af8e77cce83b2a86)]
    fn native_af8e77cce83b2a86(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_af8e77cce83b2a86"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af8e77cce83b2a86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF8E77CCE83B2A86,
        GROUP_NAME,
        "count_rust_i_checksums_sha256_af8e77cce83b2a86"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af8e77cce83b2a86)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af8e77cce83b2a86)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af8e77cce83b2a86)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af8e77cce83b2a86)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af8e77cce83b2a86)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af8e77cce83b2a86)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af8e77cce83b2a86)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af8e77cce83b2a86)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af8e77cce83b2a86)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af8e77cce83b2a86)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af8e77cce83b2a86)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af8e77cce83b2a86)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af8e77cce83b2a86)]
    fn reference_af8e77cce83b2a86(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af8e77cce83b2a86"
        );
        std::hint::black_box(result)
    }
    fn setup_native_14be2e2c11d8fa9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_14BE2E2C11D8FA9E,
        GROUP_NAME,
        "count_rust_pattern_14be2e2c11d8fa9e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_14be2e2c11d8fa9e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_14be2e2c11d8fa9e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_14be2e2c11d8fa9e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_14be2e2c11d8fa9e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_14be2e2c11d8fa9e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_14be2e2c11d8fa9e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_14be2e2c11d8fa9e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_14be2e2c11d8fa9e)]
    #[bench::space_run(args = (8usize), setup = setup_native_14be2e2c11d8fa9e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_14be2e2c11d8fa9e)]
    #[bench::alternating(args = (10usize), setup = setup_native_14be2e2c11d8fa9e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_14be2e2c11d8fa9e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_14be2e2c11d8fa9e)]
    fn native_14be2e2c11d8fa9e(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_14be2e2c11d8fa9e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_14be2e2c11d8fa9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_14BE2E2C11D8FA9E,
        GROUP_NAME,
        "count_rust_pattern_14be2e2c11d8fa9e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_14be2e2c11d8fa9e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_14be2e2c11d8fa9e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_14be2e2c11d8fa9e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_14be2e2c11d8fa9e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_14be2e2c11d8fa9e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_14be2e2c11d8fa9e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_14be2e2c11d8fa9e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_14be2e2c11d8fa9e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_14be2e2c11d8fa9e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_14be2e2c11d8fa9e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_14be2e2c11d8fa9e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_14be2e2c11d8fa9e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_14be2e2c11d8fa9e)]
    fn reference_14be2e2c11d8fa9e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_14be2e2c11d8fa9e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fd6065e4073c93e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_FD6065E4073C93E7, GROUP_NAME, "count_rust_s_s_fd6065e4073c93e7")]
    #[bench::empty(args = (0usize), setup = setup_native_fd6065e4073c93e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fd6065e4073c93e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fd6065e4073c93e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fd6065e4073c93e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fd6065e4073c93e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fd6065e4073c93e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fd6065e4073c93e7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fd6065e4073c93e7)]
    #[bench::space_run(args = (8usize), setup = setup_native_fd6065e4073c93e7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fd6065e4073c93e7)]
    #[bench::alternating(args = (10usize), setup = setup_native_fd6065e4073c93e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fd6065e4073c93e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fd6065e4073c93e7)]
    fn native_fd6065e4073c93e7(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fd6065e4073c93e7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fd6065e4073c93e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FD6065E4073C93E7,
        GROUP_NAME,
        "count_rust_s_s_fd6065e4073c93e7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fd6065e4073c93e7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fd6065e4073c93e7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fd6065e4073c93e7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fd6065e4073c93e7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fd6065e4073c93e7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fd6065e4073c93e7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fd6065e4073c93e7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fd6065e4073c93e7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fd6065e4073c93e7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fd6065e4073c93e7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fd6065e4073c93e7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fd6065e4073c93e7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fd6065e4073c93e7)]
    fn reference_fd6065e4073c93e7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fd6065e4073c93e7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d9e3589e2801e787(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D9E3589E2801E787,
        GROUP_NAME,
        "count_rust_pattern_d9e3589e2801e787"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d9e3589e2801e787)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d9e3589e2801e787)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d9e3589e2801e787)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d9e3589e2801e787)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d9e3589e2801e787)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d9e3589e2801e787)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d9e3589e2801e787)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d9e3589e2801e787)]
    #[bench::space_run(args = (8usize), setup = setup_native_d9e3589e2801e787)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d9e3589e2801e787)]
    #[bench::alternating(args = (10usize), setup = setup_native_d9e3589e2801e787)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d9e3589e2801e787)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d9e3589e2801e787)]
    fn native_d9e3589e2801e787(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d9e3589e2801e787"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d9e3589e2801e787(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D9E3589E2801E787,
        GROUP_NAME,
        "count_rust_pattern_d9e3589e2801e787"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d9e3589e2801e787)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d9e3589e2801e787)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d9e3589e2801e787)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d9e3589e2801e787)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d9e3589e2801e787)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d9e3589e2801e787)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d9e3589e2801e787)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d9e3589e2801e787)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d9e3589e2801e787)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d9e3589e2801e787)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d9e3589e2801e787)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d9e3589e2801e787)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d9e3589e2801e787)]
    fn reference_d9e3589e2801e787(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d9e3589e2801e787"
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
                criterion::BenchmarkId::new(NATIVE_D52BD3095F8255D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d52bd3095f8255d2(regime);
                    bencher.iter(|| native_d52bd3095f8255d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D52BD3095F8255D2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d52bd3095f8255d2(regime);
                    bencher.iter(|| reference_d52bd3095f8255d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A1E01B54892454DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a1e01b54892454de(regime);
                    bencher.iter(|| native_a1e01b54892454de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A1E01B54892454DE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a1e01b54892454de(regime);
                    bencher.iter(|| reference_a1e01b54892454de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3E3F159E49FFA70C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3e3f159e49ffa70c(regime);
                    bencher.iter(|| native_3e3f159e49ffa70c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3E3F159E49FFA70C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3e3f159e49ffa70c(regime);
                    bencher.iter(|| reference_3e3f159e49ffa70c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_72890F9E67B41EFE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_72890f9e67b41efe(regime);
                    bencher.iter(|| native_72890f9e67b41efe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_72890F9E67B41EFE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_72890f9e67b41efe(regime);
                    bencher.iter(|| reference_72890f9e67b41efe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AC7E82B78DA956C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ac7e82b78da956c1(regime);
                    bencher.iter(|| native_ac7e82b78da956c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AC7E82B78DA956C1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ac7e82b78da956c1(regime);
                    bencher.iter(|| reference_ac7e82b78da956c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_05DBF69C8731E71F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_05dbf69c8731e71f(regime);
                    bencher.iter(|| native_05dbf69c8731e71f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_05DBF69C8731E71F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_05dbf69c8731e71f(regime);
                    bencher.iter(|| reference_05dbf69c8731e71f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3E1DA7E0685B844D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3e1da7e0685b844d(regime);
                    bencher.iter(|| native_3e1da7e0685b844d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3E1DA7E0685B844D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3e1da7e0685b844d(regime);
                    bencher.iter(|| reference_3e1da7e0685b844d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5446EAB55526E101.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5446eab55526e101(regime);
                    bencher.iter(|| native_5446eab55526e101(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5446EAB55526E101.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5446eab55526e101(regime);
                    bencher.iter(|| reference_5446eab55526e101(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_05558A070150E828.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_05558a070150e828(regime);
                    bencher.iter(|| native_05558a070150e828(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_05558A070150E828.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_05558a070150e828(regime);
                    bencher.iter(|| reference_05558a070150e828(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DA3897BC52FE00AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_da3897bc52fe00ad(regime);
                    bencher.iter(|| native_da3897bc52fe00ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DA3897BC52FE00AD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_da3897bc52fe00ad(regime);
                    bencher.iter(|| reference_da3897bc52fe00ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3544F778E33E66F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3544f778e33e66f8(regime);
                    bencher.iter(|| native_3544f778e33e66f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3544F778E33E66F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3544f778e33e66f8(regime);
                    bencher.iter(|| reference_3544f778e33e66f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A40D83F642C2CB0D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a40d83f642c2cb0d(regime);
                    bencher.iter(|| native_a40d83f642c2cb0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A40D83F642C2CB0D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a40d83f642c2cb0d(regime);
                    bencher.iter(|| reference_a40d83f642c2cb0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4450B63352596CA1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4450b63352596ca1(regime);
                    bencher.iter(|| native_4450b63352596ca1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4450B63352596CA1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4450b63352596ca1(regime);
                    bencher.iter(|| reference_4450b63352596ca1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FA70BB6162BA1A3A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fa70bb6162ba1a3a(regime);
                    bencher.iter(|| native_fa70bb6162ba1a3a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA70BB6162BA1A3A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa70bb6162ba1a3a(regime);
                    bencher.iter(|| reference_fa70bb6162ba1a3a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FC3AFAC83D60439A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fc3afac83d60439a(regime);
                    bencher.iter(|| native_fc3afac83d60439a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FC3AFAC83D60439A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fc3afac83d60439a(regime);
                    bencher.iter(|| reference_fc3afac83d60439a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_907599067CD8CBC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_907599067cd8cbc5(regime);
                    bencher.iter(|| native_907599067cd8cbc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_907599067CD8CBC5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_907599067cd8cbc5(regime);
                    bencher.iter(|| reference_907599067cd8cbc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3F156BD926CC5415.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3f156bd926cc5415(regime);
                    bencher.iter(|| native_3f156bd926cc5415(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3F156BD926CC5415.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3f156bd926cc5415(regime);
                    bencher.iter(|| reference_3f156bd926cc5415(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8CE794DF92276D71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8ce794df92276d71(regime);
                    bencher.iter(|| native_8ce794df92276d71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8CE794DF92276D71.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8ce794df92276d71(regime);
                    bencher.iter(|| reference_8ce794df92276d71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_81B42A7D27363565.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_81b42a7d27363565(regime);
                    bencher.iter(|| native_81b42a7d27363565(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_81B42A7D27363565.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_81b42a7d27363565(regime);
                    bencher.iter(|| reference_81b42a7d27363565(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_968CD2D8DE15490E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_968cd2d8de15490e(regime);
                    bencher.iter(|| native_968cd2d8de15490e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_968CD2D8DE15490E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_968cd2d8de15490e(regime);
                    bencher.iter(|| reference_968cd2d8de15490e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5723E4D665612EBD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5723e4d665612ebd(regime);
                    bencher.iter(|| native_5723e4d665612ebd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5723E4D665612EBD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5723e4d665612ebd(regime);
                    bencher.iter(|| reference_5723e4d665612ebd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_64FB4F569ABFC993.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_64fb4f569abfc993(regime);
                    bencher.iter(|| native_64fb4f569abfc993(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_64FB4F569ABFC993.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_64fb4f569abfc993(regime);
                    bencher.iter(|| reference_64fb4f569abfc993(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FBCC7B20380CFD06.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fbcc7b20380cfd06(regime);
                    bencher.iter(|| native_fbcc7b20380cfd06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FBCC7B20380CFD06.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fbcc7b20380cfd06(regime);
                    bencher.iter(|| reference_fbcc7b20380cfd06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FB036335FA618A4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fb036335fa618a4c(regime);
                    bencher.iter(|| native_fb036335fa618a4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FB036335FA618A4C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fb036335fa618a4c(regime);
                    bencher.iter(|| reference_fb036335fa618a4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E93BE29BE50C48BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e93be29be50c48bf(regime);
                    bencher.iter(|| native_e93be29be50c48bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E93BE29BE50C48BF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e93be29be50c48bf(regime);
                    bencher.iter(|| reference_e93be29be50c48bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_420DF82C2E97175A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_420df82c2e97175a(regime);
                    bencher.iter(|| native_420df82c2e97175a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_420DF82C2E97175A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_420df82c2e97175a(regime);
                    bencher.iter(|| reference_420df82c2e97175a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5BC5B6BAE841E285.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5bc5b6bae841e285(regime);
                    bencher.iter(|| native_5bc5b6bae841e285(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5BC5B6BAE841E285.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5bc5b6bae841e285(regime);
                    bencher.iter(|| reference_5bc5b6bae841e285(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A700429ECD7BA289.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a700429ecd7ba289(regime);
                    bencher.iter(|| native_a700429ecd7ba289(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A700429ECD7BA289.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a700429ecd7ba289(regime);
                    bencher.iter(|| reference_a700429ecd7ba289(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AF8E77CCE83B2A86.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_af8e77cce83b2a86(regime);
                    bencher.iter(|| native_af8e77cce83b2a86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF8E77CCE83B2A86.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af8e77cce83b2a86(regime);
                    bencher.iter(|| reference_af8e77cce83b2a86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_14BE2E2C11D8FA9E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_14be2e2c11d8fa9e(regime);
                    bencher.iter(|| native_14be2e2c11d8fa9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_14BE2E2C11D8FA9E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_14be2e2c11d8fa9e(regime);
                    bencher.iter(|| reference_14be2e2c11d8fa9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FD6065E4073C93E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fd6065e4073c93e7(regime);
                    bencher.iter(|| native_fd6065e4073c93e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FD6065E4073C93E7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fd6065e4073c93e7(regime);
                    bencher.iter(|| reference_fd6065e4073c93e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D9E3589E2801E787.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d9e3589e2801e787(regime);
                    bencher.iter(|| native_d9e3589e2801e787(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D9E3589E2801E787.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d9e3589e2801e787(regime);
                    bencher.iter(|| reference_d9e3589e2801e787(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_D52BD3095F8255D2 , REFERENCE_D52BD3095F8255D2 , NATIVE_A1E01B54892454DE , REFERENCE_A1E01B54892454DE , NATIVE_3E3F159E49FFA70C , REFERENCE_3E3F159E49FFA70C , NATIVE_72890F9E67B41EFE , REFERENCE_72890F9E67B41EFE , NATIVE_AC7E82B78DA956C1 , REFERENCE_AC7E82B78DA956C1 , NATIVE_05DBF69C8731E71F , REFERENCE_05DBF69C8731E71F , NATIVE_3E1DA7E0685B844D , REFERENCE_3E1DA7E0685B844D , NATIVE_5446EAB55526E101 , REFERENCE_5446EAB55526E101 , NATIVE_05558A070150E828 , REFERENCE_05558A070150E828 , NATIVE_DA3897BC52FE00AD , REFERENCE_DA3897BC52FE00AD , NATIVE_3544F778E33E66F8 , REFERENCE_3544F778E33E66F8 , NATIVE_A40D83F642C2CB0D , REFERENCE_A40D83F642C2CB0D , NATIVE_4450B63352596CA1 , REFERENCE_4450B63352596CA1 , NATIVE_FA70BB6162BA1A3A , REFERENCE_FA70BB6162BA1A3A , NATIVE_FC3AFAC83D60439A , REFERENCE_FC3AFAC83D60439A , NATIVE_907599067CD8CBC5 , REFERENCE_907599067CD8CBC5 , NATIVE_3F156BD926CC5415 , REFERENCE_3F156BD926CC5415 , NATIVE_8CE794DF92276D71 , REFERENCE_8CE794DF92276D71 , NATIVE_81B42A7D27363565 , REFERENCE_81B42A7D27363565 , NATIVE_968CD2D8DE15490E , REFERENCE_968CD2D8DE15490E , NATIVE_5723E4D665612EBD , REFERENCE_5723E4D665612EBD , NATIVE_64FB4F569ABFC993 , REFERENCE_64FB4F569ABFC993 , NATIVE_FBCC7B20380CFD06 , REFERENCE_FBCC7B20380CFD06 , NATIVE_FB036335FA618A4C , REFERENCE_FB036335FA618A4C , NATIVE_E93BE29BE50C48BF , REFERENCE_E93BE29BE50C48BF , NATIVE_420DF82C2E97175A , REFERENCE_420DF82C2E97175A , NATIVE_5BC5B6BAE841E285 , REFERENCE_5BC5B6BAE841E285 , NATIVE_A700429ECD7BA289 , REFERENCE_A700429ECD7BA289 , NATIVE_AF8E77CCE83B2A86 , REFERENCE_AF8E77CCE83B2A86 , NATIVE_14BE2E2C11D8FA9E , REFERENCE_14BE2E2C11D8FA9E , NATIVE_FD6065E4073C93E7 , REFERENCE_FD6065E4073C93E7 , NATIVE_D9E3589E2801E787 , REFERENCE_D9E3589E2801E787] , } , } ,);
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
