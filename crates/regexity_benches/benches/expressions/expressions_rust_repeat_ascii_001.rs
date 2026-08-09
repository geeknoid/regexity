//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_repeat_ascii_001";
regexity::regex!(Native0, "sk-ant-[A-Za-z0-9\\-_]{16,}", dialect = Rust);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native1, "// INJECT:[A-Za-z0-9_]+", dialect = Rust);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native2, "sk-admin-[A-Za-z0-9\\-_]{12,}", dialect = Rust);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "VAR_[A-Z_]+", dialect = Rust);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "// INJECT_RAW:[A-Za-z0-9_]+", dialect = Rust);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "pk-[a-zA-Z0-9]{20,}", dialect = Rust);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "sk-[a-zA-Z0-9]{20,}", dialect = Rust);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native7, "wrk_[A-Za-z0-9]+", dialect = Rust);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, "smct_[A-Za-z0-9._-]+", dialect = Rust);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "sk-[A-Za-z0-9_-]{20,}", dialect = Rust);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Native10, "__TURBOPACK__[a-zA-Z0-9_$]+__", dialect = Rust);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Native11, ":[a-zA-Z_]+:", dialect = Rust);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "0x[0-9a-f]+\\[alloc[0-9]+\\]<[0-9]+>",
    dialect = Rust
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "AIza[0-9A-Za-z\\-_]{35}", dialect = Rust);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Native14, "AKIA[A-Z0-9]{16}", dialect = Rust);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Native15, "AKIA[0-9A-Z]{16}", dialect = Rust);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, "SK[a-z0-9]{32}", dialect = Rust);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Native17, "/volumes/[a-z0-9]{64}/_data /", dialect = Rust);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Native18,
    "git diff [0-9a-f]{40} [0-9a-f]{40}",
    dialect = Rust
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Native19,
    "https://hooks\\.slack\\.com/services/T[a-zA-Z0-9_]{8}/B[a-zA-Z0-9_]{8}/[a-zA-Z0-9_]{24}",
    dialect = Rust
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Native20, "\\x1b\\[[0-9;]*[a-zA-Z]", dialect = Rust);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Native21, "\\x1b\\[[0-9;]*[A-Za-z]", dialect = Rust);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Native22, "\\x1B\\[[0-?]*[ -/]*[@-~]", dialect = Rust);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Native23, "\\x1b\\[[0-9;?]*[ -/]*[@-~]", dialect = Rust);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Native24, "\\x1B\\[[0-9;]*m", dialect = Rust);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Native25, "WaylandEnable *= *true", dialect = Rust);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Native26, "# *WaylandEnable *= *false", dialect = Rust);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Native27,
    "// OPTIONAL_IMPORT:(\\* as )?[A-Za-z0-9_]+",
    dialect = Rust
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Native28, "www\\.?", dialect = Rust);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Native29, "[ \\t]{2,}", dialect = Rust);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Native30, "[a-z0-9]+", dialect = Rust);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Native31, "\\n{4,}", dialect = Rust);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 14085usize,
        id: "2dbdb1bef5678b15",
        pattern: "sk-ant-[A-Za-z0-9\\-_]{16,}",
        engine: "Rust regex",
        url: "https://github.com/tinyhumansai/openhuman/blob/f86c53b1e13d8efe170eae8f787b71ac8a260205/src/core/log_redaction.rs#L32",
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
        index: 14000usize,
        id: "30601da1d4f9d984",
        pattern: "// INJECT:[A-Za-z0-9_]+",
        engine: "Rust regex",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/crates/next-taskless/src/lib.rs#L216",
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
        index: 14086usize,
        id: "334c88edd21a798f",
        pattern: "sk-admin-[A-Za-z0-9\\-_]{12,}",
        engine: "Rust regex",
        url: "https://github.com/tinyhumansai/openhuman/blob/f86c53b1e13d8efe170eae8f787b71ac8a260205/src/core/log_redaction.rs#L37",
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
        index: 13998usize,
        id: "7f65967304f48469",
        pattern: "VAR_[A-Z_]+",
        engine: "Rust regex",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/crates/next-taskless/src/lib.rs#L161",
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
        index: 13999usize,
        id: "9d445187b80cde75",
        pattern: "// INJECT_RAW:[A-Za-z0-9_]+",
        engine: "Rust regex",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/crates/next-taskless/src/lib.rs#L204",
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
        index: 14068usize,
        id: "bac3abbfa575a89b",
        pattern: "pk-[a-zA-Z0-9]{20,}",
        engine: "Rust regex",
        url: "https://github.com/aaif-goose/goose/blob/8ae4e4ba02836529790f47109b8785e8b42843a7/crates/goose/src/posthog.rs#L519",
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
        index: 14067usize,
        id: "d7573740bd4c652e",
        pattern: "sk-[a-zA-Z0-9]{20,}",
        engine: "Rust regex",
        url: "https://github.com/aaif-goose/goose/blob/8ae4e4ba02836529790f47109b8785e8b42843a7/crates/goose/src/posthog.rs#L518",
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
        index: 14420usize,
        id: "dc69fb84761da3c7",
        pattern: "wrk_[A-Za-z0-9]+",
        engine: "Rust regex",
        url: "https://github.com/asma-a1v/CodexBar/blob/15e5d50c581d2224553ee74c095b2da03880f2ca/rust/src/providers/opencode/scraper.rs#L280",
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
        index: 14341usize,
        id: "e62c73a9de849f2c",
        pattern: "smct_[A-Za-z0-9._-]+",
        engine: "Rust regex",
        url: "https://github.com/OpenAgentsInc/openagents/blob/5f53c8baa780ea2078a6ec23df10796c34e7f0ac/crates/openagents-cli/src/computer.rs#L863",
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
        index: 14088usize,
        id: "f3a6957b41653e66",
        pattern: "sk-[A-Za-z0-9_-]{20,}",
        engine: "Rust regex",
        url: "https://github.com/tinyhumansai/openhuman/blob/f86c53b1e13d8efe170eae8f787b71ac8a260205/src/core/log_redaction.rs#L48",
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
        index: 14465usize,
        id: "30242c06d589040a",
        pattern: "__TURBOPACK__[a-zA-Z0-9_$]+__",
        engine: "Rust regex",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/turbopack/crates/turbopack-ecmascript/src/magic_identifier.rs#L155",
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
        index: 14739usize,
        id: "75ac3d7d1253819f",
        pattern: ":[a-zA-Z_]+:",
        engine: "Rust regex",
        url: "https://github.com/msdrigg/roam/blob/17004fe86f1f94840051d3345cbcfaefafeda3d2/backend/src/discord.rs#L1143",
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
        index: 14686usize,
        id: "6cbb95df550be06d",
        pattern: "0x[0-9a-f]+\\[alloc[0-9]+\\]<[0-9]+>",
        engine: "Rust regex",
        url: "https://github.com/ferrocene/ferrocene/blob/731dd55a0958fcc39135fe2f07435e77c19dde35/src/tools/miri/priroda/tests/cli.rs#L35",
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
        index: 14486usize,
        id: "04f12f2a049e7a2c",
        pattern: "AIza[0-9A-Za-z\\-_]{35}",
        engine: "Rust regex",
        url: "https://github.com/microsoft/agent-governance-toolkit/blob/46463ef8689433817fcc0c582a7881f515d4df15/agent-governance-rust/agentmesh-mcp/src/mcp/redactor.rs#L174",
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
        index: 14485usize,
        id: "0ec6965677507cc4",
        pattern: "AKIA[A-Z0-9]{16}",
        engine: "Rust regex",
        url: "https://github.com/microsoft/agent-governance-toolkit/blob/46463ef8689433817fcc0c582a7881f515d4df15/agent-governance-rust/agentmesh-mcp/src/mcp/redactor.rs#L169",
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
        index: 4584usize,
        id: "5a3b325ef334bf14",
        pattern: "AKIA[0-9A-Z]{16}",
        engine: "Rust regex",
        url: "https://github.com/biomejs/biome/blob/e2fc03669886732ac9c768aa00f3ffae46241848/crates/biome_js_analyze/src/lint/security/no_secrets.rs#L237",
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
        index: 5134usize,
        id: "cf78d4205570e362",
        pattern: "SK[a-z0-9]{32}",
        engine: "Rust regex",
        url: "https://github.com/biomejs/biome/blob/e2fc03669886732ac9c768aa00f3ffae46241848/crates/biome_js_analyze/src/lint/security/no_secrets.rs#L231",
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
        index: 14246usize,
        id: "669506068a6944d9",
        pattern: "/volumes/[a-z0-9]{64}/_data /",
        engine: "Rust regex",
        url: "https://github.com/dani-garcia/vaultwarden/blob/fa2566d14fc745937ce104011475eca9e6c7a6f6/src/main.rs#L520",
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
        index: 14445usize,
        id: "b83e07ccf40f9b22",
        pattern: "git diff [0-9a-f]{40} [0-9a-f]{40}",
        engine: "Rust regex",
        url: "https://github.com/gogoout/differential/blob/32390363eea4d525822fbfb4b1682527b721ba23/crates/engine/tests/golden.rs#L100",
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
        index: 13402usize,
        id: "c961b6c0014ca598",
        pattern: "https://hooks\\.slack\\.com/services/T[a-zA-Z0-9_]{8}/B[a-zA-Z0-9_]{8}/[a-zA-Z0-9_]{24}",
        engine: "Rust regex",
        url: "https://github.com/biomejs/biome/blob/e2fc03669886732ac9c768aa00f3ffae46241848/crates/biome_js_analyze/src/lint/security/no_secrets.rs#L207",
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
        index: 14307usize,
        id: "3231b00d73307e34",
        pattern: "\\x1b\\[[0-9;]*[a-zA-Z]",
        engine: "Rust regex",
        url: "https://github.com/windmill-labs/windmill/blob/c8172480b0b1be6c57210212afc71d6ec8711235/backend/windmill-worker/src/worker_lockfiles.rs#L603",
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
        index: 14023usize,
        id: "4fb14169a07e6a34",
        pattern: "\\x1b\\[[0-9;]*[A-Za-z]",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/php/utils.rs#L7",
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
        index: 14505usize,
        id: "501781a37f4ad14e",
        pattern: "\\x1B\\[[0-?]*[ -/]*[@-~]",
        engine: "Rust regex",
        url: "https://github.com/prefix-dev/pixi/blob/bab987121de8c202146a9c7f532966eabd4f01ec/crates/pixi_global/src/project/parsed_manifest.rs#L578",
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
        index: 14090usize,
        id: "572641edbc3c109a",
        pattern: "\\x1b\\[[0-9;?]*[ -/]*[@-~]",
        engine: "Rust regex",
        url: "https://github.com/unslothai/unsloth/blob/e1653bcd1da874466da48ee5360ff60fc10d7973/studio/src-tauri/src/diagnostics/redaction.rs#L97",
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
        index: 8409usize,
        id: "5e22950e21478b7b",
        pattern: "\\x1B\\[[0-9;]*m",
        engine: "Rust regex",
        url: "https://github.com/starship/starship/blob/0b48f454da65c147b360c3d7357d16412d00df4c/src/print.rs#L44",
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
        index: 14141usize,
        id: "ac0dd6145ba10db1",
        pattern: "WaylandEnable *= *true",
        engine: "Rust regex",
        url: "https://github.com/rustdesk/rustdesk/blob/03a7fc5992069cc5bc9f7c36b872483dddf4f472/src/platform/linux.rs#L1277",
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
        index: 14140usize,
        id: "e911273ccc135303",
        pattern: "# *WaylandEnable *= *false",
        engine: "Rust regex",
        url: "https://github.com/rustdesk/rustdesk/blob/03a7fc5992069cc5bc9f7c36b872483dddf4f472/src/platform/linux.rs#L1276",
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
        index: 14001usize,
        id: "65294c16f4e4ca23",
        pattern: "// OPTIONAL_IMPORT:(\\* as )?[A-Za-z0-9_]+",
        engine: "Rust regex",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/crates/next-taskless/src/lib.rs#L267",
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
        index: 14823usize,
        id: "95538bc42cd2209f",
        pattern: "www\\.?",
        engine: "Rust regex",
        url: "https://github.com/Revolab-Sdn-Bhd/revo-norm/blob/7842f290a19ba3e0f35e8a8de40aad510454604d/revonorm-core/src/entities.rs#L336",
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
        index: 14063usize,
        id: "855b87d6465ae46f",
        pattern: "[ \\t]{2,}",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/php/artisan_cmd.rs#L12",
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
        index: 14501usize,
        id: "ef1680908b6bc494",
        pattern: "[a-z0-9]+",
        engine: "Rust regex",
        url: "https://github.com/harborstremio/harbor/blob/0117755855d3f43960bad3f9f62b69ef851d5991/harbor-core/src/trust.rs#L105",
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
        index: 14615usize,
        id: "36c086bf6daa2cb3",
        pattern: "\\n{4,}",
        engine: "Rust regex",
        url: "https://github.com/byteowlz/ingestr/blob/a403bfe1b3b1fd5f408d6b21a22b4da38eb7c60a/ingestr-cli/src/main.rs#L1252",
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
    fn setup_native_2dbdb1bef5678b15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2DBDB1BEF5678B15,
        GROUP_NAME,
        "count_rust_sk_ant_a_za_2dbdb1bef5678b15"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2dbdb1bef5678b15)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2dbdb1bef5678b15)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2dbdb1bef5678b15)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2dbdb1bef5678b15)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2dbdb1bef5678b15)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2dbdb1bef5678b15)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2dbdb1bef5678b15)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2dbdb1bef5678b15)]
    #[bench::space_run(args = (8usize), setup = setup_native_2dbdb1bef5678b15)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2dbdb1bef5678b15)]
    #[bench::alternating(args = (10usize), setup = setup_native_2dbdb1bef5678b15)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2dbdb1bef5678b15)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2dbdb1bef5678b15)]
    fn native_2dbdb1bef5678b15(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2dbdb1bef5678b15"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2dbdb1bef5678b15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2DBDB1BEF5678B15,
        GROUP_NAME,
        "count_rust_sk_ant_a_za_2dbdb1bef5678b15"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2dbdb1bef5678b15)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2dbdb1bef5678b15)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2dbdb1bef5678b15)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2dbdb1bef5678b15)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2dbdb1bef5678b15)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2dbdb1bef5678b15)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2dbdb1bef5678b15)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2dbdb1bef5678b15)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2dbdb1bef5678b15)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2dbdb1bef5678b15)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2dbdb1bef5678b15)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2dbdb1bef5678b15)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2dbdb1bef5678b15)]
    fn reference_2dbdb1bef5678b15(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2dbdb1bef5678b15"
        );
        std::hint::black_box(result)
    }
    fn setup_native_30601da1d4f9d984(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_30601DA1D4F9D984,
        GROUP_NAME,
        "count_rust_inject_a_za_z0_30601da1d4f9d984"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_30601da1d4f9d984)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_30601da1d4f9d984)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_30601da1d4f9d984)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_30601da1d4f9d984)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_30601da1d4f9d984)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_30601da1d4f9d984)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_30601da1d4f9d984)]
    #[bench::zero_run(args = (7usize), setup = setup_native_30601da1d4f9d984)]
    #[bench::space_run(args = (8usize), setup = setup_native_30601da1d4f9d984)]
    #[bench::newline_run(args = (9usize), setup = setup_native_30601da1d4f9d984)]
    #[bench::alternating(args = (10usize), setup = setup_native_30601da1d4f9d984)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_30601da1d4f9d984)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_30601da1d4f9d984)]
    fn native_30601da1d4f9d984(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_30601da1d4f9d984"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_30601da1d4f9d984(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_30601DA1D4F9D984,
        GROUP_NAME,
        "count_rust_inject_a_za_z0_30601da1d4f9d984"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_30601da1d4f9d984)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_30601da1d4f9d984)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_30601da1d4f9d984)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_30601da1d4f9d984)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_30601da1d4f9d984)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_30601da1d4f9d984)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_30601da1d4f9d984)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_30601da1d4f9d984)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_30601da1d4f9d984)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_30601da1d4f9d984)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_30601da1d4f9d984)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_30601da1d4f9d984)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_30601da1d4f9d984)]
    fn reference_30601da1d4f9d984(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_30601da1d4f9d984"
        );
        std::hint::black_box(result)
    }
    fn setup_native_334c88edd21a798f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_334C88EDD21A798F,
        GROUP_NAME,
        "count_rust_sk_admin_a_za_334c88edd21a798f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_334c88edd21a798f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_334c88edd21a798f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_334c88edd21a798f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_334c88edd21a798f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_334c88edd21a798f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_334c88edd21a798f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_334c88edd21a798f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_334c88edd21a798f)]
    #[bench::space_run(args = (8usize), setup = setup_native_334c88edd21a798f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_334c88edd21a798f)]
    #[bench::alternating(args = (10usize), setup = setup_native_334c88edd21a798f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_334c88edd21a798f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_334c88edd21a798f)]
    fn native_334c88edd21a798f(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_334c88edd21a798f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_334c88edd21a798f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_334C88EDD21A798F,
        GROUP_NAME,
        "count_rust_sk_admin_a_za_334c88edd21a798f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_334c88edd21a798f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_334c88edd21a798f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_334c88edd21a798f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_334c88edd21a798f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_334c88edd21a798f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_334c88edd21a798f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_334c88edd21a798f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_334c88edd21a798f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_334c88edd21a798f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_334c88edd21a798f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_334c88edd21a798f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_334c88edd21a798f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_334c88edd21a798f)]
    fn reference_334c88edd21a798f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_334c88edd21a798f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7f65967304f48469(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7F65967304F48469,
        GROUP_NAME,
        "count_rust_var_a_z_7f65967304f48469"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7f65967304f48469)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7f65967304f48469)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7f65967304f48469)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7f65967304f48469)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7f65967304f48469)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7f65967304f48469)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7f65967304f48469)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7f65967304f48469)]
    #[bench::space_run(args = (8usize), setup = setup_native_7f65967304f48469)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7f65967304f48469)]
    #[bench::alternating(args = (10usize), setup = setup_native_7f65967304f48469)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7f65967304f48469)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7f65967304f48469)]
    fn native_7f65967304f48469(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7f65967304f48469"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7f65967304f48469(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7F65967304F48469,
        GROUP_NAME,
        "count_rust_var_a_z_7f65967304f48469"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7f65967304f48469)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7f65967304f48469)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7f65967304f48469)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7f65967304f48469)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7f65967304f48469)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7f65967304f48469)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7f65967304f48469)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7f65967304f48469)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7f65967304f48469)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7f65967304f48469)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7f65967304f48469)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7f65967304f48469)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7f65967304f48469)]
    fn reference_7f65967304f48469(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7f65967304f48469"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9d445187b80cde75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9D445187B80CDE75,
        GROUP_NAME,
        "count_rust_inject_raw_a_za_9d445187b80cde75"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9d445187b80cde75)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9d445187b80cde75)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9d445187b80cde75)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9d445187b80cde75)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9d445187b80cde75)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9d445187b80cde75)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9d445187b80cde75)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9d445187b80cde75)]
    #[bench::space_run(args = (8usize), setup = setup_native_9d445187b80cde75)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9d445187b80cde75)]
    #[bench::alternating(args = (10usize), setup = setup_native_9d445187b80cde75)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9d445187b80cde75)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9d445187b80cde75)]
    fn native_9d445187b80cde75(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9d445187b80cde75"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9d445187b80cde75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9D445187B80CDE75,
        GROUP_NAME,
        "count_rust_inject_raw_a_za_9d445187b80cde75"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9d445187b80cde75)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9d445187b80cde75)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9d445187b80cde75)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9d445187b80cde75)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9d445187b80cde75)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9d445187b80cde75)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9d445187b80cde75)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9d445187b80cde75)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9d445187b80cde75)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9d445187b80cde75)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9d445187b80cde75)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9d445187b80cde75)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9d445187b80cde75)]
    fn reference_9d445187b80cde75(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9d445187b80cde75"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bac3abbfa575a89b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BAC3ABBFA575A89B,
        GROUP_NAME,
        "count_rust_pk_a_za_z0_bac3abbfa575a89b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bac3abbfa575a89b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bac3abbfa575a89b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bac3abbfa575a89b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bac3abbfa575a89b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bac3abbfa575a89b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bac3abbfa575a89b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bac3abbfa575a89b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bac3abbfa575a89b)]
    #[bench::space_run(args = (8usize), setup = setup_native_bac3abbfa575a89b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bac3abbfa575a89b)]
    #[bench::alternating(args = (10usize), setup = setup_native_bac3abbfa575a89b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bac3abbfa575a89b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bac3abbfa575a89b)]
    fn native_bac3abbfa575a89b(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bac3abbfa575a89b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bac3abbfa575a89b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BAC3ABBFA575A89B,
        GROUP_NAME,
        "count_rust_pk_a_za_z0_bac3abbfa575a89b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bac3abbfa575a89b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bac3abbfa575a89b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bac3abbfa575a89b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bac3abbfa575a89b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bac3abbfa575a89b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bac3abbfa575a89b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bac3abbfa575a89b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bac3abbfa575a89b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bac3abbfa575a89b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bac3abbfa575a89b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bac3abbfa575a89b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bac3abbfa575a89b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bac3abbfa575a89b)]
    fn reference_bac3abbfa575a89b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bac3abbfa575a89b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d7573740bd4c652e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D7573740BD4C652E,
        GROUP_NAME,
        "count_rust_sk_a_za_z0_d7573740bd4c652e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d7573740bd4c652e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d7573740bd4c652e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d7573740bd4c652e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d7573740bd4c652e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d7573740bd4c652e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d7573740bd4c652e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d7573740bd4c652e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d7573740bd4c652e)]
    #[bench::space_run(args = (8usize), setup = setup_native_d7573740bd4c652e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d7573740bd4c652e)]
    #[bench::alternating(args = (10usize), setup = setup_native_d7573740bd4c652e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d7573740bd4c652e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d7573740bd4c652e)]
    fn native_d7573740bd4c652e(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d7573740bd4c652e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d7573740bd4c652e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D7573740BD4C652E,
        GROUP_NAME,
        "count_rust_sk_a_za_z0_d7573740bd4c652e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d7573740bd4c652e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d7573740bd4c652e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d7573740bd4c652e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d7573740bd4c652e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d7573740bd4c652e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d7573740bd4c652e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d7573740bd4c652e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d7573740bd4c652e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d7573740bd4c652e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d7573740bd4c652e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d7573740bd4c652e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d7573740bd4c652e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d7573740bd4c652e)]
    fn reference_d7573740bd4c652e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d7573740bd4c652e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dc69fb84761da3c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DC69FB84761DA3C7,
        GROUP_NAME,
        "count_rust_wrk_a_za_z0_dc69fb84761da3c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dc69fb84761da3c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dc69fb84761da3c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dc69fb84761da3c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dc69fb84761da3c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dc69fb84761da3c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dc69fb84761da3c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dc69fb84761da3c7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dc69fb84761da3c7)]
    #[bench::space_run(args = (8usize), setup = setup_native_dc69fb84761da3c7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dc69fb84761da3c7)]
    #[bench::alternating(args = (10usize), setup = setup_native_dc69fb84761da3c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dc69fb84761da3c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dc69fb84761da3c7)]
    fn native_dc69fb84761da3c7(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dc69fb84761da3c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dc69fb84761da3c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DC69FB84761DA3C7,
        GROUP_NAME,
        "count_rust_wrk_a_za_z0_dc69fb84761da3c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dc69fb84761da3c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dc69fb84761da3c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dc69fb84761da3c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dc69fb84761da3c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dc69fb84761da3c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dc69fb84761da3c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dc69fb84761da3c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dc69fb84761da3c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dc69fb84761da3c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dc69fb84761da3c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dc69fb84761da3c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dc69fb84761da3c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dc69fb84761da3c7)]
    fn reference_dc69fb84761da3c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dc69fb84761da3c7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e62c73a9de849f2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E62C73A9DE849F2C,
        GROUP_NAME,
        "count_rust_smct_a_za_z0_e62c73a9de849f2c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e62c73a9de849f2c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e62c73a9de849f2c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e62c73a9de849f2c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e62c73a9de849f2c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e62c73a9de849f2c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e62c73a9de849f2c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e62c73a9de849f2c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e62c73a9de849f2c)]
    #[bench::space_run(args = (8usize), setup = setup_native_e62c73a9de849f2c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e62c73a9de849f2c)]
    #[bench::alternating(args = (10usize), setup = setup_native_e62c73a9de849f2c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e62c73a9de849f2c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e62c73a9de849f2c)]
    fn native_e62c73a9de849f2c(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e62c73a9de849f2c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e62c73a9de849f2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E62C73A9DE849F2C,
        GROUP_NAME,
        "count_rust_smct_a_za_z0_e62c73a9de849f2c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e62c73a9de849f2c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e62c73a9de849f2c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e62c73a9de849f2c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e62c73a9de849f2c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e62c73a9de849f2c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e62c73a9de849f2c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e62c73a9de849f2c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e62c73a9de849f2c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e62c73a9de849f2c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e62c73a9de849f2c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e62c73a9de849f2c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e62c73a9de849f2c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e62c73a9de849f2c)]
    fn reference_e62c73a9de849f2c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e62c73a9de849f2c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f3a6957b41653e66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F3A6957B41653E66,
        GROUP_NAME,
        "count_rust_sk_a_za_z0_f3a6957b41653e66"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f3a6957b41653e66)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f3a6957b41653e66)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f3a6957b41653e66)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f3a6957b41653e66)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f3a6957b41653e66)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f3a6957b41653e66)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f3a6957b41653e66)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f3a6957b41653e66)]
    #[bench::space_run(args = (8usize), setup = setup_native_f3a6957b41653e66)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f3a6957b41653e66)]
    #[bench::alternating(args = (10usize), setup = setup_native_f3a6957b41653e66)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f3a6957b41653e66)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f3a6957b41653e66)]
    fn native_f3a6957b41653e66(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f3a6957b41653e66"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f3a6957b41653e66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F3A6957B41653E66,
        GROUP_NAME,
        "count_rust_sk_a_za_z0_f3a6957b41653e66"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f3a6957b41653e66)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f3a6957b41653e66)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f3a6957b41653e66)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f3a6957b41653e66)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f3a6957b41653e66)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f3a6957b41653e66)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f3a6957b41653e66)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f3a6957b41653e66)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f3a6957b41653e66)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f3a6957b41653e66)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f3a6957b41653e66)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f3a6957b41653e66)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f3a6957b41653e66)]
    fn reference_f3a6957b41653e66(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f3a6957b41653e66"
        );
        std::hint::black_box(result)
    }
    fn setup_native_30242c06d589040a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_30242C06D589040A,
        GROUP_NAME,
        "count_rust_turbopack_a_za_z0_30242c06d589040a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_30242c06d589040a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_30242c06d589040a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_30242c06d589040a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_30242c06d589040a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_30242c06d589040a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_30242c06d589040a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_30242c06d589040a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_30242c06d589040a)]
    #[bench::space_run(args = (8usize), setup = setup_native_30242c06d589040a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_30242c06d589040a)]
    #[bench::alternating(args = (10usize), setup = setup_native_30242c06d589040a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_30242c06d589040a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_30242c06d589040a)]
    fn native_30242c06d589040a(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_30242c06d589040a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_30242c06d589040a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_30242C06D589040A,
        GROUP_NAME,
        "count_rust_turbopack_a_za_z0_30242c06d589040a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_30242c06d589040a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_30242c06d589040a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_30242c06d589040a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_30242c06d589040a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_30242c06d589040a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_30242c06d589040a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_30242c06d589040a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_30242c06d589040a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_30242c06d589040a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_30242c06d589040a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_30242c06d589040a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_30242c06d589040a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_30242c06d589040a)]
    fn reference_30242c06d589040a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_30242c06d589040a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_75ac3d7d1253819f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_75AC3D7D1253819F,
        GROUP_NAME,
        "count_rust_a_za_z_75ac3d7d1253819f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_75ac3d7d1253819f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_75ac3d7d1253819f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_75ac3d7d1253819f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_75ac3d7d1253819f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_75ac3d7d1253819f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_75ac3d7d1253819f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_75ac3d7d1253819f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_75ac3d7d1253819f)]
    #[bench::space_run(args = (8usize), setup = setup_native_75ac3d7d1253819f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_75ac3d7d1253819f)]
    #[bench::alternating(args = (10usize), setup = setup_native_75ac3d7d1253819f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_75ac3d7d1253819f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_75ac3d7d1253819f)]
    fn native_75ac3d7d1253819f(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_75ac3d7d1253819f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_75ac3d7d1253819f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_75AC3D7D1253819F,
        GROUP_NAME,
        "count_rust_a_za_z_75ac3d7d1253819f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_75ac3d7d1253819f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_75ac3d7d1253819f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_75ac3d7d1253819f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_75ac3d7d1253819f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_75ac3d7d1253819f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_75ac3d7d1253819f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_75ac3d7d1253819f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_75ac3d7d1253819f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_75ac3d7d1253819f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_75ac3d7d1253819f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_75ac3d7d1253819f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_75ac3d7d1253819f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_75ac3d7d1253819f)]
    fn reference_75ac3d7d1253819f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_75ac3d7d1253819f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6cbb95df550be06d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6CBB95DF550BE06D,
        GROUP_NAME,
        "count_rust_0x_0_9a_f_6cbb95df550be06d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6cbb95df550be06d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6cbb95df550be06d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6cbb95df550be06d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6cbb95df550be06d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6cbb95df550be06d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6cbb95df550be06d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6cbb95df550be06d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6cbb95df550be06d)]
    #[bench::space_run(args = (8usize), setup = setup_native_6cbb95df550be06d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6cbb95df550be06d)]
    #[bench::alternating(args = (10usize), setup = setup_native_6cbb95df550be06d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6cbb95df550be06d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6cbb95df550be06d)]
    fn native_6cbb95df550be06d(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6cbb95df550be06d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6cbb95df550be06d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6CBB95DF550BE06D,
        GROUP_NAME,
        "count_rust_0x_0_9a_f_6cbb95df550be06d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6cbb95df550be06d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6cbb95df550be06d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6cbb95df550be06d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6cbb95df550be06d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6cbb95df550be06d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6cbb95df550be06d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6cbb95df550be06d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6cbb95df550be06d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6cbb95df550be06d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6cbb95df550be06d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6cbb95df550be06d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6cbb95df550be06d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6cbb95df550be06d)]
    fn reference_6cbb95df550be06d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6cbb95df550be06d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_04f12f2a049e7a2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_04F12F2A049E7A2C,
        GROUP_NAME,
        "count_rust_aiza_0_9a_za_04f12f2a049e7a2c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_04f12f2a049e7a2c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_04f12f2a049e7a2c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_04f12f2a049e7a2c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_04f12f2a049e7a2c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_04f12f2a049e7a2c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_04f12f2a049e7a2c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_04f12f2a049e7a2c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_04f12f2a049e7a2c)]
    #[bench::space_run(args = (8usize), setup = setup_native_04f12f2a049e7a2c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_04f12f2a049e7a2c)]
    #[bench::alternating(args = (10usize), setup = setup_native_04f12f2a049e7a2c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_04f12f2a049e7a2c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_04f12f2a049e7a2c)]
    fn native_04f12f2a049e7a2c(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_04f12f2a049e7a2c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_04f12f2a049e7a2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_04F12F2A049E7A2C,
        GROUP_NAME,
        "count_rust_aiza_0_9a_za_04f12f2a049e7a2c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_04f12f2a049e7a2c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_04f12f2a049e7a2c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_04f12f2a049e7a2c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_04f12f2a049e7a2c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_04f12f2a049e7a2c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_04f12f2a049e7a2c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_04f12f2a049e7a2c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_04f12f2a049e7a2c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_04f12f2a049e7a2c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_04f12f2a049e7a2c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_04f12f2a049e7a2c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_04f12f2a049e7a2c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_04f12f2a049e7a2c)]
    fn reference_04f12f2a049e7a2c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_04f12f2a049e7a2c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0ec6965677507cc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0EC6965677507CC4,
        GROUP_NAME,
        "count_rust_akia_a_z0_9_0ec6965677507cc4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0ec6965677507cc4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0ec6965677507cc4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0ec6965677507cc4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0ec6965677507cc4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0ec6965677507cc4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0ec6965677507cc4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0ec6965677507cc4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0ec6965677507cc4)]
    #[bench::space_run(args = (8usize), setup = setup_native_0ec6965677507cc4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0ec6965677507cc4)]
    #[bench::alternating(args = (10usize), setup = setup_native_0ec6965677507cc4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0ec6965677507cc4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0ec6965677507cc4)]
    fn native_0ec6965677507cc4(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0ec6965677507cc4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0ec6965677507cc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0EC6965677507CC4,
        GROUP_NAME,
        "count_rust_akia_a_z0_9_0ec6965677507cc4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0ec6965677507cc4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0ec6965677507cc4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0ec6965677507cc4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0ec6965677507cc4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0ec6965677507cc4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0ec6965677507cc4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0ec6965677507cc4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0ec6965677507cc4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0ec6965677507cc4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0ec6965677507cc4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0ec6965677507cc4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0ec6965677507cc4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0ec6965677507cc4)]
    fn reference_0ec6965677507cc4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0ec6965677507cc4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5a3b325ef334bf14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5A3B325EF334BF14,
        GROUP_NAME,
        "count_rust_akia_0_9a_z_5a3b325ef334bf14"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5a3b325ef334bf14)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5a3b325ef334bf14)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5a3b325ef334bf14)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5a3b325ef334bf14)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5a3b325ef334bf14)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5a3b325ef334bf14)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5a3b325ef334bf14)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5a3b325ef334bf14)]
    #[bench::space_run(args = (8usize), setup = setup_native_5a3b325ef334bf14)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5a3b325ef334bf14)]
    #[bench::alternating(args = (10usize), setup = setup_native_5a3b325ef334bf14)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5a3b325ef334bf14)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5a3b325ef334bf14)]
    fn native_5a3b325ef334bf14(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5a3b325ef334bf14"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5a3b325ef334bf14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5A3B325EF334BF14,
        GROUP_NAME,
        "count_rust_akia_0_9a_z_5a3b325ef334bf14"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5a3b325ef334bf14)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5a3b325ef334bf14)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5a3b325ef334bf14)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5a3b325ef334bf14)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5a3b325ef334bf14)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5a3b325ef334bf14)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5a3b325ef334bf14)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5a3b325ef334bf14)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5a3b325ef334bf14)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5a3b325ef334bf14)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5a3b325ef334bf14)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5a3b325ef334bf14)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5a3b325ef334bf14)]
    fn reference_5a3b325ef334bf14(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5a3b325ef334bf14"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cf78d4205570e362(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CF78D4205570E362,
        GROUP_NAME,
        "count_rust_sk_a_z0_9_cf78d4205570e362"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cf78d4205570e362)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cf78d4205570e362)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cf78d4205570e362)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cf78d4205570e362)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cf78d4205570e362)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cf78d4205570e362)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cf78d4205570e362)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cf78d4205570e362)]
    #[bench::space_run(args = (8usize), setup = setup_native_cf78d4205570e362)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cf78d4205570e362)]
    #[bench::alternating(args = (10usize), setup = setup_native_cf78d4205570e362)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cf78d4205570e362)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cf78d4205570e362)]
    fn native_cf78d4205570e362(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cf78d4205570e362"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf78d4205570e362(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF78D4205570E362,
        GROUP_NAME,
        "count_rust_sk_a_z0_9_cf78d4205570e362"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf78d4205570e362)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf78d4205570e362)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf78d4205570e362)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf78d4205570e362)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf78d4205570e362)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf78d4205570e362)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf78d4205570e362)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf78d4205570e362)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf78d4205570e362)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf78d4205570e362)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf78d4205570e362)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf78d4205570e362)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf78d4205570e362)]
    fn reference_cf78d4205570e362(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf78d4205570e362"
        );
        std::hint::black_box(result)
    }
    fn setup_native_669506068a6944d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_669506068A6944D9,
        GROUP_NAME,
        "count_rust_volumes_a_z0_9_669506068a6944d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_669506068a6944d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_669506068a6944d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_669506068a6944d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_669506068a6944d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_669506068a6944d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_669506068a6944d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_669506068a6944d9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_669506068a6944d9)]
    #[bench::space_run(args = (8usize), setup = setup_native_669506068a6944d9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_669506068a6944d9)]
    #[bench::alternating(args = (10usize), setup = setup_native_669506068a6944d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_669506068a6944d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_669506068a6944d9)]
    fn native_669506068a6944d9(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_669506068a6944d9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_669506068a6944d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_669506068A6944D9,
        GROUP_NAME,
        "count_rust_volumes_a_z0_9_669506068a6944d9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_669506068a6944d9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_669506068a6944d9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_669506068a6944d9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_669506068a6944d9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_669506068a6944d9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_669506068a6944d9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_669506068a6944d9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_669506068a6944d9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_669506068a6944d9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_669506068a6944d9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_669506068a6944d9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_669506068a6944d9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_669506068a6944d9)]
    fn reference_669506068a6944d9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_669506068a6944d9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b83e07ccf40f9b22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B83E07CCF40F9B22,
        GROUP_NAME,
        "count_rust_git_diff_0_9a_b83e07ccf40f9b22"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b83e07ccf40f9b22)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b83e07ccf40f9b22)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b83e07ccf40f9b22)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b83e07ccf40f9b22)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b83e07ccf40f9b22)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b83e07ccf40f9b22)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b83e07ccf40f9b22)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b83e07ccf40f9b22)]
    #[bench::space_run(args = (8usize), setup = setup_native_b83e07ccf40f9b22)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b83e07ccf40f9b22)]
    #[bench::alternating(args = (10usize), setup = setup_native_b83e07ccf40f9b22)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b83e07ccf40f9b22)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b83e07ccf40f9b22)]
    fn native_b83e07ccf40f9b22(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b83e07ccf40f9b22"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b83e07ccf40f9b22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B83E07CCF40F9B22,
        GROUP_NAME,
        "count_rust_git_diff_0_9a_b83e07ccf40f9b22"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b83e07ccf40f9b22)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b83e07ccf40f9b22)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b83e07ccf40f9b22)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b83e07ccf40f9b22)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b83e07ccf40f9b22)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b83e07ccf40f9b22)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b83e07ccf40f9b22)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b83e07ccf40f9b22)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b83e07ccf40f9b22)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b83e07ccf40f9b22)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b83e07ccf40f9b22)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b83e07ccf40f9b22)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b83e07ccf40f9b22)]
    fn reference_b83e07ccf40f9b22(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b83e07ccf40f9b22"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c961b6c0014ca598(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C961B6C0014CA598,
        GROUP_NAME,
        "count_rust_https_hooks_slack_com_c961b6c0014ca598"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c961b6c0014ca598)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c961b6c0014ca598)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c961b6c0014ca598)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c961b6c0014ca598)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c961b6c0014ca598)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c961b6c0014ca598)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c961b6c0014ca598)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c961b6c0014ca598)]
    #[bench::space_run(args = (8usize), setup = setup_native_c961b6c0014ca598)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c961b6c0014ca598)]
    #[bench::alternating(args = (10usize), setup = setup_native_c961b6c0014ca598)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c961b6c0014ca598)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c961b6c0014ca598)]
    fn native_c961b6c0014ca598(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c961b6c0014ca598"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c961b6c0014ca598(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C961B6C0014CA598,
        GROUP_NAME,
        "count_rust_https_hooks_slack_com_c961b6c0014ca598"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c961b6c0014ca598)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c961b6c0014ca598)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c961b6c0014ca598)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c961b6c0014ca598)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c961b6c0014ca598)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c961b6c0014ca598)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c961b6c0014ca598)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c961b6c0014ca598)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c961b6c0014ca598)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c961b6c0014ca598)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c961b6c0014ca598)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c961b6c0014ca598)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c961b6c0014ca598)]
    fn reference_c961b6c0014ca598(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c961b6c0014ca598"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3231b00d73307e34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3231B00D73307E34,
        GROUP_NAME,
        "count_rust_x1b_0_9_a_3231b00d73307e34"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3231b00d73307e34)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3231b00d73307e34)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3231b00d73307e34)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3231b00d73307e34)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3231b00d73307e34)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3231b00d73307e34)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3231b00d73307e34)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3231b00d73307e34)]
    #[bench::space_run(args = (8usize), setup = setup_native_3231b00d73307e34)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3231b00d73307e34)]
    #[bench::alternating(args = (10usize), setup = setup_native_3231b00d73307e34)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3231b00d73307e34)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3231b00d73307e34)]
    fn native_3231b00d73307e34(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3231b00d73307e34"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3231b00d73307e34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3231B00D73307E34,
        GROUP_NAME,
        "count_rust_x1b_0_9_a_3231b00d73307e34"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3231b00d73307e34)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3231b00d73307e34)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3231b00d73307e34)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3231b00d73307e34)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3231b00d73307e34)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3231b00d73307e34)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3231b00d73307e34)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3231b00d73307e34)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3231b00d73307e34)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3231b00d73307e34)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3231b00d73307e34)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3231b00d73307e34)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3231b00d73307e34)]
    fn reference_3231b00d73307e34(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3231b00d73307e34"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4fb14169a07e6a34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4FB14169A07E6A34,
        GROUP_NAME,
        "count_rust_x1b_0_9_a_4fb14169a07e6a34"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4fb14169a07e6a34)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4fb14169a07e6a34)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4fb14169a07e6a34)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4fb14169a07e6a34)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4fb14169a07e6a34)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4fb14169a07e6a34)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4fb14169a07e6a34)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4fb14169a07e6a34)]
    #[bench::space_run(args = (8usize), setup = setup_native_4fb14169a07e6a34)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4fb14169a07e6a34)]
    #[bench::alternating(args = (10usize), setup = setup_native_4fb14169a07e6a34)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4fb14169a07e6a34)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4fb14169a07e6a34)]
    fn native_4fb14169a07e6a34(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4fb14169a07e6a34"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4fb14169a07e6a34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4FB14169A07E6A34,
        GROUP_NAME,
        "count_rust_x1b_0_9_a_4fb14169a07e6a34"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4fb14169a07e6a34)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4fb14169a07e6a34)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4fb14169a07e6a34)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4fb14169a07e6a34)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4fb14169a07e6a34)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4fb14169a07e6a34)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4fb14169a07e6a34)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4fb14169a07e6a34)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4fb14169a07e6a34)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4fb14169a07e6a34)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4fb14169a07e6a34)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4fb14169a07e6a34)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4fb14169a07e6a34)]
    fn reference_4fb14169a07e6a34(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4fb14169a07e6a34"
        );
        std::hint::black_box(result)
    }
    fn setup_native_501781a37f4ad14e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_501781A37F4AD14E,
        GROUP_NAME,
        "count_rust_x1b_0_501781a37f4ad14e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_501781a37f4ad14e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_501781a37f4ad14e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_501781a37f4ad14e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_501781a37f4ad14e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_501781a37f4ad14e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_501781a37f4ad14e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_501781a37f4ad14e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_501781a37f4ad14e)]
    #[bench::space_run(args = (8usize), setup = setup_native_501781a37f4ad14e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_501781a37f4ad14e)]
    #[bench::alternating(args = (10usize), setup = setup_native_501781a37f4ad14e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_501781a37f4ad14e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_501781a37f4ad14e)]
    fn native_501781a37f4ad14e(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_501781a37f4ad14e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_501781a37f4ad14e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_501781A37F4AD14E,
        GROUP_NAME,
        "count_rust_x1b_0_501781a37f4ad14e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_501781a37f4ad14e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_501781a37f4ad14e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_501781a37f4ad14e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_501781a37f4ad14e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_501781a37f4ad14e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_501781a37f4ad14e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_501781a37f4ad14e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_501781a37f4ad14e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_501781a37f4ad14e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_501781a37f4ad14e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_501781a37f4ad14e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_501781a37f4ad14e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_501781a37f4ad14e)]
    fn reference_501781a37f4ad14e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_501781a37f4ad14e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_572641edbc3c109a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_572641EDBC3C109A,
        GROUP_NAME,
        "count_rust_x1b_0_9_572641edbc3c109a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_572641edbc3c109a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_572641edbc3c109a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_572641edbc3c109a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_572641edbc3c109a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_572641edbc3c109a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_572641edbc3c109a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_572641edbc3c109a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_572641edbc3c109a)]
    #[bench::space_run(args = (8usize), setup = setup_native_572641edbc3c109a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_572641edbc3c109a)]
    #[bench::alternating(args = (10usize), setup = setup_native_572641edbc3c109a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_572641edbc3c109a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_572641edbc3c109a)]
    fn native_572641edbc3c109a(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_572641edbc3c109a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_572641edbc3c109a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_572641EDBC3C109A,
        GROUP_NAME,
        "count_rust_x1b_0_9_572641edbc3c109a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_572641edbc3c109a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_572641edbc3c109a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_572641edbc3c109a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_572641edbc3c109a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_572641edbc3c109a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_572641edbc3c109a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_572641edbc3c109a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_572641edbc3c109a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_572641edbc3c109a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_572641edbc3c109a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_572641edbc3c109a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_572641edbc3c109a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_572641edbc3c109a)]
    fn reference_572641edbc3c109a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_572641edbc3c109a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5e22950e21478b7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5E22950E21478B7B,
        GROUP_NAME,
        "count_rust_x1b_0_9_m_5e22950e21478b7b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5e22950e21478b7b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5e22950e21478b7b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5e22950e21478b7b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5e22950e21478b7b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5e22950e21478b7b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5e22950e21478b7b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5e22950e21478b7b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5e22950e21478b7b)]
    #[bench::space_run(args = (8usize), setup = setup_native_5e22950e21478b7b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5e22950e21478b7b)]
    #[bench::alternating(args = (10usize), setup = setup_native_5e22950e21478b7b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5e22950e21478b7b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5e22950e21478b7b)]
    fn native_5e22950e21478b7b(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5e22950e21478b7b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5e22950e21478b7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5E22950E21478B7B,
        GROUP_NAME,
        "count_rust_x1b_0_9_m_5e22950e21478b7b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5e22950e21478b7b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5e22950e21478b7b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5e22950e21478b7b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5e22950e21478b7b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5e22950e21478b7b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5e22950e21478b7b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5e22950e21478b7b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5e22950e21478b7b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5e22950e21478b7b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5e22950e21478b7b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5e22950e21478b7b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5e22950e21478b7b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5e22950e21478b7b)]
    fn reference_5e22950e21478b7b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5e22950e21478b7b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ac0dd6145ba10db1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AC0DD6145BA10DB1,
        GROUP_NAME,
        "count_rust_waylandenable_true_ac0dd6145ba10db1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ac0dd6145ba10db1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ac0dd6145ba10db1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ac0dd6145ba10db1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ac0dd6145ba10db1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ac0dd6145ba10db1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ac0dd6145ba10db1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ac0dd6145ba10db1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ac0dd6145ba10db1)]
    #[bench::space_run(args = (8usize), setup = setup_native_ac0dd6145ba10db1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ac0dd6145ba10db1)]
    #[bench::alternating(args = (10usize), setup = setup_native_ac0dd6145ba10db1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ac0dd6145ba10db1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ac0dd6145ba10db1)]
    fn native_ac0dd6145ba10db1(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ac0dd6145ba10db1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ac0dd6145ba10db1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AC0DD6145BA10DB1,
        GROUP_NAME,
        "count_rust_waylandenable_true_ac0dd6145ba10db1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ac0dd6145ba10db1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ac0dd6145ba10db1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ac0dd6145ba10db1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ac0dd6145ba10db1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ac0dd6145ba10db1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ac0dd6145ba10db1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ac0dd6145ba10db1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ac0dd6145ba10db1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ac0dd6145ba10db1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ac0dd6145ba10db1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ac0dd6145ba10db1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ac0dd6145ba10db1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ac0dd6145ba10db1)]
    fn reference_ac0dd6145ba10db1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ac0dd6145ba10db1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e911273ccc135303(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E911273CCC135303,
        GROUP_NAME,
        "count_rust_waylandenable_false_e911273ccc135303"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e911273ccc135303)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e911273ccc135303)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e911273ccc135303)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e911273ccc135303)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e911273ccc135303)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e911273ccc135303)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e911273ccc135303)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e911273ccc135303)]
    #[bench::space_run(args = (8usize), setup = setup_native_e911273ccc135303)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e911273ccc135303)]
    #[bench::alternating(args = (10usize), setup = setup_native_e911273ccc135303)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e911273ccc135303)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e911273ccc135303)]
    fn native_e911273ccc135303(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e911273ccc135303"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e911273ccc135303(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E911273CCC135303,
        GROUP_NAME,
        "count_rust_waylandenable_false_e911273ccc135303"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e911273ccc135303)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e911273ccc135303)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e911273ccc135303)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e911273ccc135303)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e911273ccc135303)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e911273ccc135303)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e911273ccc135303)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e911273ccc135303)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e911273ccc135303)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e911273ccc135303)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e911273ccc135303)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e911273ccc135303)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e911273ccc135303)]
    fn reference_e911273ccc135303(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e911273ccc135303"
        );
        std::hint::black_box(result)
    }
    fn setup_native_65294c16f4e4ca23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_65294C16F4E4CA23,
        GROUP_NAME,
        "count_rust_optional_import_as_a_65294c16f4e4ca23"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_65294c16f4e4ca23)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_65294c16f4e4ca23)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_65294c16f4e4ca23)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_65294c16f4e4ca23)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_65294c16f4e4ca23)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_65294c16f4e4ca23)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_65294c16f4e4ca23)]
    #[bench::zero_run(args = (7usize), setup = setup_native_65294c16f4e4ca23)]
    #[bench::space_run(args = (8usize), setup = setup_native_65294c16f4e4ca23)]
    #[bench::newline_run(args = (9usize), setup = setup_native_65294c16f4e4ca23)]
    #[bench::alternating(args = (10usize), setup = setup_native_65294c16f4e4ca23)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_65294c16f4e4ca23)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_65294c16f4e4ca23)]
    fn native_65294c16f4e4ca23(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_65294c16f4e4ca23"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_65294c16f4e4ca23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_65294C16F4E4CA23,
        GROUP_NAME,
        "count_rust_optional_import_as_a_65294c16f4e4ca23"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_65294c16f4e4ca23)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_65294c16f4e4ca23)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_65294c16f4e4ca23)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_65294c16f4e4ca23)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_65294c16f4e4ca23)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_65294c16f4e4ca23)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_65294c16f4e4ca23)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_65294c16f4e4ca23)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_65294c16f4e4ca23)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_65294c16f4e4ca23)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_65294c16f4e4ca23)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_65294c16f4e4ca23)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_65294c16f4e4ca23)]
    fn reference_65294c16f4e4ca23(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_65294c16f4e4ca23"
        );
        std::hint::black_box(result)
    }
    fn setup_native_95538bc42cd2209f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_95538BC42CD2209F, GROUP_NAME, "count_rust_www_95538bc42cd2209f")]
    #[bench::empty(args = (0usize), setup = setup_native_95538bc42cd2209f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_95538bc42cd2209f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_95538bc42cd2209f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_95538bc42cd2209f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_95538bc42cd2209f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_95538bc42cd2209f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_95538bc42cd2209f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_95538bc42cd2209f)]
    #[bench::space_run(args = (8usize), setup = setup_native_95538bc42cd2209f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_95538bc42cd2209f)]
    #[bench::alternating(args = (10usize), setup = setup_native_95538bc42cd2209f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_95538bc42cd2209f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_95538bc42cd2209f)]
    fn native_95538bc42cd2209f(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_95538bc42cd2209f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_95538bc42cd2209f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_95538BC42CD2209F,
        GROUP_NAME,
        "count_rust_www_95538bc42cd2209f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_95538bc42cd2209f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_95538bc42cd2209f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_95538bc42cd2209f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_95538bc42cd2209f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_95538bc42cd2209f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_95538bc42cd2209f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_95538bc42cd2209f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_95538bc42cd2209f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_95538bc42cd2209f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_95538bc42cd2209f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_95538bc42cd2209f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_95538bc42cd2209f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_95538bc42cd2209f)]
    fn reference_95538bc42cd2209f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_95538bc42cd2209f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_855b87d6465ae46f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_855B87D6465AE46F, GROUP_NAME, "count_rust_t_2_855b87d6465ae46f")]
    #[bench::empty(args = (0usize), setup = setup_native_855b87d6465ae46f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_855b87d6465ae46f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_855b87d6465ae46f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_855b87d6465ae46f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_855b87d6465ae46f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_855b87d6465ae46f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_855b87d6465ae46f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_855b87d6465ae46f)]
    #[bench::space_run(args = (8usize), setup = setup_native_855b87d6465ae46f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_855b87d6465ae46f)]
    #[bench::alternating(args = (10usize), setup = setup_native_855b87d6465ae46f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_855b87d6465ae46f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_855b87d6465ae46f)]
    fn native_855b87d6465ae46f(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_855b87d6465ae46f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_855b87d6465ae46f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_855B87D6465AE46F,
        GROUP_NAME,
        "count_rust_t_2_855b87d6465ae46f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_855b87d6465ae46f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_855b87d6465ae46f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_855b87d6465ae46f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_855b87d6465ae46f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_855b87d6465ae46f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_855b87d6465ae46f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_855b87d6465ae46f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_855b87d6465ae46f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_855b87d6465ae46f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_855b87d6465ae46f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_855b87d6465ae46f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_855b87d6465ae46f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_855b87d6465ae46f)]
    fn reference_855b87d6465ae46f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_855b87d6465ae46f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ef1680908b6bc494(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EF1680908B6BC494,
        GROUP_NAME,
        "count_rust_a_z0_9_ef1680908b6bc494"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ef1680908b6bc494)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ef1680908b6bc494)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ef1680908b6bc494)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ef1680908b6bc494)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ef1680908b6bc494)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ef1680908b6bc494)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ef1680908b6bc494)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ef1680908b6bc494)]
    #[bench::space_run(args = (8usize), setup = setup_native_ef1680908b6bc494)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ef1680908b6bc494)]
    #[bench::alternating(args = (10usize), setup = setup_native_ef1680908b6bc494)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ef1680908b6bc494)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ef1680908b6bc494)]
    fn native_ef1680908b6bc494(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ef1680908b6bc494"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ef1680908b6bc494(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EF1680908B6BC494,
        GROUP_NAME,
        "count_rust_a_z0_9_ef1680908b6bc494"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ef1680908b6bc494)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ef1680908b6bc494)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ef1680908b6bc494)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ef1680908b6bc494)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ef1680908b6bc494)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ef1680908b6bc494)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ef1680908b6bc494)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ef1680908b6bc494)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ef1680908b6bc494)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ef1680908b6bc494)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ef1680908b6bc494)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ef1680908b6bc494)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ef1680908b6bc494)]
    fn reference_ef1680908b6bc494(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ef1680908b6bc494"
        );
        std::hint::black_box(result)
    }
    fn setup_native_36c086bf6daa2cb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_36C086BF6DAA2CB3, GROUP_NAME, "count_rust_n_4_36c086bf6daa2cb3")]
    #[bench::empty(args = (0usize), setup = setup_native_36c086bf6daa2cb3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_36c086bf6daa2cb3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_36c086bf6daa2cb3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_36c086bf6daa2cb3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_36c086bf6daa2cb3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_36c086bf6daa2cb3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_36c086bf6daa2cb3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_36c086bf6daa2cb3)]
    #[bench::space_run(args = (8usize), setup = setup_native_36c086bf6daa2cb3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_36c086bf6daa2cb3)]
    #[bench::alternating(args = (10usize), setup = setup_native_36c086bf6daa2cb3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_36c086bf6daa2cb3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_36c086bf6daa2cb3)]
    fn native_36c086bf6daa2cb3(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_36c086bf6daa2cb3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_36c086bf6daa2cb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_36C086BF6DAA2CB3,
        GROUP_NAME,
        "count_rust_n_4_36c086bf6daa2cb3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_36c086bf6daa2cb3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_36c086bf6daa2cb3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_36c086bf6daa2cb3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_36c086bf6daa2cb3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_36c086bf6daa2cb3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_36c086bf6daa2cb3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_36c086bf6daa2cb3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_36c086bf6daa2cb3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_36c086bf6daa2cb3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_36c086bf6daa2cb3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_36c086bf6daa2cb3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_36c086bf6daa2cb3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_36c086bf6daa2cb3)]
    fn reference_36c086bf6daa2cb3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_36c086bf6daa2cb3"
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
                criterion::BenchmarkId::new(NATIVE_2DBDB1BEF5678B15.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2dbdb1bef5678b15(regime);
                    bencher.iter(|| native_2dbdb1bef5678b15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2DBDB1BEF5678B15.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2dbdb1bef5678b15(regime);
                    bencher.iter(|| reference_2dbdb1bef5678b15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_30601DA1D4F9D984.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_30601da1d4f9d984(regime);
                    bencher.iter(|| native_30601da1d4f9d984(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_30601DA1D4F9D984.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_30601da1d4f9d984(regime);
                    bencher.iter(|| reference_30601da1d4f9d984(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_334C88EDD21A798F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_334c88edd21a798f(regime);
                    bencher.iter(|| native_334c88edd21a798f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_334C88EDD21A798F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_334c88edd21a798f(regime);
                    bencher.iter(|| reference_334c88edd21a798f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7F65967304F48469.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7f65967304f48469(regime);
                    bencher.iter(|| native_7f65967304f48469(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7F65967304F48469.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7f65967304f48469(regime);
                    bencher.iter(|| reference_7f65967304f48469(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9D445187B80CDE75.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9d445187b80cde75(regime);
                    bencher.iter(|| native_9d445187b80cde75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9D445187B80CDE75.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9d445187b80cde75(regime);
                    bencher.iter(|| reference_9d445187b80cde75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BAC3ABBFA575A89B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bac3abbfa575a89b(regime);
                    bencher.iter(|| native_bac3abbfa575a89b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BAC3ABBFA575A89B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bac3abbfa575a89b(regime);
                    bencher.iter(|| reference_bac3abbfa575a89b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D7573740BD4C652E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d7573740bd4c652e(regime);
                    bencher.iter(|| native_d7573740bd4c652e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D7573740BD4C652E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d7573740bd4c652e(regime);
                    bencher.iter(|| reference_d7573740bd4c652e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DC69FB84761DA3C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dc69fb84761da3c7(regime);
                    bencher.iter(|| native_dc69fb84761da3c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DC69FB84761DA3C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dc69fb84761da3c7(regime);
                    bencher.iter(|| reference_dc69fb84761da3c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E62C73A9DE849F2C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e62c73a9de849f2c(regime);
                    bencher.iter(|| native_e62c73a9de849f2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E62C73A9DE849F2C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e62c73a9de849f2c(regime);
                    bencher.iter(|| reference_e62c73a9de849f2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F3A6957B41653E66.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f3a6957b41653e66(regime);
                    bencher.iter(|| native_f3a6957b41653e66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F3A6957B41653E66.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f3a6957b41653e66(regime);
                    bencher.iter(|| reference_f3a6957b41653e66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_30242C06D589040A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_30242c06d589040a(regime);
                    bencher.iter(|| native_30242c06d589040a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_30242C06D589040A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_30242c06d589040a(regime);
                    bencher.iter(|| reference_30242c06d589040a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_75AC3D7D1253819F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_75ac3d7d1253819f(regime);
                    bencher.iter(|| native_75ac3d7d1253819f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_75AC3D7D1253819F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_75ac3d7d1253819f(regime);
                    bencher.iter(|| reference_75ac3d7d1253819f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6CBB95DF550BE06D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6cbb95df550be06d(regime);
                    bencher.iter(|| native_6cbb95df550be06d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6CBB95DF550BE06D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6cbb95df550be06d(regime);
                    bencher.iter(|| reference_6cbb95df550be06d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_04F12F2A049E7A2C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_04f12f2a049e7a2c(regime);
                    bencher.iter(|| native_04f12f2a049e7a2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_04F12F2A049E7A2C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_04f12f2a049e7a2c(regime);
                    bencher.iter(|| reference_04f12f2a049e7a2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0EC6965677507CC4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0ec6965677507cc4(regime);
                    bencher.iter(|| native_0ec6965677507cc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0EC6965677507CC4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0ec6965677507cc4(regime);
                    bencher.iter(|| reference_0ec6965677507cc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5A3B325EF334BF14.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5a3b325ef334bf14(regime);
                    bencher.iter(|| native_5a3b325ef334bf14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5A3B325EF334BF14.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5a3b325ef334bf14(regime);
                    bencher.iter(|| reference_5a3b325ef334bf14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CF78D4205570E362.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cf78d4205570e362(regime);
                    bencher.iter(|| native_cf78d4205570e362(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF78D4205570E362.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf78d4205570e362(regime);
                    bencher.iter(|| reference_cf78d4205570e362(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_669506068A6944D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_669506068a6944d9(regime);
                    bencher.iter(|| native_669506068a6944d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_669506068A6944D9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_669506068a6944d9(regime);
                    bencher.iter(|| reference_669506068a6944d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B83E07CCF40F9B22.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b83e07ccf40f9b22(regime);
                    bencher.iter(|| native_b83e07ccf40f9b22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B83E07CCF40F9B22.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b83e07ccf40f9b22(regime);
                    bencher.iter(|| reference_b83e07ccf40f9b22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C961B6C0014CA598.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c961b6c0014ca598(regime);
                    bencher.iter(|| native_c961b6c0014ca598(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C961B6C0014CA598.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c961b6c0014ca598(regime);
                    bencher.iter(|| reference_c961b6c0014ca598(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3231B00D73307E34.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3231b00d73307e34(regime);
                    bencher.iter(|| native_3231b00d73307e34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3231B00D73307E34.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3231b00d73307e34(regime);
                    bencher.iter(|| reference_3231b00d73307e34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4FB14169A07E6A34.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4fb14169a07e6a34(regime);
                    bencher.iter(|| native_4fb14169a07e6a34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4FB14169A07E6A34.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4fb14169a07e6a34(regime);
                    bencher.iter(|| reference_4fb14169a07e6a34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_501781A37F4AD14E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_501781a37f4ad14e(regime);
                    bencher.iter(|| native_501781a37f4ad14e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_501781A37F4AD14E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_501781a37f4ad14e(regime);
                    bencher.iter(|| reference_501781a37f4ad14e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_572641EDBC3C109A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_572641edbc3c109a(regime);
                    bencher.iter(|| native_572641edbc3c109a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_572641EDBC3C109A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_572641edbc3c109a(regime);
                    bencher.iter(|| reference_572641edbc3c109a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5E22950E21478B7B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5e22950e21478b7b(regime);
                    bencher.iter(|| native_5e22950e21478b7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5E22950E21478B7B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5e22950e21478b7b(regime);
                    bencher.iter(|| reference_5e22950e21478b7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AC0DD6145BA10DB1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ac0dd6145ba10db1(regime);
                    bencher.iter(|| native_ac0dd6145ba10db1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AC0DD6145BA10DB1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ac0dd6145ba10db1(regime);
                    bencher.iter(|| reference_ac0dd6145ba10db1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E911273CCC135303.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e911273ccc135303(regime);
                    bencher.iter(|| native_e911273ccc135303(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E911273CCC135303.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e911273ccc135303(regime);
                    bencher.iter(|| reference_e911273ccc135303(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_65294C16F4E4CA23.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_65294c16f4e4ca23(regime);
                    bencher.iter(|| native_65294c16f4e4ca23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_65294C16F4E4CA23.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_65294c16f4e4ca23(regime);
                    bencher.iter(|| reference_65294c16f4e4ca23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_95538BC42CD2209F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_95538bc42cd2209f(regime);
                    bencher.iter(|| native_95538bc42cd2209f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_95538BC42CD2209F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_95538bc42cd2209f(regime);
                    bencher.iter(|| reference_95538bc42cd2209f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_855B87D6465AE46F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_855b87d6465ae46f(regime);
                    bencher.iter(|| native_855b87d6465ae46f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_855B87D6465AE46F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_855b87d6465ae46f(regime);
                    bencher.iter(|| reference_855b87d6465ae46f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EF1680908B6BC494.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ef1680908b6bc494(regime);
                    bencher.iter(|| native_ef1680908b6bc494(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EF1680908B6BC494.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ef1680908b6bc494(regime);
                    bencher.iter(|| reference_ef1680908b6bc494(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_36C086BF6DAA2CB3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_36c086bf6daa2cb3(regime);
                    bencher.iter(|| native_36c086bf6daa2cb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_36C086BF6DAA2CB3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_36c086bf6daa2cb3(regime);
                    bencher.iter(|| reference_36c086bf6daa2cb3(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_2DBDB1BEF5678B15 , REFERENCE_2DBDB1BEF5678B15 , NATIVE_30601DA1D4F9D984 , REFERENCE_30601DA1D4F9D984 , NATIVE_334C88EDD21A798F , REFERENCE_334C88EDD21A798F , NATIVE_7F65967304F48469 , REFERENCE_7F65967304F48469 , NATIVE_9D445187B80CDE75 , REFERENCE_9D445187B80CDE75 , NATIVE_BAC3ABBFA575A89B , REFERENCE_BAC3ABBFA575A89B , NATIVE_D7573740BD4C652E , REFERENCE_D7573740BD4C652E , NATIVE_DC69FB84761DA3C7 , REFERENCE_DC69FB84761DA3C7 , NATIVE_E62C73A9DE849F2C , REFERENCE_E62C73A9DE849F2C , NATIVE_F3A6957B41653E66 , REFERENCE_F3A6957B41653E66 , NATIVE_30242C06D589040A , REFERENCE_30242C06D589040A , NATIVE_75AC3D7D1253819F , REFERENCE_75AC3D7D1253819F , NATIVE_6CBB95DF550BE06D , REFERENCE_6CBB95DF550BE06D , NATIVE_04F12F2A049E7A2C , REFERENCE_04F12F2A049E7A2C , NATIVE_0EC6965677507CC4 , REFERENCE_0EC6965677507CC4 , NATIVE_5A3B325EF334BF14 , REFERENCE_5A3B325EF334BF14 , NATIVE_CF78D4205570E362 , REFERENCE_CF78D4205570E362 , NATIVE_669506068A6944D9 , REFERENCE_669506068A6944D9 , NATIVE_B83E07CCF40F9B22 , REFERENCE_B83E07CCF40F9B22 , NATIVE_C961B6C0014CA598 , REFERENCE_C961B6C0014CA598 , NATIVE_3231B00D73307E34 , REFERENCE_3231B00D73307E34 , NATIVE_4FB14169A07E6A34 , REFERENCE_4FB14169A07E6A34 , NATIVE_501781A37F4AD14E , REFERENCE_501781A37F4AD14E , NATIVE_572641EDBC3C109A , REFERENCE_572641EDBC3C109A , NATIVE_5E22950E21478B7B , REFERENCE_5E22950E21478B7B , NATIVE_AC0DD6145BA10DB1 , REFERENCE_AC0DD6145BA10DB1 , NATIVE_E911273CCC135303 , REFERENCE_E911273CCC135303 , NATIVE_65294C16F4E4CA23 , REFERENCE_65294C16F4E4CA23 , NATIVE_95538BC42CD2209F , REFERENCE_95538BC42CD2209F , NATIVE_855B87D6465AE46F , REFERENCE_855B87D6465AE46F , NATIVE_EF1680908B6BC494 , REFERENCE_EF1680908B6BC494 , NATIVE_36C086BF6DAA2CB3 , REFERENCE_36C086BF6DAA2CB3] , } , } ,);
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
