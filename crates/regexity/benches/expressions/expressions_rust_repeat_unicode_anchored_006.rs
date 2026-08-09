//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_repeat_unicode_anchored_006";
regexity::regex!(Native0, "(?m)^#{1,6}\\s+(\\S[^\\n]*)$", dialect = Rust);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "(?m)^/{2}\\s*@(?P<name>\\w+)\\s*:\\s*(?P<value>[^\\r\\n]*)",
    dialect = Rust
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "(?m)^[ \\t]*\\.\\.\\s+include::\\s+(.+?)\\s*$",
    dialect = Rust
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "(?m)^\\s*import\\s+([A-Za-z_][A-Za-z0-9_]*)",
    dialect = Rust
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "(?m)^\\s*package\\s+(\\w+)", dialect = Rust);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "(?m)^\\s*type\\s+(\\w+)\\s+interface\\s*\\{",
    dialect = Rust
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "(?m)^\\s*type\\s+(\\w+)\\s+struct\\s*\\{",
    dialect = Rust
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "(?m)^\\s*class\\s+(\\w+)\\s*[:\\({\\s]",
    dialect = Rust
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "(?m)^\\s*class\\s+(\\w+)\\s*\\(.*Enum\\)",
    dialect = Rust
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "(?m)^\\s*type\\s+(\\w+)\\s", dialect = Rust);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Native10, "(?m)^\\s*//.*$", dialect = Rust);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Native11, "(?m)^\\s*#.*$", dialect = Rust);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "(?m)^\\s*name\\s*:", dialect = Rust);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "(?m)^\\s*version\\s*=\\s*(?P<version>.*)",
    dialect = Rust
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "(?m)^\\s*version\\s*:\\s*'(?P<version>[^']+)'",
    dialect = Rust
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "(?m)^\\s*\"_source-config\"\\s*:\\s*\"[^\"]*\"\\s*,?\\s*$\\n?",
    dialect = Rust
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Native16,
    "(?m)^Version:\\s*(?P<version>.*$)",
    dialect = Rust
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Native17, "(?m)^Version:\\s*(\\S+)", dialect = Rust);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Native18, "(?m)^Final Answer:\\s*(.+)", dialect = Rust);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Native19, "(?m)^Action:\\s*(.+)$", dialect = Rust);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Native20, "(?m)^Action Input:\\s*(.+)$", dialect = Rust);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Native21,
    "(?m)^Differential Revision: [^\\n]*/D([0-9]+)",
    dialect = Rust
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Native22,
    "(?m)^version\\s*=\\s*\"([^\"]+)\"",
    dialect = Rust
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Native23, "(?m)^##{0,2} .+", dialect = Rust);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Native24, "(?m)^\\\\(?:un)?restrict.*\\n?", dialect = Rust);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Native25, "(?i)\\b(token[=:\\s]+)\\S+", dialect = Rust);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Native26,
    "\\b([A-Za-z_][A-Za-z0-9_]*)\\s*\\(",
    dialect = Rust
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Native27, "\\b([A-Z]+-\\d+)\\b", dialect = Rust);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Native28,
    "(?i)\\b([a-zA-Z]\\d*)/(\\d{4})\\b",
    dialect = Rust
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Native29,
    "(?i)\\b([ABCEGHJ-NPRSTVXY]\\d[ABCEGHJ-NPRSTV-Z])[ -]?(\\d[ABCEGHJ-NPRSTV-Z]\\d)\\b",
    dialect = Rust
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Native30, "\\b(\\d+)\\.(\\d+)\\b", dialect = Rust);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Native31,
    "\\b(\\d{1,2})[/\\-.](\\d{1,2})[/\\-.](\\d{2,4})\\b",
    dialect = Rust
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 14557usize,
        id: "3c816e0b6afc1a28",
        pattern: "(?m)^#{1,6}\\s+(\\S[^\\n]*)$",
        engine: "Rust regex",
        url: "https://github.com/nikolay-e/diffctx/blob/d9af5925a3a57b2c2104b1ab3ac61e38e2669a0d/crates/diffctx-native/src/render.rs#L217",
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
        index: 1673usize,
        id: "961ae908ce1d21be",
        pattern: "(?m)^/{2}\\s*@(?P<name>\\w+)\\s*:\\s*(?P<value>[^\\r\\n]*)",
        engine: "Rust regex",
        url: "https://github.com/biomejs/biome/blob/e2fc03669886732ac9c768aa00f3ffae46241848/xtask/coverage/src/ts/ts_microsoft.rs#L125",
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
        index: 14358usize,
        id: "f38ab5c3fd112360",
        pattern: "(?m)^[ \\t]*\\.\\.\\s+include::\\s+(.+?)\\s*$",
        engine: "Rust regex",
        url: "https://github.com/VeraTools/Vera/blob/6caae4c1f01da99fe89619b119c6dbd4268f29b7/crates/vera-core/src/parsing/sphinx.rs#L81",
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
        index: 14377usize,
        id: "0b47cdc6e9346d97",
        pattern: "(?m)^\\s*import\\s+([A-Za-z_][A-Za-z0-9_]*)",
        engine: "Rust regex",
        url: "https://github.com/jonathanong/no-mistakes/blob/e691b8cfed84cae682b0713e9299157201cc0557/crates/no-mistakes/src/codebase/swift/source/patterns.rs#L16",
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
        index: 14556usize,
        id: "78d7b8c12ad54b8c",
        pattern: "(?m)^\\s*package\\s+(\\w+)",
        engine: "Rust regex",
        url: "https://github.com/nikolay-e/diffctx/blob/d9af5925a3a57b2c2104b1ab3ac61e38e2669a0d/crates/diffctx-native/src/render.rs#L214",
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
        index: 14548usize,
        id: "6b130b9ff2eced11",
        pattern: "(?m)^\\s*type\\s+(\\w+)\\s+interface\\s*\\{",
        engine: "Rust regex",
        url: "https://github.com/nikolay-e/diffctx/blob/d9af5925a3a57b2c2104b1ab3ac61e38e2669a0d/crates/diffctx-native/src/render.rs#L198",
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
        index: 14546usize,
        id: "9944eaa0ec61abe7",
        pattern: "(?m)^\\s*type\\s+(\\w+)\\s+struct\\s*\\{",
        engine: "Rust regex",
        url: "https://github.com/nikolay-e/diffctx/blob/d9af5925a3a57b2c2104b1ab3ac61e38e2669a0d/crates/diffctx-native/src/render.rs#L194",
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
        index: 14543usize,
        id: "95ccd7aa3988d82f",
        pattern: "(?m)^\\s*class\\s+(\\w+)\\s*[:\\({\\s]",
        engine: "Rust regex",
        url: "https://github.com/nikolay-e/diffctx/blob/d9af5925a3a57b2c2104b1ab3ac61e38e2669a0d/crates/diffctx-native/src/render.rs#L189",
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
        index: 14551usize,
        id: "be7318ba05402297",
        pattern: "(?m)^\\s*class\\s+(\\w+)\\s*\\(.*Enum\\)",
        engine: "Rust regex",
        url: "https://github.com/nikolay-e/diffctx/blob/d9af5925a3a57b2c2104b1ab3ac61e38e2669a0d/crates/diffctx-native/src/render.rs#L203",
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
        index: 14554usize,
        id: "fdf84d7eac2cffef",
        pattern: "(?m)^\\s*type\\s+(\\w+)\\s",
        engine: "Rust regex",
        url: "https://github.com/nikolay-e/diffctx/blob/d9af5925a3a57b2c2104b1ab3ac61e38e2669a0d/crates/diffctx-native/src/render.rs#L210",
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
        index: 14535usize,
        id: "9902c44bea38778d",
        pattern: "(?m)^\\s*//.*$",
        engine: "Rust regex",
        url: "https://github.com/airscripts/agentskill/blob/973574a22e51b5fce8b05e98acda14c53b86a1fd/agentskill-analyzers/src/symbols.rs#L595",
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
        index: 14536usize,
        id: "fa6d8f4e891eff06",
        pattern: "(?m)^\\s*#.*$",
        engine: "Rust regex",
        url: "https://github.com/airscripts/agentskill/blob/973574a22e51b5fce8b05e98acda14c53b86a1fd/agentskill-analyzers/src/symbols.rs#L601",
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
        index: 14731usize,
        id: "0116f9a73af17783",
        pattern: "(?m)^\\s*name\\s*:",
        engine: "Rust regex",
        url: "https://github.com/Latias94/merman/blob/3a2adebf8a093e874e5995b444493a877b352127/crates/xtask/src/cmd/mermaid_reference.rs#L1232",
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
        index: 1689usize,
        id: "f9cf9414c6070582",
        pattern: "(?m)^\\s*version\\s*=\\s*(?P<version>.*)",
        engine: "Rust regex",
        url: "https://github.com/starship/starship/blob/0b48f454da65c147b360c3d7357d16412d00df4c/src/modules/package.rs#L179",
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
        index: 1688usize,
        id: "ca338e1fcfb47763",
        pattern: "(?m)^\\s*version\\s*:\\s*'(?P<version>[^']+)'",
        engine: "Rust regex",
        url: "https://github.com/starship/starship/blob/0b48f454da65c147b360c3d7357d16412d00df4c/src/modules/package.rs#L278",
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
        index: 14290usize,
        id: "4b63a2747903df8c",
        pattern: "(?m)^\\s*\"_source-config\"\\s*:\\s*\"[^\"]*\"\\s*,?\\s*$\\n?",
        engine: "Rust regex",
        url: "https://github.com/clockworklabs/SpacetimeDB/blob/9e0d92412ff2248f401a8ad12d535f2b5ac30912/crates/cli/src/spacetime_config.rs#L932",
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
        index: 1683usize,
        id: "f533f7b89a263ee7",
        pattern: "(?m)^Version:\\s*(?P<version>.*$)",
        engine: "Rust regex",
        url: "https://github.com/starship/starship/blob/0b48f454da65c147b360c3d7357d16412d00df4c/src/modules/package.rs#L394",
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
        index: 1684usize,
        id: "2034908c817bc2b8",
        pattern: "(?m)^Version:\\s*(\\S+)",
        engine: "Rust regex",
        url: "https://github.com/PyO3/maturin/blob/479658ad9bce22c6e4955b2e47182111c166e37c/src/auditwheel/whichprovides.rs#L36",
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
        index: 14835usize,
        id: "5f5dd454e89e6f6f",
        pattern: "(?m)^Final Answer:\\s*(.+)",
        engine: "Rust regex",
        url: "https://github.com/Hamza35779/NOVA-AI/blob/34e92b01b2b4a5ce4e17f8afd894d85ccfaa950a/rust/crates/nova_ai-agents/src/native_react.rs#L77",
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
        index: 14833usize,
        id: "3f5da83a8eeb5cf1",
        pattern: "(?m)^Action:\\s*(.+)$",
        engine: "Rust regex",
        url: "https://github.com/Hamza35779/NOVA-AI/blob/34e92b01b2b4a5ce4e17f8afd894d85ccfaa950a/rust/crates/nova_ai-agents/src/native_react.rs#L58",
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
        index: 14834usize,
        id: "8588d5d538041061",
        pattern: "(?m)^Action Input:\\s*(.+)$",
        engine: "Rust regex",
        url: "https://github.com/Hamza35779/NOVA-AI/blob/34e92b01b2b4a5ce4e17f8afd894d85ccfaa950a/rust/crates/nova_ai-agents/src/native_react.rs#L59",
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
        index: 1680usize,
        id: "d56375b9922c39af",
        pattern: "(?m)^Differential Revision: [^\\n]*/D([0-9]+)",
        engine: "Rust regex",
        url: "https://github.com/facebook/sapling/blob/ec5a6d75a0f6cccccdeeb78195281fcc4b532f93/eden/mononoke/features/repo_update_logger/src/commit_logger.rs#L96",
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
        index: 14885usize,
        id: "adf428bb9e473e8b",
        pattern: "(?m)^version\\s*=\\s*\"([^\"]+)\"",
        engine: "Rust regex",
        url: "https://github.com/linksplatform/mem-rs/blob/c373135da4dec66c946b504bb455af4aec732816/scripts/collect-changelog.rs#L88",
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
        index: 1660usize,
        id: "afb767adc96df86d",
        pattern: "(?m)^##{0,2} .+",
        engine: "Rust regex",
        url: "https://github.com/medialab/xan/blob/60a89e5e2644400dec0f227f0d75ef3962ef92ed/src/cmd/help.rs#L652",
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
        index: 14311usize,
        id: "1309f7f53bb1ddc5",
        pattern: "(?m)^\\\\(?:un)?restrict.*\\n?",
        engine: "Rust regex",
        url: "https://github.com/pgdogdev/pgdog/blob/44100937c41ecd780f7c92b820c0804ce729ff01/pgdog/src/backend/schema/sync/pg_dump.rs#L130",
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
        index: 14084usize,
        id: "8e26bc38121fd343",
        pattern: "(?i)\\b(token[=:\\s]+)\\S+",
        engine: "Rust regex",
        url: "https://github.com/tinyhumansai/openhuman/blob/f86c53b1e13d8efe170eae8f787b71ac8a260205/src/core/log_redaction.rs#L26",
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
        index: 14308usize,
        id: "75754baf436e92eb",
        pattern: "\\b([A-Za-z_][A-Za-z0-9_]*)\\s*\\(",
        engine: "Rust regex",
        url: "https://github.com/microsoft/agent-governance-toolkit/blob/46463ef8689433817fcc0c582a7881f515d4df15/agent-governance-rust/agentmesh/src/protocol_facets.rs#L466",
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
        index: 14363usize,
        id: "33c22f75634ccd6b",
        pattern: "\\b([A-Z]+-\\d+)\\b",
        engine: "Rust regex",
        url: "https://github.com/CortexLM/cortex-code/blob/7954d0218faf6f26aa84df0f6d8b09ea9f2e5ac9/src/cortex-engine/src/jira/client.rs#L43",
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
        index: 14328usize,
        id: "1fcd307c7ff254f9",
        pattern: "(?i)\\b([a-zA-Z]\\d*)/(\\d{4})\\b",
        engine: "Rust regex",
        url: "https://github.com/pnnbao97/sea-g2p/blob/ee2e80b0ac47f1d9403f5c5fd88ecd6265e4e6b1/src/lang/vi/datestime.rs#L63",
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
        index: 14583usize,
        id: "f717ee92da85e56b",
        pattern: "(?i)\\b([ABCEGHJ-NPRSTVXY]\\d[ABCEGHJ-NPRSTV-Z])[ -]?(\\d[ABCEGHJ-NPRSTV-Z]\\d)\\b",
        engine: "Rust regex",
        url: "https://github.com/Endle/beanbeaver-core/blob/9e5ec225c24611bb62ad28c8a8ba47ae05da3628/crates/receipt-core/src/merchant_details.rs#L29",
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
        index: 14785usize,
        id: "11669760cef2969f",
        pattern: "\\b(\\d+)\\.(\\d+)\\b",
        engine: "Rust regex",
        url: "https://github.com/Revolab-Sdn-Bhd/revo-norm/blob/7842f290a19ba3e0f35e8a8de40aad510454604d/revonorm-core/src/normalize.rs#L101",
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
        index: 14779usize,
        id: "18fb08885c09f488",
        pattern: "\\b(\\d{1,2})[/\\-.](\\d{1,2})[/\\-.](\\d{2,4})\\b",
        engine: "Rust regex",
        url: "https://github.com/Revolab-Sdn-Bhd/revo-norm/blob/7842f290a19ba3e0f35e8a8de40aad510454604d/revonorm-core/src/normalize.rs#L86",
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
    fn setup_native_3c816e0b6afc1a28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3C816E0B6AFC1A28,
        GROUP_NAME,
        "count_rust_m_1_6_s_3c816e0b6afc1a28"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3c816e0b6afc1a28)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3c816e0b6afc1a28)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3c816e0b6afc1a28)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3c816e0b6afc1a28)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3c816e0b6afc1a28)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3c816e0b6afc1a28)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3c816e0b6afc1a28)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3c816e0b6afc1a28)]
    #[bench::space_run(args = (8usize), setup = setup_native_3c816e0b6afc1a28)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3c816e0b6afc1a28)]
    #[bench::alternating(args = (10usize), setup = setup_native_3c816e0b6afc1a28)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3c816e0b6afc1a28)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3c816e0b6afc1a28)]
    fn native_3c816e0b6afc1a28(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3c816e0b6afc1a28"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3c816e0b6afc1a28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3C816E0B6AFC1A28,
        GROUP_NAME,
        "count_rust_m_1_6_s_3c816e0b6afc1a28"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3c816e0b6afc1a28)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3c816e0b6afc1a28)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3c816e0b6afc1a28)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3c816e0b6afc1a28)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3c816e0b6afc1a28)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3c816e0b6afc1a28)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3c816e0b6afc1a28)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3c816e0b6afc1a28)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3c816e0b6afc1a28)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3c816e0b6afc1a28)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3c816e0b6afc1a28)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3c816e0b6afc1a28)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3c816e0b6afc1a28)]
    fn reference_3c816e0b6afc1a28(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3c816e0b6afc1a28"
        );
        std::hint::black_box(result)
    }
    fn setup_native_961ae908ce1d21be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_961AE908CE1D21BE,
        GROUP_NAME,
        "count_rust_m_2_s_p_961ae908ce1d21be"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_961ae908ce1d21be)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_961ae908ce1d21be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_961ae908ce1d21be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_961ae908ce1d21be)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_961ae908ce1d21be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_961ae908ce1d21be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_961ae908ce1d21be)]
    #[bench::zero_run(args = (7usize), setup = setup_native_961ae908ce1d21be)]
    #[bench::space_run(args = (8usize), setup = setup_native_961ae908ce1d21be)]
    #[bench::newline_run(args = (9usize), setup = setup_native_961ae908ce1d21be)]
    #[bench::alternating(args = (10usize), setup = setup_native_961ae908ce1d21be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_961ae908ce1d21be)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_961ae908ce1d21be)]
    fn native_961ae908ce1d21be(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_961ae908ce1d21be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_961ae908ce1d21be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_961AE908CE1D21BE,
        GROUP_NAME,
        "count_rust_m_2_s_p_961ae908ce1d21be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_961ae908ce1d21be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_961ae908ce1d21be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_961ae908ce1d21be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_961ae908ce1d21be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_961ae908ce1d21be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_961ae908ce1d21be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_961ae908ce1d21be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_961ae908ce1d21be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_961ae908ce1d21be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_961ae908ce1d21be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_961ae908ce1d21be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_961ae908ce1d21be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_961ae908ce1d21be)]
    fn reference_961ae908ce1d21be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_961ae908ce1d21be"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f38ab5c3fd112360(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F38AB5C3FD112360,
        GROUP_NAME,
        "count_rust_m_t_s_include_f38ab5c3fd112360"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f38ab5c3fd112360)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f38ab5c3fd112360)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f38ab5c3fd112360)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f38ab5c3fd112360)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f38ab5c3fd112360)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f38ab5c3fd112360)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f38ab5c3fd112360)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f38ab5c3fd112360)]
    #[bench::space_run(args = (8usize), setup = setup_native_f38ab5c3fd112360)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f38ab5c3fd112360)]
    #[bench::alternating(args = (10usize), setup = setup_native_f38ab5c3fd112360)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f38ab5c3fd112360)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f38ab5c3fd112360)]
    fn native_f38ab5c3fd112360(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f38ab5c3fd112360"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f38ab5c3fd112360(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F38AB5C3FD112360,
        GROUP_NAME,
        "count_rust_m_t_s_include_f38ab5c3fd112360"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f38ab5c3fd112360)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f38ab5c3fd112360)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f38ab5c3fd112360)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f38ab5c3fd112360)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f38ab5c3fd112360)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f38ab5c3fd112360)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f38ab5c3fd112360)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f38ab5c3fd112360)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f38ab5c3fd112360)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f38ab5c3fd112360)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f38ab5c3fd112360)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f38ab5c3fd112360)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f38ab5c3fd112360)]
    fn reference_f38ab5c3fd112360(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f38ab5c3fd112360"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0b47cdc6e9346d97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0B47CDC6E9346D97,
        GROUP_NAME,
        "count_rust_m_s_import_s_0b47cdc6e9346d97"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0b47cdc6e9346d97)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0b47cdc6e9346d97)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0b47cdc6e9346d97)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0b47cdc6e9346d97)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0b47cdc6e9346d97)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0b47cdc6e9346d97)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0b47cdc6e9346d97)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0b47cdc6e9346d97)]
    #[bench::space_run(args = (8usize), setup = setup_native_0b47cdc6e9346d97)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0b47cdc6e9346d97)]
    #[bench::alternating(args = (10usize), setup = setup_native_0b47cdc6e9346d97)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0b47cdc6e9346d97)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0b47cdc6e9346d97)]
    fn native_0b47cdc6e9346d97(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0b47cdc6e9346d97"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0b47cdc6e9346d97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0B47CDC6E9346D97,
        GROUP_NAME,
        "count_rust_m_s_import_s_0b47cdc6e9346d97"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0b47cdc6e9346d97)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0b47cdc6e9346d97)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0b47cdc6e9346d97)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0b47cdc6e9346d97)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0b47cdc6e9346d97)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0b47cdc6e9346d97)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0b47cdc6e9346d97)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0b47cdc6e9346d97)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0b47cdc6e9346d97)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0b47cdc6e9346d97)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0b47cdc6e9346d97)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0b47cdc6e9346d97)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0b47cdc6e9346d97)]
    fn reference_0b47cdc6e9346d97(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0b47cdc6e9346d97"
        );
        std::hint::black_box(result)
    }
    fn setup_native_78d7b8c12ad54b8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_78D7B8C12AD54B8C,
        GROUP_NAME,
        "count_rust_m_s_package_s_78d7b8c12ad54b8c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_78d7b8c12ad54b8c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_78d7b8c12ad54b8c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_78d7b8c12ad54b8c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_78d7b8c12ad54b8c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_78d7b8c12ad54b8c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_78d7b8c12ad54b8c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_78d7b8c12ad54b8c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_78d7b8c12ad54b8c)]
    #[bench::space_run(args = (8usize), setup = setup_native_78d7b8c12ad54b8c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_78d7b8c12ad54b8c)]
    #[bench::alternating(args = (10usize), setup = setup_native_78d7b8c12ad54b8c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_78d7b8c12ad54b8c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_78d7b8c12ad54b8c)]
    fn native_78d7b8c12ad54b8c(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_78d7b8c12ad54b8c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_78d7b8c12ad54b8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_78D7B8C12AD54B8C,
        GROUP_NAME,
        "count_rust_m_s_package_s_78d7b8c12ad54b8c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_78d7b8c12ad54b8c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_78d7b8c12ad54b8c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_78d7b8c12ad54b8c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_78d7b8c12ad54b8c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_78d7b8c12ad54b8c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_78d7b8c12ad54b8c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_78d7b8c12ad54b8c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_78d7b8c12ad54b8c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_78d7b8c12ad54b8c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_78d7b8c12ad54b8c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_78d7b8c12ad54b8c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_78d7b8c12ad54b8c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_78d7b8c12ad54b8c)]
    fn reference_78d7b8c12ad54b8c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_78d7b8c12ad54b8c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6b130b9ff2eced11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6B130B9FF2ECED11,
        GROUP_NAME,
        "count_rust_m_s_type_s_6b130b9ff2eced11"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6b130b9ff2eced11)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6b130b9ff2eced11)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6b130b9ff2eced11)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6b130b9ff2eced11)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6b130b9ff2eced11)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6b130b9ff2eced11)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6b130b9ff2eced11)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6b130b9ff2eced11)]
    #[bench::space_run(args = (8usize), setup = setup_native_6b130b9ff2eced11)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6b130b9ff2eced11)]
    #[bench::alternating(args = (10usize), setup = setup_native_6b130b9ff2eced11)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6b130b9ff2eced11)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6b130b9ff2eced11)]
    fn native_6b130b9ff2eced11(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6b130b9ff2eced11"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6b130b9ff2eced11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6B130B9FF2ECED11,
        GROUP_NAME,
        "count_rust_m_s_type_s_6b130b9ff2eced11"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6b130b9ff2eced11)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6b130b9ff2eced11)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6b130b9ff2eced11)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6b130b9ff2eced11)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6b130b9ff2eced11)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6b130b9ff2eced11)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6b130b9ff2eced11)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6b130b9ff2eced11)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6b130b9ff2eced11)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6b130b9ff2eced11)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6b130b9ff2eced11)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6b130b9ff2eced11)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6b130b9ff2eced11)]
    fn reference_6b130b9ff2eced11(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6b130b9ff2eced11"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9944eaa0ec61abe7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9944EAA0EC61ABE7,
        GROUP_NAME,
        "count_rust_m_s_type_s_9944eaa0ec61abe7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9944eaa0ec61abe7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9944eaa0ec61abe7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9944eaa0ec61abe7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9944eaa0ec61abe7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9944eaa0ec61abe7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9944eaa0ec61abe7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9944eaa0ec61abe7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9944eaa0ec61abe7)]
    #[bench::space_run(args = (8usize), setup = setup_native_9944eaa0ec61abe7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9944eaa0ec61abe7)]
    #[bench::alternating(args = (10usize), setup = setup_native_9944eaa0ec61abe7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9944eaa0ec61abe7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9944eaa0ec61abe7)]
    fn native_9944eaa0ec61abe7(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9944eaa0ec61abe7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9944eaa0ec61abe7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9944EAA0EC61ABE7,
        GROUP_NAME,
        "count_rust_m_s_type_s_9944eaa0ec61abe7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9944eaa0ec61abe7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9944eaa0ec61abe7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9944eaa0ec61abe7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9944eaa0ec61abe7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9944eaa0ec61abe7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9944eaa0ec61abe7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9944eaa0ec61abe7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9944eaa0ec61abe7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9944eaa0ec61abe7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9944eaa0ec61abe7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9944eaa0ec61abe7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9944eaa0ec61abe7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9944eaa0ec61abe7)]
    fn reference_9944eaa0ec61abe7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9944eaa0ec61abe7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_95ccd7aa3988d82f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_95CCD7AA3988D82F,
        GROUP_NAME,
        "count_rust_m_s_class_s_95ccd7aa3988d82f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_95ccd7aa3988d82f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_95ccd7aa3988d82f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_95ccd7aa3988d82f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_95ccd7aa3988d82f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_95ccd7aa3988d82f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_95ccd7aa3988d82f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_95ccd7aa3988d82f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_95ccd7aa3988d82f)]
    #[bench::space_run(args = (8usize), setup = setup_native_95ccd7aa3988d82f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_95ccd7aa3988d82f)]
    #[bench::alternating(args = (10usize), setup = setup_native_95ccd7aa3988d82f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_95ccd7aa3988d82f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_95ccd7aa3988d82f)]
    fn native_95ccd7aa3988d82f(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_95ccd7aa3988d82f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_95ccd7aa3988d82f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_95CCD7AA3988D82F,
        GROUP_NAME,
        "count_rust_m_s_class_s_95ccd7aa3988d82f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_95ccd7aa3988d82f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_95ccd7aa3988d82f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_95ccd7aa3988d82f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_95ccd7aa3988d82f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_95ccd7aa3988d82f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_95ccd7aa3988d82f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_95ccd7aa3988d82f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_95ccd7aa3988d82f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_95ccd7aa3988d82f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_95ccd7aa3988d82f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_95ccd7aa3988d82f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_95ccd7aa3988d82f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_95ccd7aa3988d82f)]
    fn reference_95ccd7aa3988d82f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_95ccd7aa3988d82f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_be7318ba05402297(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BE7318BA05402297,
        GROUP_NAME,
        "count_rust_m_s_class_s_be7318ba05402297"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_be7318ba05402297)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_be7318ba05402297)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_be7318ba05402297)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_be7318ba05402297)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_be7318ba05402297)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_be7318ba05402297)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_be7318ba05402297)]
    #[bench::zero_run(args = (7usize), setup = setup_native_be7318ba05402297)]
    #[bench::space_run(args = (8usize), setup = setup_native_be7318ba05402297)]
    #[bench::newline_run(args = (9usize), setup = setup_native_be7318ba05402297)]
    #[bench::alternating(args = (10usize), setup = setup_native_be7318ba05402297)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_be7318ba05402297)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_be7318ba05402297)]
    fn native_be7318ba05402297(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_be7318ba05402297"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be7318ba05402297(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE7318BA05402297,
        GROUP_NAME,
        "count_rust_m_s_class_s_be7318ba05402297"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be7318ba05402297)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be7318ba05402297)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be7318ba05402297)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be7318ba05402297)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be7318ba05402297)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be7318ba05402297)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be7318ba05402297)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be7318ba05402297)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be7318ba05402297)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be7318ba05402297)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be7318ba05402297)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be7318ba05402297)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be7318ba05402297)]
    fn reference_be7318ba05402297(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be7318ba05402297"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fdf84d7eac2cffef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FDF84D7EAC2CFFEF,
        GROUP_NAME,
        "count_rust_m_s_type_s_fdf84d7eac2cffef"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fdf84d7eac2cffef)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fdf84d7eac2cffef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fdf84d7eac2cffef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fdf84d7eac2cffef)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fdf84d7eac2cffef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fdf84d7eac2cffef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fdf84d7eac2cffef)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fdf84d7eac2cffef)]
    #[bench::space_run(args = (8usize), setup = setup_native_fdf84d7eac2cffef)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fdf84d7eac2cffef)]
    #[bench::alternating(args = (10usize), setup = setup_native_fdf84d7eac2cffef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fdf84d7eac2cffef)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fdf84d7eac2cffef)]
    fn native_fdf84d7eac2cffef(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fdf84d7eac2cffef"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fdf84d7eac2cffef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FDF84D7EAC2CFFEF,
        GROUP_NAME,
        "count_rust_m_s_type_s_fdf84d7eac2cffef"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fdf84d7eac2cffef)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fdf84d7eac2cffef)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fdf84d7eac2cffef)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fdf84d7eac2cffef)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fdf84d7eac2cffef)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fdf84d7eac2cffef)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fdf84d7eac2cffef)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fdf84d7eac2cffef)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fdf84d7eac2cffef)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fdf84d7eac2cffef)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fdf84d7eac2cffef)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fdf84d7eac2cffef)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fdf84d7eac2cffef)]
    fn reference_fdf84d7eac2cffef(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fdf84d7eac2cffef"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9902c44bea38778d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_9902C44BEA38778D, GROUP_NAME, "count_rust_m_s_9902c44bea38778d")]
    #[bench::empty(args = (0usize), setup = setup_native_9902c44bea38778d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9902c44bea38778d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9902c44bea38778d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9902c44bea38778d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9902c44bea38778d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9902c44bea38778d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9902c44bea38778d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9902c44bea38778d)]
    #[bench::space_run(args = (8usize), setup = setup_native_9902c44bea38778d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9902c44bea38778d)]
    #[bench::alternating(args = (10usize), setup = setup_native_9902c44bea38778d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9902c44bea38778d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9902c44bea38778d)]
    fn native_9902c44bea38778d(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9902c44bea38778d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9902c44bea38778d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9902C44BEA38778D,
        GROUP_NAME,
        "count_rust_m_s_9902c44bea38778d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9902c44bea38778d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9902c44bea38778d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9902c44bea38778d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9902c44bea38778d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9902c44bea38778d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9902c44bea38778d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9902c44bea38778d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9902c44bea38778d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9902c44bea38778d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9902c44bea38778d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9902c44bea38778d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9902c44bea38778d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9902c44bea38778d)]
    fn reference_9902c44bea38778d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9902c44bea38778d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fa6d8f4e891eff06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_FA6D8F4E891EFF06, GROUP_NAME, "count_rust_m_s_fa6d8f4e891eff06")]
    #[bench::empty(args = (0usize), setup = setup_native_fa6d8f4e891eff06)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fa6d8f4e891eff06)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fa6d8f4e891eff06)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fa6d8f4e891eff06)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fa6d8f4e891eff06)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fa6d8f4e891eff06)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fa6d8f4e891eff06)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fa6d8f4e891eff06)]
    #[bench::space_run(args = (8usize), setup = setup_native_fa6d8f4e891eff06)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fa6d8f4e891eff06)]
    #[bench::alternating(args = (10usize), setup = setup_native_fa6d8f4e891eff06)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fa6d8f4e891eff06)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fa6d8f4e891eff06)]
    fn native_fa6d8f4e891eff06(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fa6d8f4e891eff06"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa6d8f4e891eff06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA6D8F4E891EFF06,
        GROUP_NAME,
        "count_rust_m_s_fa6d8f4e891eff06"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa6d8f4e891eff06)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa6d8f4e891eff06)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa6d8f4e891eff06)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa6d8f4e891eff06)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa6d8f4e891eff06)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa6d8f4e891eff06)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa6d8f4e891eff06)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa6d8f4e891eff06)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa6d8f4e891eff06)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa6d8f4e891eff06)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa6d8f4e891eff06)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa6d8f4e891eff06)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa6d8f4e891eff06)]
    fn reference_fa6d8f4e891eff06(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa6d8f4e891eff06"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0116f9a73af17783(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0116F9A73AF17783,
        GROUP_NAME,
        "count_rust_m_s_name_s_0116f9a73af17783"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0116f9a73af17783)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0116f9a73af17783)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0116f9a73af17783)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0116f9a73af17783)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0116f9a73af17783)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0116f9a73af17783)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0116f9a73af17783)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0116f9a73af17783)]
    #[bench::space_run(args = (8usize), setup = setup_native_0116f9a73af17783)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0116f9a73af17783)]
    #[bench::alternating(args = (10usize), setup = setup_native_0116f9a73af17783)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0116f9a73af17783)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0116f9a73af17783)]
    fn native_0116f9a73af17783(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0116f9a73af17783"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0116f9a73af17783(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0116F9A73AF17783,
        GROUP_NAME,
        "count_rust_m_s_name_s_0116f9a73af17783"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0116f9a73af17783)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0116f9a73af17783)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0116f9a73af17783)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0116f9a73af17783)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0116f9a73af17783)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0116f9a73af17783)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0116f9a73af17783)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0116f9a73af17783)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0116f9a73af17783)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0116f9a73af17783)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0116f9a73af17783)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0116f9a73af17783)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0116f9a73af17783)]
    fn reference_0116f9a73af17783(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0116f9a73af17783"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f9cf9414c6070582(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F9CF9414C6070582,
        GROUP_NAME,
        "count_rust_m_s_version_s_f9cf9414c6070582"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f9cf9414c6070582)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f9cf9414c6070582)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f9cf9414c6070582)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f9cf9414c6070582)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f9cf9414c6070582)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f9cf9414c6070582)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f9cf9414c6070582)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f9cf9414c6070582)]
    #[bench::space_run(args = (8usize), setup = setup_native_f9cf9414c6070582)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f9cf9414c6070582)]
    #[bench::alternating(args = (10usize), setup = setup_native_f9cf9414c6070582)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f9cf9414c6070582)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f9cf9414c6070582)]
    fn native_f9cf9414c6070582(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f9cf9414c6070582"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f9cf9414c6070582(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F9CF9414C6070582,
        GROUP_NAME,
        "count_rust_m_s_version_s_f9cf9414c6070582"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f9cf9414c6070582)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f9cf9414c6070582)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f9cf9414c6070582)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f9cf9414c6070582)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f9cf9414c6070582)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f9cf9414c6070582)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f9cf9414c6070582)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f9cf9414c6070582)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f9cf9414c6070582)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f9cf9414c6070582)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f9cf9414c6070582)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f9cf9414c6070582)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f9cf9414c6070582)]
    fn reference_f9cf9414c6070582(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f9cf9414c6070582"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ca338e1fcfb47763(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CA338E1FCFB47763,
        GROUP_NAME,
        "count_rust_m_s_version_s_ca338e1fcfb47763"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ca338e1fcfb47763)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ca338e1fcfb47763)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ca338e1fcfb47763)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ca338e1fcfb47763)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ca338e1fcfb47763)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ca338e1fcfb47763)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ca338e1fcfb47763)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ca338e1fcfb47763)]
    #[bench::space_run(args = (8usize), setup = setup_native_ca338e1fcfb47763)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ca338e1fcfb47763)]
    #[bench::alternating(args = (10usize), setup = setup_native_ca338e1fcfb47763)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ca338e1fcfb47763)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ca338e1fcfb47763)]
    fn native_ca338e1fcfb47763(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ca338e1fcfb47763"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca338e1fcfb47763(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA338E1FCFB47763,
        GROUP_NAME,
        "count_rust_m_s_version_s_ca338e1fcfb47763"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca338e1fcfb47763)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca338e1fcfb47763)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca338e1fcfb47763)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca338e1fcfb47763)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca338e1fcfb47763)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca338e1fcfb47763)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca338e1fcfb47763)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca338e1fcfb47763)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca338e1fcfb47763)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca338e1fcfb47763)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca338e1fcfb47763)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca338e1fcfb47763)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca338e1fcfb47763)]
    fn reference_ca338e1fcfb47763(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca338e1fcfb47763"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4b63a2747903df8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4B63A2747903DF8C,
        GROUP_NAME,
        "count_rust_m_s_source_config_4b63a2747903df8c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4b63a2747903df8c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4b63a2747903df8c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4b63a2747903df8c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4b63a2747903df8c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4b63a2747903df8c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4b63a2747903df8c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4b63a2747903df8c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4b63a2747903df8c)]
    #[bench::space_run(args = (8usize), setup = setup_native_4b63a2747903df8c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4b63a2747903df8c)]
    #[bench::alternating(args = (10usize), setup = setup_native_4b63a2747903df8c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4b63a2747903df8c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4b63a2747903df8c)]
    fn native_4b63a2747903df8c(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4b63a2747903df8c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4b63a2747903df8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4B63A2747903DF8C,
        GROUP_NAME,
        "count_rust_m_s_source_config_4b63a2747903df8c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4b63a2747903df8c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4b63a2747903df8c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4b63a2747903df8c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4b63a2747903df8c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4b63a2747903df8c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4b63a2747903df8c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4b63a2747903df8c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4b63a2747903df8c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4b63a2747903df8c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4b63a2747903df8c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4b63a2747903df8c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4b63a2747903df8c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4b63a2747903df8c)]
    fn reference_4b63a2747903df8c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4b63a2747903df8c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f533f7b89a263ee7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F533F7B89A263EE7,
        GROUP_NAME,
        "count_rust_m_version_s_p_f533f7b89a263ee7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f533f7b89a263ee7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f533f7b89a263ee7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f533f7b89a263ee7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f533f7b89a263ee7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f533f7b89a263ee7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f533f7b89a263ee7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f533f7b89a263ee7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f533f7b89a263ee7)]
    #[bench::space_run(args = (8usize), setup = setup_native_f533f7b89a263ee7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f533f7b89a263ee7)]
    #[bench::alternating(args = (10usize), setup = setup_native_f533f7b89a263ee7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f533f7b89a263ee7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f533f7b89a263ee7)]
    fn native_f533f7b89a263ee7(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f533f7b89a263ee7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f533f7b89a263ee7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F533F7B89A263EE7,
        GROUP_NAME,
        "count_rust_m_version_s_p_f533f7b89a263ee7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f533f7b89a263ee7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f533f7b89a263ee7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f533f7b89a263ee7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f533f7b89a263ee7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f533f7b89a263ee7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f533f7b89a263ee7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f533f7b89a263ee7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f533f7b89a263ee7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f533f7b89a263ee7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f533f7b89a263ee7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f533f7b89a263ee7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f533f7b89a263ee7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f533f7b89a263ee7)]
    fn reference_f533f7b89a263ee7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f533f7b89a263ee7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2034908c817bc2b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2034908C817BC2B8,
        GROUP_NAME,
        "count_rust_m_version_s_s_2034908c817bc2b8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2034908c817bc2b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2034908c817bc2b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2034908c817bc2b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2034908c817bc2b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2034908c817bc2b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2034908c817bc2b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2034908c817bc2b8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2034908c817bc2b8)]
    #[bench::space_run(args = (8usize), setup = setup_native_2034908c817bc2b8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2034908c817bc2b8)]
    #[bench::alternating(args = (10usize), setup = setup_native_2034908c817bc2b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2034908c817bc2b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2034908c817bc2b8)]
    fn native_2034908c817bc2b8(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2034908c817bc2b8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2034908c817bc2b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2034908C817BC2B8,
        GROUP_NAME,
        "count_rust_m_version_s_s_2034908c817bc2b8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2034908c817bc2b8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2034908c817bc2b8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2034908c817bc2b8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2034908c817bc2b8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2034908c817bc2b8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2034908c817bc2b8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2034908c817bc2b8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2034908c817bc2b8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2034908c817bc2b8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2034908c817bc2b8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2034908c817bc2b8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2034908c817bc2b8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2034908c817bc2b8)]
    fn reference_2034908c817bc2b8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2034908c817bc2b8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5f5dd454e89e6f6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5F5DD454E89E6F6F,
        GROUP_NAME,
        "count_rust_m_final_answer_s_5f5dd454e89e6f6f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5f5dd454e89e6f6f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5f5dd454e89e6f6f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5f5dd454e89e6f6f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5f5dd454e89e6f6f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5f5dd454e89e6f6f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5f5dd454e89e6f6f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5f5dd454e89e6f6f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5f5dd454e89e6f6f)]
    #[bench::space_run(args = (8usize), setup = setup_native_5f5dd454e89e6f6f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5f5dd454e89e6f6f)]
    #[bench::alternating(args = (10usize), setup = setup_native_5f5dd454e89e6f6f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5f5dd454e89e6f6f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5f5dd454e89e6f6f)]
    fn native_5f5dd454e89e6f6f(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5f5dd454e89e6f6f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5f5dd454e89e6f6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5F5DD454E89E6F6F,
        GROUP_NAME,
        "count_rust_m_final_answer_s_5f5dd454e89e6f6f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5f5dd454e89e6f6f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5f5dd454e89e6f6f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5f5dd454e89e6f6f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5f5dd454e89e6f6f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5f5dd454e89e6f6f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5f5dd454e89e6f6f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5f5dd454e89e6f6f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5f5dd454e89e6f6f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5f5dd454e89e6f6f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5f5dd454e89e6f6f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5f5dd454e89e6f6f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5f5dd454e89e6f6f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5f5dd454e89e6f6f)]
    fn reference_5f5dd454e89e6f6f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5f5dd454e89e6f6f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3f5da83a8eeb5cf1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3F5DA83A8EEB5CF1,
        GROUP_NAME,
        "count_rust_m_action_s_3f5da83a8eeb5cf1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3f5da83a8eeb5cf1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3f5da83a8eeb5cf1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3f5da83a8eeb5cf1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3f5da83a8eeb5cf1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3f5da83a8eeb5cf1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3f5da83a8eeb5cf1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3f5da83a8eeb5cf1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3f5da83a8eeb5cf1)]
    #[bench::space_run(args = (8usize), setup = setup_native_3f5da83a8eeb5cf1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3f5da83a8eeb5cf1)]
    #[bench::alternating(args = (10usize), setup = setup_native_3f5da83a8eeb5cf1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3f5da83a8eeb5cf1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3f5da83a8eeb5cf1)]
    fn native_3f5da83a8eeb5cf1(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3f5da83a8eeb5cf1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3f5da83a8eeb5cf1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3F5DA83A8EEB5CF1,
        GROUP_NAME,
        "count_rust_m_action_s_3f5da83a8eeb5cf1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3f5da83a8eeb5cf1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3f5da83a8eeb5cf1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3f5da83a8eeb5cf1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3f5da83a8eeb5cf1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3f5da83a8eeb5cf1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3f5da83a8eeb5cf1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3f5da83a8eeb5cf1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3f5da83a8eeb5cf1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3f5da83a8eeb5cf1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3f5da83a8eeb5cf1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3f5da83a8eeb5cf1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3f5da83a8eeb5cf1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3f5da83a8eeb5cf1)]
    fn reference_3f5da83a8eeb5cf1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3f5da83a8eeb5cf1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8588d5d538041061(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8588D5D538041061,
        GROUP_NAME,
        "count_rust_m_action_input_s_8588d5d538041061"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8588d5d538041061)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8588d5d538041061)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8588d5d538041061)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8588d5d538041061)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8588d5d538041061)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8588d5d538041061)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8588d5d538041061)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8588d5d538041061)]
    #[bench::space_run(args = (8usize), setup = setup_native_8588d5d538041061)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8588d5d538041061)]
    #[bench::alternating(args = (10usize), setup = setup_native_8588d5d538041061)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8588d5d538041061)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8588d5d538041061)]
    fn native_8588d5d538041061(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8588d5d538041061"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8588d5d538041061(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8588D5D538041061,
        GROUP_NAME,
        "count_rust_m_action_input_s_8588d5d538041061"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8588d5d538041061)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8588d5d538041061)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8588d5d538041061)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8588d5d538041061)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8588d5d538041061)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8588d5d538041061)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8588d5d538041061)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8588d5d538041061)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8588d5d538041061)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8588d5d538041061)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8588d5d538041061)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8588d5d538041061)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8588d5d538041061)]
    fn reference_8588d5d538041061(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8588d5d538041061"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d56375b9922c39af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D56375B9922C39AF,
        GROUP_NAME,
        "count_rust_m_differential_revision_n_d56375b9922c39af"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d56375b9922c39af)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d56375b9922c39af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d56375b9922c39af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d56375b9922c39af)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d56375b9922c39af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d56375b9922c39af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d56375b9922c39af)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d56375b9922c39af)]
    #[bench::space_run(args = (8usize), setup = setup_native_d56375b9922c39af)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d56375b9922c39af)]
    #[bench::alternating(args = (10usize), setup = setup_native_d56375b9922c39af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d56375b9922c39af)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d56375b9922c39af)]
    fn native_d56375b9922c39af(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d56375b9922c39af"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d56375b9922c39af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D56375B9922C39AF,
        GROUP_NAME,
        "count_rust_m_differential_revision_n_d56375b9922c39af"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d56375b9922c39af)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d56375b9922c39af)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d56375b9922c39af)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d56375b9922c39af)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d56375b9922c39af)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d56375b9922c39af)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d56375b9922c39af)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d56375b9922c39af)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d56375b9922c39af)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d56375b9922c39af)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d56375b9922c39af)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d56375b9922c39af)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d56375b9922c39af)]
    fn reference_d56375b9922c39af(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d56375b9922c39af"
        );
        std::hint::black_box(result)
    }
    fn setup_native_adf428bb9e473e8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ADF428BB9E473E8B,
        GROUP_NAME,
        "count_rust_m_version_s_s_adf428bb9e473e8b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_adf428bb9e473e8b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_adf428bb9e473e8b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_adf428bb9e473e8b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_adf428bb9e473e8b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_adf428bb9e473e8b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_adf428bb9e473e8b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_adf428bb9e473e8b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_adf428bb9e473e8b)]
    #[bench::space_run(args = (8usize), setup = setup_native_adf428bb9e473e8b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_adf428bb9e473e8b)]
    #[bench::alternating(args = (10usize), setup = setup_native_adf428bb9e473e8b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_adf428bb9e473e8b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_adf428bb9e473e8b)]
    fn native_adf428bb9e473e8b(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_adf428bb9e473e8b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_adf428bb9e473e8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ADF428BB9E473E8B,
        GROUP_NAME,
        "count_rust_m_version_s_s_adf428bb9e473e8b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_adf428bb9e473e8b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_adf428bb9e473e8b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_adf428bb9e473e8b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_adf428bb9e473e8b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_adf428bb9e473e8b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_adf428bb9e473e8b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_adf428bb9e473e8b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_adf428bb9e473e8b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_adf428bb9e473e8b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_adf428bb9e473e8b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_adf428bb9e473e8b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_adf428bb9e473e8b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_adf428bb9e473e8b)]
    fn reference_adf428bb9e473e8b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_adf428bb9e473e8b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_afb767adc96df86d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AFB767ADC96DF86D,
        GROUP_NAME,
        "count_rust_m_0_2_afb767adc96df86d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_afb767adc96df86d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_afb767adc96df86d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_afb767adc96df86d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_afb767adc96df86d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_afb767adc96df86d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_afb767adc96df86d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_afb767adc96df86d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_afb767adc96df86d)]
    #[bench::space_run(args = (8usize), setup = setup_native_afb767adc96df86d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_afb767adc96df86d)]
    #[bench::alternating(args = (10usize), setup = setup_native_afb767adc96df86d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_afb767adc96df86d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_afb767adc96df86d)]
    fn native_afb767adc96df86d(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_afb767adc96df86d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_afb767adc96df86d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AFB767ADC96DF86D,
        GROUP_NAME,
        "count_rust_m_0_2_afb767adc96df86d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_afb767adc96df86d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_afb767adc96df86d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_afb767adc96df86d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_afb767adc96df86d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_afb767adc96df86d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_afb767adc96df86d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_afb767adc96df86d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_afb767adc96df86d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_afb767adc96df86d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_afb767adc96df86d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_afb767adc96df86d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_afb767adc96df86d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_afb767adc96df86d)]
    fn reference_afb767adc96df86d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_afb767adc96df86d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1309f7f53bb1ddc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1309F7F53BB1DDC5,
        GROUP_NAME,
        "count_rust_m_un_restrict_n_1309f7f53bb1ddc5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1309f7f53bb1ddc5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1309f7f53bb1ddc5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1309f7f53bb1ddc5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1309f7f53bb1ddc5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1309f7f53bb1ddc5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1309f7f53bb1ddc5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1309f7f53bb1ddc5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1309f7f53bb1ddc5)]
    #[bench::space_run(args = (8usize), setup = setup_native_1309f7f53bb1ddc5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1309f7f53bb1ddc5)]
    #[bench::alternating(args = (10usize), setup = setup_native_1309f7f53bb1ddc5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1309f7f53bb1ddc5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1309f7f53bb1ddc5)]
    fn native_1309f7f53bb1ddc5(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1309f7f53bb1ddc5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1309f7f53bb1ddc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1309F7F53BB1DDC5,
        GROUP_NAME,
        "count_rust_m_un_restrict_n_1309f7f53bb1ddc5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1309f7f53bb1ddc5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1309f7f53bb1ddc5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1309f7f53bb1ddc5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1309f7f53bb1ddc5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1309f7f53bb1ddc5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1309f7f53bb1ddc5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1309f7f53bb1ddc5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1309f7f53bb1ddc5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1309f7f53bb1ddc5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1309f7f53bb1ddc5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1309f7f53bb1ddc5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1309f7f53bb1ddc5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1309f7f53bb1ddc5)]
    fn reference_1309f7f53bb1ddc5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1309f7f53bb1ddc5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8e26bc38121fd343(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8E26BC38121FD343,
        GROUP_NAME,
        "count_rust_i_b_token_s_8e26bc38121fd343"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8e26bc38121fd343)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8e26bc38121fd343)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8e26bc38121fd343)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8e26bc38121fd343)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8e26bc38121fd343)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8e26bc38121fd343)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8e26bc38121fd343)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8e26bc38121fd343)]
    #[bench::space_run(args = (8usize), setup = setup_native_8e26bc38121fd343)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8e26bc38121fd343)]
    #[bench::alternating(args = (10usize), setup = setup_native_8e26bc38121fd343)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8e26bc38121fd343)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8e26bc38121fd343)]
    fn native_8e26bc38121fd343(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8e26bc38121fd343"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8e26bc38121fd343(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8E26BC38121FD343,
        GROUP_NAME,
        "count_rust_i_b_token_s_8e26bc38121fd343"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8e26bc38121fd343)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8e26bc38121fd343)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8e26bc38121fd343)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8e26bc38121fd343)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8e26bc38121fd343)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8e26bc38121fd343)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8e26bc38121fd343)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8e26bc38121fd343)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8e26bc38121fd343)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8e26bc38121fd343)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8e26bc38121fd343)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8e26bc38121fd343)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8e26bc38121fd343)]
    fn reference_8e26bc38121fd343(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8e26bc38121fd343"
        );
        std::hint::black_box(result)
    }
    fn setup_native_75754baf436e92eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_75754BAF436E92EB,
        GROUP_NAME,
        "count_rust_b_a_za_z_75754baf436e92eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_75754baf436e92eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_75754baf436e92eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_75754baf436e92eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_75754baf436e92eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_75754baf436e92eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_75754baf436e92eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_75754baf436e92eb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_75754baf436e92eb)]
    #[bench::space_run(args = (8usize), setup = setup_native_75754baf436e92eb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_75754baf436e92eb)]
    #[bench::alternating(args = (10usize), setup = setup_native_75754baf436e92eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_75754baf436e92eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_75754baf436e92eb)]
    fn native_75754baf436e92eb(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_75754baf436e92eb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_75754baf436e92eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_75754BAF436E92EB,
        GROUP_NAME,
        "count_rust_b_a_za_z_75754baf436e92eb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_75754baf436e92eb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_75754baf436e92eb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_75754baf436e92eb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_75754baf436e92eb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_75754baf436e92eb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_75754baf436e92eb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_75754baf436e92eb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_75754baf436e92eb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_75754baf436e92eb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_75754baf436e92eb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_75754baf436e92eb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_75754baf436e92eb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_75754baf436e92eb)]
    fn reference_75754baf436e92eb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_75754baf436e92eb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_33c22f75634ccd6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_33C22F75634CCD6B,
        GROUP_NAME,
        "count_rust_b_a_z_d_33c22f75634ccd6b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_33c22f75634ccd6b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_33c22f75634ccd6b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_33c22f75634ccd6b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_33c22f75634ccd6b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_33c22f75634ccd6b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_33c22f75634ccd6b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_33c22f75634ccd6b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_33c22f75634ccd6b)]
    #[bench::space_run(args = (8usize), setup = setup_native_33c22f75634ccd6b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_33c22f75634ccd6b)]
    #[bench::alternating(args = (10usize), setup = setup_native_33c22f75634ccd6b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_33c22f75634ccd6b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_33c22f75634ccd6b)]
    fn native_33c22f75634ccd6b(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_33c22f75634ccd6b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_33c22f75634ccd6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_33C22F75634CCD6B,
        GROUP_NAME,
        "count_rust_b_a_z_d_33c22f75634ccd6b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_33c22f75634ccd6b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_33c22f75634ccd6b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_33c22f75634ccd6b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_33c22f75634ccd6b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_33c22f75634ccd6b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_33c22f75634ccd6b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_33c22f75634ccd6b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_33c22f75634ccd6b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_33c22f75634ccd6b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_33c22f75634ccd6b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_33c22f75634ccd6b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_33c22f75634ccd6b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_33c22f75634ccd6b)]
    fn reference_33c22f75634ccd6b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_33c22f75634ccd6b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1fcd307c7ff254f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1FCD307C7FF254F9,
        GROUP_NAME,
        "count_rust_i_b_a_za_1fcd307c7ff254f9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1fcd307c7ff254f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1fcd307c7ff254f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1fcd307c7ff254f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1fcd307c7ff254f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1fcd307c7ff254f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1fcd307c7ff254f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1fcd307c7ff254f9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1fcd307c7ff254f9)]
    #[bench::space_run(args = (8usize), setup = setup_native_1fcd307c7ff254f9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1fcd307c7ff254f9)]
    #[bench::alternating(args = (10usize), setup = setup_native_1fcd307c7ff254f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1fcd307c7ff254f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1fcd307c7ff254f9)]
    fn native_1fcd307c7ff254f9(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1fcd307c7ff254f9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1fcd307c7ff254f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1FCD307C7FF254F9,
        GROUP_NAME,
        "count_rust_i_b_a_za_1fcd307c7ff254f9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1fcd307c7ff254f9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1fcd307c7ff254f9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1fcd307c7ff254f9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1fcd307c7ff254f9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1fcd307c7ff254f9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1fcd307c7ff254f9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1fcd307c7ff254f9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1fcd307c7ff254f9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1fcd307c7ff254f9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1fcd307c7ff254f9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1fcd307c7ff254f9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1fcd307c7ff254f9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1fcd307c7ff254f9)]
    fn reference_1fcd307c7ff254f9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1fcd307c7ff254f9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f717ee92da85e56b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F717EE92DA85E56B,
        GROUP_NAME,
        "count_rust_i_b_abceghj_nprstvxy_f717ee92da85e56b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f717ee92da85e56b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f717ee92da85e56b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f717ee92da85e56b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f717ee92da85e56b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f717ee92da85e56b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f717ee92da85e56b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f717ee92da85e56b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f717ee92da85e56b)]
    #[bench::space_run(args = (8usize), setup = setup_native_f717ee92da85e56b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f717ee92da85e56b)]
    #[bench::alternating(args = (10usize), setup = setup_native_f717ee92da85e56b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f717ee92da85e56b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f717ee92da85e56b)]
    fn native_f717ee92da85e56b(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f717ee92da85e56b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f717ee92da85e56b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F717EE92DA85E56B,
        GROUP_NAME,
        "count_rust_i_b_abceghj_nprstvxy_f717ee92da85e56b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f717ee92da85e56b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f717ee92da85e56b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f717ee92da85e56b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f717ee92da85e56b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f717ee92da85e56b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f717ee92da85e56b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f717ee92da85e56b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f717ee92da85e56b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f717ee92da85e56b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f717ee92da85e56b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f717ee92da85e56b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f717ee92da85e56b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f717ee92da85e56b)]
    fn reference_f717ee92da85e56b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f717ee92da85e56b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_11669760cef2969f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_11669760CEF2969F,
        GROUP_NAME,
        "count_rust_b_d_d_b_11669760cef2969f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_11669760cef2969f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_11669760cef2969f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_11669760cef2969f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_11669760cef2969f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_11669760cef2969f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_11669760cef2969f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_11669760cef2969f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_11669760cef2969f)]
    #[bench::space_run(args = (8usize), setup = setup_native_11669760cef2969f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_11669760cef2969f)]
    #[bench::alternating(args = (10usize), setup = setup_native_11669760cef2969f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_11669760cef2969f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_11669760cef2969f)]
    fn native_11669760cef2969f(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_11669760cef2969f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_11669760cef2969f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_11669760CEF2969F,
        GROUP_NAME,
        "count_rust_b_d_d_b_11669760cef2969f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_11669760cef2969f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_11669760cef2969f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_11669760cef2969f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_11669760cef2969f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_11669760cef2969f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_11669760cef2969f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_11669760cef2969f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_11669760cef2969f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_11669760cef2969f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_11669760cef2969f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_11669760cef2969f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_11669760cef2969f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_11669760cef2969f)]
    fn reference_11669760cef2969f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_11669760cef2969f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_18fb08885c09f488(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_18FB08885C09F488,
        GROUP_NAME,
        "count_rust_b_d_1_2_18fb08885c09f488"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_18fb08885c09f488)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_18fb08885c09f488)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_18fb08885c09f488)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_18fb08885c09f488)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_18fb08885c09f488)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_18fb08885c09f488)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_18fb08885c09f488)]
    #[bench::zero_run(args = (7usize), setup = setup_native_18fb08885c09f488)]
    #[bench::space_run(args = (8usize), setup = setup_native_18fb08885c09f488)]
    #[bench::newline_run(args = (9usize), setup = setup_native_18fb08885c09f488)]
    #[bench::alternating(args = (10usize), setup = setup_native_18fb08885c09f488)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_18fb08885c09f488)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_18fb08885c09f488)]
    fn native_18fb08885c09f488(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_18fb08885c09f488"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_18fb08885c09f488(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_18FB08885C09F488,
        GROUP_NAME,
        "count_rust_b_d_1_2_18fb08885c09f488"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_18fb08885c09f488)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_18fb08885c09f488)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_18fb08885c09f488)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_18fb08885c09f488)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_18fb08885c09f488)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_18fb08885c09f488)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_18fb08885c09f488)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_18fb08885c09f488)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_18fb08885c09f488)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_18fb08885c09f488)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_18fb08885c09f488)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_18fb08885c09f488)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_18fb08885c09f488)]
    fn reference_18fb08885c09f488(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_18fb08885c09f488"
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
                criterion::BenchmarkId::new(NATIVE_3C816E0B6AFC1A28.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3c816e0b6afc1a28(regime);
                    bencher.iter(|| native_3c816e0b6afc1a28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3C816E0B6AFC1A28.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3c816e0b6afc1a28(regime);
                    bencher.iter(|| reference_3c816e0b6afc1a28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_961AE908CE1D21BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_961ae908ce1d21be(regime);
                    bencher.iter(|| native_961ae908ce1d21be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_961AE908CE1D21BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_961ae908ce1d21be(regime);
                    bencher.iter(|| reference_961ae908ce1d21be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F38AB5C3FD112360.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f38ab5c3fd112360(regime);
                    bencher.iter(|| native_f38ab5c3fd112360(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F38AB5C3FD112360.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f38ab5c3fd112360(regime);
                    bencher.iter(|| reference_f38ab5c3fd112360(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0B47CDC6E9346D97.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0b47cdc6e9346d97(regime);
                    bencher.iter(|| native_0b47cdc6e9346d97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0B47CDC6E9346D97.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0b47cdc6e9346d97(regime);
                    bencher.iter(|| reference_0b47cdc6e9346d97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_78D7B8C12AD54B8C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_78d7b8c12ad54b8c(regime);
                    bencher.iter(|| native_78d7b8c12ad54b8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_78D7B8C12AD54B8C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_78d7b8c12ad54b8c(regime);
                    bencher.iter(|| reference_78d7b8c12ad54b8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6B130B9FF2ECED11.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6b130b9ff2eced11(regime);
                    bencher.iter(|| native_6b130b9ff2eced11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6B130B9FF2ECED11.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6b130b9ff2eced11(regime);
                    bencher.iter(|| reference_6b130b9ff2eced11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9944EAA0EC61ABE7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9944eaa0ec61abe7(regime);
                    bencher.iter(|| native_9944eaa0ec61abe7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9944EAA0EC61ABE7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9944eaa0ec61abe7(regime);
                    bencher.iter(|| reference_9944eaa0ec61abe7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_95CCD7AA3988D82F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_95ccd7aa3988d82f(regime);
                    bencher.iter(|| native_95ccd7aa3988d82f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_95CCD7AA3988D82F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_95ccd7aa3988d82f(regime);
                    bencher.iter(|| reference_95ccd7aa3988d82f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BE7318BA05402297.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_be7318ba05402297(regime);
                    bencher.iter(|| native_be7318ba05402297(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE7318BA05402297.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be7318ba05402297(regime);
                    bencher.iter(|| reference_be7318ba05402297(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FDF84D7EAC2CFFEF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fdf84d7eac2cffef(regime);
                    bencher.iter(|| native_fdf84d7eac2cffef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FDF84D7EAC2CFFEF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fdf84d7eac2cffef(regime);
                    bencher.iter(|| reference_fdf84d7eac2cffef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9902C44BEA38778D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9902c44bea38778d(regime);
                    bencher.iter(|| native_9902c44bea38778d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9902C44BEA38778D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9902c44bea38778d(regime);
                    bencher.iter(|| reference_9902c44bea38778d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FA6D8F4E891EFF06.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fa6d8f4e891eff06(regime);
                    bencher.iter(|| native_fa6d8f4e891eff06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA6D8F4E891EFF06.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa6d8f4e891eff06(regime);
                    bencher.iter(|| reference_fa6d8f4e891eff06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0116F9A73AF17783.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0116f9a73af17783(regime);
                    bencher.iter(|| native_0116f9a73af17783(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0116F9A73AF17783.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0116f9a73af17783(regime);
                    bencher.iter(|| reference_0116f9a73af17783(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F9CF9414C6070582.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f9cf9414c6070582(regime);
                    bencher.iter(|| native_f9cf9414c6070582(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F9CF9414C6070582.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f9cf9414c6070582(regime);
                    bencher.iter(|| reference_f9cf9414c6070582(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CA338E1FCFB47763.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ca338e1fcfb47763(regime);
                    bencher.iter(|| native_ca338e1fcfb47763(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA338E1FCFB47763.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca338e1fcfb47763(regime);
                    bencher.iter(|| reference_ca338e1fcfb47763(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4B63A2747903DF8C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4b63a2747903df8c(regime);
                    bencher.iter(|| native_4b63a2747903df8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4B63A2747903DF8C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4b63a2747903df8c(regime);
                    bencher.iter(|| reference_4b63a2747903df8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F533F7B89A263EE7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f533f7b89a263ee7(regime);
                    bencher.iter(|| native_f533f7b89a263ee7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F533F7B89A263EE7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f533f7b89a263ee7(regime);
                    bencher.iter(|| reference_f533f7b89a263ee7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2034908C817BC2B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2034908c817bc2b8(regime);
                    bencher.iter(|| native_2034908c817bc2b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2034908C817BC2B8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2034908c817bc2b8(regime);
                    bencher.iter(|| reference_2034908c817bc2b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5F5DD454E89E6F6F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5f5dd454e89e6f6f(regime);
                    bencher.iter(|| native_5f5dd454e89e6f6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5F5DD454E89E6F6F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5f5dd454e89e6f6f(regime);
                    bencher.iter(|| reference_5f5dd454e89e6f6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3F5DA83A8EEB5CF1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3f5da83a8eeb5cf1(regime);
                    bencher.iter(|| native_3f5da83a8eeb5cf1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3F5DA83A8EEB5CF1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3f5da83a8eeb5cf1(regime);
                    bencher.iter(|| reference_3f5da83a8eeb5cf1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8588D5D538041061.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8588d5d538041061(regime);
                    bencher.iter(|| native_8588d5d538041061(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8588D5D538041061.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8588d5d538041061(regime);
                    bencher.iter(|| reference_8588d5d538041061(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D56375B9922C39AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d56375b9922c39af(regime);
                    bencher.iter(|| native_d56375b9922c39af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D56375B9922C39AF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d56375b9922c39af(regime);
                    bencher.iter(|| reference_d56375b9922c39af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ADF428BB9E473E8B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_adf428bb9e473e8b(regime);
                    bencher.iter(|| native_adf428bb9e473e8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ADF428BB9E473E8B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_adf428bb9e473e8b(regime);
                    bencher.iter(|| reference_adf428bb9e473e8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AFB767ADC96DF86D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_afb767adc96df86d(regime);
                    bencher.iter(|| native_afb767adc96df86d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AFB767ADC96DF86D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_afb767adc96df86d(regime);
                    bencher.iter(|| reference_afb767adc96df86d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1309F7F53BB1DDC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1309f7f53bb1ddc5(regime);
                    bencher.iter(|| native_1309f7f53bb1ddc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1309F7F53BB1DDC5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1309f7f53bb1ddc5(regime);
                    bencher.iter(|| reference_1309f7f53bb1ddc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8E26BC38121FD343.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8e26bc38121fd343(regime);
                    bencher.iter(|| native_8e26bc38121fd343(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8E26BC38121FD343.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8e26bc38121fd343(regime);
                    bencher.iter(|| reference_8e26bc38121fd343(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_75754BAF436E92EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_75754baf436e92eb(regime);
                    bencher.iter(|| native_75754baf436e92eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_75754BAF436E92EB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_75754baf436e92eb(regime);
                    bencher.iter(|| reference_75754baf436e92eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_33C22F75634CCD6B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_33c22f75634ccd6b(regime);
                    bencher.iter(|| native_33c22f75634ccd6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_33C22F75634CCD6B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_33c22f75634ccd6b(regime);
                    bencher.iter(|| reference_33c22f75634ccd6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1FCD307C7FF254F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1fcd307c7ff254f9(regime);
                    bencher.iter(|| native_1fcd307c7ff254f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1FCD307C7FF254F9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1fcd307c7ff254f9(regime);
                    bencher.iter(|| reference_1fcd307c7ff254f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F717EE92DA85E56B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f717ee92da85e56b(regime);
                    bencher.iter(|| native_f717ee92da85e56b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F717EE92DA85E56B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f717ee92da85e56b(regime);
                    bencher.iter(|| reference_f717ee92da85e56b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_11669760CEF2969F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_11669760cef2969f(regime);
                    bencher.iter(|| native_11669760cef2969f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_11669760CEF2969F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_11669760cef2969f(regime);
                    bencher.iter(|| reference_11669760cef2969f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_18FB08885C09F488.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_18fb08885c09f488(regime);
                    bencher.iter(|| native_18fb08885c09f488(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_18FB08885C09F488.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_18fb08885c09f488(regime);
                    bencher.iter(|| reference_18fb08885c09f488(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_3C816E0B6AFC1A28 , REFERENCE_3C816E0B6AFC1A28 , NATIVE_961AE908CE1D21BE , REFERENCE_961AE908CE1D21BE , NATIVE_F38AB5C3FD112360 , REFERENCE_F38AB5C3FD112360 , NATIVE_0B47CDC6E9346D97 , REFERENCE_0B47CDC6E9346D97 , NATIVE_78D7B8C12AD54B8C , REFERENCE_78D7B8C12AD54B8C , NATIVE_6B130B9FF2ECED11 , REFERENCE_6B130B9FF2ECED11 , NATIVE_9944EAA0EC61ABE7 , REFERENCE_9944EAA0EC61ABE7 , NATIVE_95CCD7AA3988D82F , REFERENCE_95CCD7AA3988D82F , NATIVE_BE7318BA05402297 , REFERENCE_BE7318BA05402297 , NATIVE_FDF84D7EAC2CFFEF , REFERENCE_FDF84D7EAC2CFFEF , NATIVE_9902C44BEA38778D , REFERENCE_9902C44BEA38778D , NATIVE_FA6D8F4E891EFF06 , REFERENCE_FA6D8F4E891EFF06 , NATIVE_0116F9A73AF17783 , REFERENCE_0116F9A73AF17783 , NATIVE_F9CF9414C6070582 , REFERENCE_F9CF9414C6070582 , NATIVE_CA338E1FCFB47763 , REFERENCE_CA338E1FCFB47763 , NATIVE_4B63A2747903DF8C , REFERENCE_4B63A2747903DF8C , NATIVE_F533F7B89A263EE7 , REFERENCE_F533F7B89A263EE7 , NATIVE_2034908C817BC2B8 , REFERENCE_2034908C817BC2B8 , NATIVE_5F5DD454E89E6F6F , REFERENCE_5F5DD454E89E6F6F , NATIVE_3F5DA83A8EEB5CF1 , REFERENCE_3F5DA83A8EEB5CF1 , NATIVE_8588D5D538041061 , REFERENCE_8588D5D538041061 , NATIVE_D56375B9922C39AF , REFERENCE_D56375B9922C39AF , NATIVE_ADF428BB9E473E8B , REFERENCE_ADF428BB9E473E8B , NATIVE_AFB767ADC96DF86D , REFERENCE_AFB767ADC96DF86D , NATIVE_1309F7F53BB1DDC5 , REFERENCE_1309F7F53BB1DDC5 , NATIVE_8E26BC38121FD343 , REFERENCE_8E26BC38121FD343 , NATIVE_75754BAF436E92EB , REFERENCE_75754BAF436E92EB , NATIVE_33C22F75634CCD6B , REFERENCE_33C22F75634CCD6B , NATIVE_1FCD307C7FF254F9 , REFERENCE_1FCD307C7FF254F9 , NATIVE_F717EE92DA85E56B , REFERENCE_F717EE92DA85E56B , NATIVE_11669760CEF2969F , REFERENCE_11669760CEF2969F , NATIVE_18FB08885C09F488 , REFERENCE_18FB08885C09F488] , } , } ,);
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
