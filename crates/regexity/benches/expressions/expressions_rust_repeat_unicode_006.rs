//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_repeat_unicode_006";
regexity::regex!(Native0, "func\\s+(\\w+)", dialect = Rust);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native1, "interface\\s+(\\w+)", dialect = Rust);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native2, "class\\s+(\\w+)", dialect = Rust);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "enum\\s+(\\w+)", dialect = Rust);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "protocol\\s+(\\w+)", dialect = Rust);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "struct\\s+(\\w+)", dialect = Rust);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "object\\s+(\\w+)", dialect = Rust);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native7, "trait\\s+(\\w+)", dialect = Rust);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, "function\\s+(\\w+)", dialect = Rust);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "type\\s+(\\w+)\\s+struct", dialect = Rust);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Native10, "type\\s+(\\w+)\\s+interface", dialect = Rust);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Native11, "const\\s+(\\w+)\\s*=", dialect = Rust);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "const\\s+(\\w+)\\s*=\\s*(use\\w+Store)\\s*\\(",
    dialect = Rust
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "use\\s+([^;]+);", dialect = Rust);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "\\[sound\\s+([^\\]\\n]{1,512})\\]",
    dialect = Rust
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Native15, "--[\\w\\-]+", dialect = Rust);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, "/[\\w./\\-]+", dialect = Rust);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Native17, "/Users/[^/\\s]+", dialect = Rust);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Native18, "--doc \\S+", dialect = Rust);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Native19, "__RSPACK_ESM_CHUNK_[^'\"\\\\]+", dialect = Rust);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Native20, "/home/[^/\\s]+", dialect = Rust);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Native21, "import\\s+[\"']([^\"']+)[\"']", dialect = Rust);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Native22,
    "oomd kill:\\s+\\S+\\s+\\S+\\s+\\S+\\s+(\\S+)",
    dialect = Rust
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "const\\s+\\w+\\s*=\\s*(use\\w+Store)\\s*\\(",
    dialect = Rust
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Native24,
    "const\\s+[^=]+=\\s*(use[A-Z]\\w+)\\s*\\(",
    dialect = Rust
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Native25, "```\\S+\\s", dialect = Rust);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Native26, "Apple Develop\\w+: (.*) \\(.+\\)", dialect = Rust);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Native27, "return\\s+200", dialect = Rust);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Native28, "\\([^\\)\\s]+\\)", dialect = Rust);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Native29, "<part>\\d+</part>", dialect = Rust);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Native30, "TimestampNanosecond\\(\\d+,", dialect = Rust);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Native31, "-\\[ RECORD \\d+ \\]-", dialect = Rust);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 14522usize,
        id: "72b5db757ac632c4",
        pattern: "func\\s+(\\w+)",
        engine: "Rust regex",
        url: "https://github.com/Marssssss/OneAI/blob/323d2a9b7628d2fb8b53718b854226b101ec9dd3/crates/oneai-domain/src/repo_map.rs#L317",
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
        index: 14520usize,
        id: "92bef35b03766dab",
        pattern: "interface\\s+(\\w+)",
        engine: "Rust regex",
        url: "https://github.com/Marssssss/OneAI/blob/323d2a9b7628d2fb8b53718b854226b101ec9dd3/crates/oneai-domain/src/repo_map.rs#L266",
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
        index: 14517usize,
        id: "92dd0fa8b908753c",
        pattern: "class\\s+(\\w+)",
        engine: "Rust regex",
        url: "https://github.com/Marssssss/OneAI/blob/323d2a9b7628d2fb8b53718b854226b101ec9dd3/crates/oneai-domain/src/repo_map.rs#L235",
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
        index: 14512usize,
        id: "af6a6c633b5da41b",
        pattern: "enum\\s+(\\w+)",
        engine: "Rust regex",
        url: "https://github.com/Marssssss/OneAI/blob/323d2a9b7628d2fb8b53718b854226b101ec9dd3/crates/oneai-domain/src/repo_map.rs#L168",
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
        index: 14529usize,
        id: "b2f0940967179502",
        pattern: "protocol\\s+(\\w+)",
        engine: "Rust regex",
        url: "https://github.com/Marssssss/OneAI/blob/323d2a9b7628d2fb8b53718b854226b101ec9dd3/crates/oneai-domain/src/repo_map.rs#L476",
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
        index: 14511usize,
        id: "c59803a2cad9b13b",
        pattern: "struct\\s+(\\w+)",
        engine: "Rust regex",
        url: "https://github.com/Marssssss/OneAI/blob/323d2a9b7628d2fb8b53718b854226b101ec9dd3/crates/oneai-domain/src/repo_map.rs#L167",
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
        index: 14528usize,
        id: "ca65411372c0d58d",
        pattern: "object\\s+(\\w+)",
        engine: "Rust regex",
        url: "https://github.com/Marssssss/OneAI/blob/323d2a9b7628d2fb8b53718b854226b101ec9dd3/crates/oneai-domain/src/repo_map.rs#L438",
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
        index: 14513usize,
        id: "dfcc44cc91a6a0d0",
        pattern: "trait\\s+(\\w+)",
        engine: "Rust regex",
        url: "https://github.com/Marssssss/OneAI/blob/323d2a9b7628d2fb8b53718b854226b101ec9dd3/crates/oneai-domain/src/repo_map.rs#L169",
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
        index: 14519usize,
        id: "e108c350348482ee",
        pattern: "function\\s+(\\w+)",
        engine: "Rust regex",
        url: "https://github.com/Marssssss/OneAI/blob/323d2a9b7628d2fb8b53718b854226b101ec9dd3/crates/oneai-domain/src/repo_map.rs#L264",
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
        index: 14523usize,
        id: "62ab9671f71dd601",
        pattern: "type\\s+(\\w+)\\s+struct",
        engine: "Rust regex",
        url: "https://github.com/Marssssss/OneAI/blob/323d2a9b7628d2fb8b53718b854226b101ec9dd3/crates/oneai-domain/src/repo_map.rs#L318",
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
        index: 14524usize,
        id: "86eddee77115c61b",
        pattern: "type\\s+(\\w+)\\s+interface",
        engine: "Rust regex",
        url: "https://github.com/Marssssss/OneAI/blob/323d2a9b7628d2fb8b53718b854226b101ec9dd3/crates/oneai-domain/src/repo_map.rs#L319",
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
        index: 14521usize,
        id: "d5b5ac4efee3355b",
        pattern: "const\\s+(\\w+)\\s*=",
        engine: "Rust regex",
        url: "https://github.com/Marssssss/OneAI/blob/323d2a9b7628d2fb8b53718b854226b101ec9dd3/crates/oneai-domain/src/repo_map.rs#L268",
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
        index: 14349usize,
        id: "0ab935b66849c3f4",
        pattern: "const\\s+(\\w+)\\s*=\\s*(use\\w+Store)\\s*\\(",
        engine: "Rust regex",
        url: "https://github.com/pinoox/neuromesh/blob/0748fe05c36ffcd75d1c1490f68ee815f5f6d915/crates/neuromesh-parser/src/vue.rs#L136",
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
        index: 14579usize,
        id: "89736c25e072d4f8",
        pattern: "use\\s+([^;]+);",
        engine: "Rust regex",
        url: "https://github.com/MDTechLabs/GasGuard/blob/24f07a2e602c3109ceace56ef1c5e5246f6e920e/libs/engine/src/incremental_scanner.rs#L230",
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
        index: 14433usize,
        id: "653c78a869f5cdd1",
        pattern: "\\[sound\\s+([^\\]\\n]{1,512})\\]",
        engine: "Rust regex",
        url: "https://github.com/KimaniDJ11/Vox-Jot/blob/ae414912177807de4b106d28e1ca8b75e4648f45/src-tauri/src/commands/story_studio.rs#L59",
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
        index: 3339usize,
        id: "0de6a1bfe8076aa2",
        pattern: "--[\\w\\-]+",
        engine: "Rust regex",
        url: "https://github.com/medialab/xan/blob/60a89e5e2644400dec0f227f0d75ef3962ef92ed/src/cmd/help.rs#L653",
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
        index: 14058usize,
        id: "7f1fdb17df689ace",
        pattern: "/[\\w./\\-]+",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/system/log_cmd.rs#L23",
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
        index: 14064usize,
        id: "91ef77ca2c706056",
        pattern: "/Users/[^/\\s]+",
        engine: "Rust regex",
        url: "https://github.com/aaif-goose/goose/blob/8ae4e4ba02836529790f47109b8785e8b42843a7/crates/goose/src/posthog.rs#L515",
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
        index: 14444usize,
        id: "ba944e26af043515",
        pattern: "--doc \\S+",
        engine: "Rust regex",
        url: "https://github.com/gogoout/differential/blob/32390363eea4d525822fbfb4b1682527b721ba23/crates/engine/tests/golden.rs#L96",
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
        index: 13002usize,
        id: "dd343021d27436cc",
        pattern: "__RSPACK_ESM_CHUNK_[^'\"\\\\]+",
        engine: "Rust regex",
        url: "https://github.com/web-infra-dev/rspack/blob/19f07b50cccabb05ec3eae47c79fb4d0a6889d11/crates/rspack_plugin_esm_library/src/plugin.rs#L496",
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
        index: 14065usize,
        id: "f6756bf37e78fb71",
        pattern: "/home/[^/\\s]+",
        engine: "Rust regex",
        url: "https://github.com/aaif-goose/goose/blob/8ae4e4ba02836529790f47109b8785e8b42843a7/crates/goose/src/posthog.rs#L516",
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
        index: 14580usize,
        id: "fc946996962b9b63",
        pattern: "import\\s+[\"']([^\"']+)[\"']",
        engine: "Rust regex",
        url: "https://github.com/MDTechLabs/GasGuard/blob/24f07a2e602c3109ceace56ef1c5e5246f6e920e/libs/engine/src/incremental_scanner.rs#L242",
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
        index: 13602usize,
        id: "31164491d74fba07",
        pattern: "oomd kill:\\s+\\S+\\s+\\S+\\s+\\S+\\s+(\\S+)",
        engine: "Rust regex",
        url: "https://github.com/facebook/buck2/blob/6200659522f23add84a9cd842e6689ba7556caca/app/buck2_client_ctx/src/subscribers/oom.rs#L31",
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
        index: 14346usize,
        id: "23e08f1a03ac2d31",
        pattern: "const\\s+\\w+\\s*=\\s*(use\\w+Store)\\s*\\(",
        engine: "Rust regex",
        url: "https://github.com/pinoox/neuromesh/blob/0748fe05c36ffcd75d1c1490f68ee815f5f6d915/crates/neuromesh-parser/src/vue.rs#L74",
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
        index: 14347usize,
        id: "ff714b2d8f058e6d",
        pattern: "const\\s+[^=]+=\\s*(use[A-Z]\\w+)\\s*\\(",
        engine: "Rust regex",
        url: "https://github.com/pinoox/neuromesh/blob/0748fe05c36ffcd75d1c1490f68ee815f5f6d915/crates/neuromesh-parser/src/vue.rs#L75",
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
        index: 13042usize,
        id: "01b80b941f4d8fc6",
        pattern: "```\\S+\\s",
        engine: "Rust regex",
        url: "https://github.com/XAMPPRocky/tokei/blob/fa44e5194060305576514d59b850353643afbfc8/src/language/embedding.rs#L19",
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
        index: 14214usize,
        id: "2ee15af9296736e7",
        pattern: "Apple Develop\\w+: (.*) \\(.+\\)",
        engine: "Rust regex",
        url: "https://github.com/tauri-apps/tauri/blob/dd6befda925845fc74ca595d6d42de6c49580dd8/crates/tauri-macos-sign/src/keychain/identity.rs#L56",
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
        index: 14889usize,
        id: "10a38974b5dc1d5f",
        pattern: "return\\s+200",
        engine: "Rust regex",
        url: "https://github.com/nitra/7n-rules/blob/40af57694a1eba7dde1dd324e48cebd4a0aade45/crates/rules-core/src/concerns/nginx_default_tpl_template.rs#L156",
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
        index: 6523usize,
        id: "203168ad65f2ec15",
        pattern: "\\([^\\)\\s]+\\)",
        engine: "Rust regex",
        url: "https://github.com/medialab/xan/blob/60a89e5e2644400dec0f227f0d75ef3962ef92ed/src/util.rs#L69",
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
        index: 14645usize,
        id: "371a696abd34e9b1",
        pattern: "<part>\\d+</part>",
        engine: "Rust regex",
        url: "https://github.com/cobaltburn/light_novel_translator_iced/blob/61145559488f60c1fa0f4d066e5f19a077bd3a00/src/actions/consensus.rs#L17",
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
        index: 5197usize,
        id: "446cb8a65bdd36aa",
        pattern: "TimestampNanosecond\\(\\d+,",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/query/src/dist_plan/analyzer/test.rs#L1626",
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
        index: 14168usize,
        id: "4b2b758a14bad881",
        pattern: "-\\[ RECORD \\d+ \\]-",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/cloud/psql_cmd.rs#L17",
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
    fn setup_native_72b5db757ac632c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_72B5DB757AC632C4,
        GROUP_NAME,
        "count_rust_func_s_w_72b5db757ac632c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_72b5db757ac632c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_72b5db757ac632c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_72b5db757ac632c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_72b5db757ac632c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_72b5db757ac632c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_72b5db757ac632c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_72b5db757ac632c4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_72b5db757ac632c4)]
    #[bench::space_run(args = (8usize), setup = setup_native_72b5db757ac632c4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_72b5db757ac632c4)]
    #[bench::alternating(args = (10usize), setup = setup_native_72b5db757ac632c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_72b5db757ac632c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_72b5db757ac632c4)]
    fn native_72b5db757ac632c4(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_72b5db757ac632c4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_72b5db757ac632c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_72B5DB757AC632C4,
        GROUP_NAME,
        "count_rust_func_s_w_72b5db757ac632c4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_72b5db757ac632c4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_72b5db757ac632c4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_72b5db757ac632c4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_72b5db757ac632c4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_72b5db757ac632c4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_72b5db757ac632c4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_72b5db757ac632c4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_72b5db757ac632c4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_72b5db757ac632c4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_72b5db757ac632c4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_72b5db757ac632c4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_72b5db757ac632c4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_72b5db757ac632c4)]
    fn reference_72b5db757ac632c4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_72b5db757ac632c4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_92bef35b03766dab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_92BEF35B03766DAB,
        GROUP_NAME,
        "count_rust_interface_s_w_92bef35b03766dab"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_92bef35b03766dab)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_92bef35b03766dab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_92bef35b03766dab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_92bef35b03766dab)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_92bef35b03766dab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_92bef35b03766dab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_92bef35b03766dab)]
    #[bench::zero_run(args = (7usize), setup = setup_native_92bef35b03766dab)]
    #[bench::space_run(args = (8usize), setup = setup_native_92bef35b03766dab)]
    #[bench::newline_run(args = (9usize), setup = setup_native_92bef35b03766dab)]
    #[bench::alternating(args = (10usize), setup = setup_native_92bef35b03766dab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_92bef35b03766dab)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_92bef35b03766dab)]
    fn native_92bef35b03766dab(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_92bef35b03766dab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_92bef35b03766dab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_92BEF35B03766DAB,
        GROUP_NAME,
        "count_rust_interface_s_w_92bef35b03766dab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_92bef35b03766dab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_92bef35b03766dab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_92bef35b03766dab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_92bef35b03766dab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_92bef35b03766dab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_92bef35b03766dab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_92bef35b03766dab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_92bef35b03766dab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_92bef35b03766dab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_92bef35b03766dab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_92bef35b03766dab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_92bef35b03766dab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_92bef35b03766dab)]
    fn reference_92bef35b03766dab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_92bef35b03766dab"
        );
        std::hint::black_box(result)
    }
    fn setup_native_92dd0fa8b908753c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_92DD0FA8B908753C,
        GROUP_NAME,
        "count_rust_class_s_w_92dd0fa8b908753c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_92dd0fa8b908753c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_92dd0fa8b908753c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_92dd0fa8b908753c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_92dd0fa8b908753c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_92dd0fa8b908753c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_92dd0fa8b908753c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_92dd0fa8b908753c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_92dd0fa8b908753c)]
    #[bench::space_run(args = (8usize), setup = setup_native_92dd0fa8b908753c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_92dd0fa8b908753c)]
    #[bench::alternating(args = (10usize), setup = setup_native_92dd0fa8b908753c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_92dd0fa8b908753c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_92dd0fa8b908753c)]
    fn native_92dd0fa8b908753c(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_92dd0fa8b908753c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_92dd0fa8b908753c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_92DD0FA8B908753C,
        GROUP_NAME,
        "count_rust_class_s_w_92dd0fa8b908753c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_92dd0fa8b908753c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_92dd0fa8b908753c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_92dd0fa8b908753c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_92dd0fa8b908753c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_92dd0fa8b908753c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_92dd0fa8b908753c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_92dd0fa8b908753c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_92dd0fa8b908753c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_92dd0fa8b908753c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_92dd0fa8b908753c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_92dd0fa8b908753c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_92dd0fa8b908753c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_92dd0fa8b908753c)]
    fn reference_92dd0fa8b908753c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_92dd0fa8b908753c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_af6a6c633b5da41b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AF6A6C633B5DA41B,
        GROUP_NAME,
        "count_rust_enum_s_w_af6a6c633b5da41b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_af6a6c633b5da41b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_af6a6c633b5da41b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_af6a6c633b5da41b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_af6a6c633b5da41b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_af6a6c633b5da41b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_af6a6c633b5da41b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_af6a6c633b5da41b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_af6a6c633b5da41b)]
    #[bench::space_run(args = (8usize), setup = setup_native_af6a6c633b5da41b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_af6a6c633b5da41b)]
    #[bench::alternating(args = (10usize), setup = setup_native_af6a6c633b5da41b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_af6a6c633b5da41b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_af6a6c633b5da41b)]
    fn native_af6a6c633b5da41b(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_af6a6c633b5da41b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af6a6c633b5da41b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF6A6C633B5DA41B,
        GROUP_NAME,
        "count_rust_enum_s_w_af6a6c633b5da41b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af6a6c633b5da41b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af6a6c633b5da41b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af6a6c633b5da41b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af6a6c633b5da41b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af6a6c633b5da41b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af6a6c633b5da41b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af6a6c633b5da41b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af6a6c633b5da41b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af6a6c633b5da41b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af6a6c633b5da41b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af6a6c633b5da41b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af6a6c633b5da41b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af6a6c633b5da41b)]
    fn reference_af6a6c633b5da41b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af6a6c633b5da41b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b2f0940967179502(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B2F0940967179502,
        GROUP_NAME,
        "count_rust_protocol_s_w_b2f0940967179502"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b2f0940967179502)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b2f0940967179502)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b2f0940967179502)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b2f0940967179502)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b2f0940967179502)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b2f0940967179502)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b2f0940967179502)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b2f0940967179502)]
    #[bench::space_run(args = (8usize), setup = setup_native_b2f0940967179502)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b2f0940967179502)]
    #[bench::alternating(args = (10usize), setup = setup_native_b2f0940967179502)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b2f0940967179502)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b2f0940967179502)]
    fn native_b2f0940967179502(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b2f0940967179502"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b2f0940967179502(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B2F0940967179502,
        GROUP_NAME,
        "count_rust_protocol_s_w_b2f0940967179502"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b2f0940967179502)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b2f0940967179502)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b2f0940967179502)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b2f0940967179502)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b2f0940967179502)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b2f0940967179502)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b2f0940967179502)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b2f0940967179502)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b2f0940967179502)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b2f0940967179502)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b2f0940967179502)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b2f0940967179502)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b2f0940967179502)]
    fn reference_b2f0940967179502(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b2f0940967179502"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c59803a2cad9b13b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C59803A2CAD9B13B,
        GROUP_NAME,
        "count_rust_struct_s_w_c59803a2cad9b13b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c59803a2cad9b13b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c59803a2cad9b13b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c59803a2cad9b13b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c59803a2cad9b13b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c59803a2cad9b13b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c59803a2cad9b13b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c59803a2cad9b13b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c59803a2cad9b13b)]
    #[bench::space_run(args = (8usize), setup = setup_native_c59803a2cad9b13b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c59803a2cad9b13b)]
    #[bench::alternating(args = (10usize), setup = setup_native_c59803a2cad9b13b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c59803a2cad9b13b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c59803a2cad9b13b)]
    fn native_c59803a2cad9b13b(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c59803a2cad9b13b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c59803a2cad9b13b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C59803A2CAD9B13B,
        GROUP_NAME,
        "count_rust_struct_s_w_c59803a2cad9b13b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c59803a2cad9b13b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c59803a2cad9b13b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c59803a2cad9b13b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c59803a2cad9b13b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c59803a2cad9b13b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c59803a2cad9b13b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c59803a2cad9b13b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c59803a2cad9b13b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c59803a2cad9b13b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c59803a2cad9b13b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c59803a2cad9b13b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c59803a2cad9b13b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c59803a2cad9b13b)]
    fn reference_c59803a2cad9b13b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c59803a2cad9b13b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ca65411372c0d58d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CA65411372C0D58D,
        GROUP_NAME,
        "count_rust_object_s_w_ca65411372c0d58d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ca65411372c0d58d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ca65411372c0d58d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ca65411372c0d58d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ca65411372c0d58d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ca65411372c0d58d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ca65411372c0d58d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ca65411372c0d58d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ca65411372c0d58d)]
    #[bench::space_run(args = (8usize), setup = setup_native_ca65411372c0d58d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ca65411372c0d58d)]
    #[bench::alternating(args = (10usize), setup = setup_native_ca65411372c0d58d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ca65411372c0d58d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ca65411372c0d58d)]
    fn native_ca65411372c0d58d(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ca65411372c0d58d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca65411372c0d58d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA65411372C0D58D,
        GROUP_NAME,
        "count_rust_object_s_w_ca65411372c0d58d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca65411372c0d58d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca65411372c0d58d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca65411372c0d58d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca65411372c0d58d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca65411372c0d58d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca65411372c0d58d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca65411372c0d58d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca65411372c0d58d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca65411372c0d58d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca65411372c0d58d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca65411372c0d58d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca65411372c0d58d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca65411372c0d58d)]
    fn reference_ca65411372c0d58d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca65411372c0d58d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dfcc44cc91a6a0d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DFCC44CC91A6A0D0,
        GROUP_NAME,
        "count_rust_trait_s_w_dfcc44cc91a6a0d0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dfcc44cc91a6a0d0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dfcc44cc91a6a0d0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dfcc44cc91a6a0d0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dfcc44cc91a6a0d0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dfcc44cc91a6a0d0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dfcc44cc91a6a0d0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dfcc44cc91a6a0d0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dfcc44cc91a6a0d0)]
    #[bench::space_run(args = (8usize), setup = setup_native_dfcc44cc91a6a0d0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dfcc44cc91a6a0d0)]
    #[bench::alternating(args = (10usize), setup = setup_native_dfcc44cc91a6a0d0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dfcc44cc91a6a0d0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dfcc44cc91a6a0d0)]
    fn native_dfcc44cc91a6a0d0(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dfcc44cc91a6a0d0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dfcc44cc91a6a0d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DFCC44CC91A6A0D0,
        GROUP_NAME,
        "count_rust_trait_s_w_dfcc44cc91a6a0d0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dfcc44cc91a6a0d0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dfcc44cc91a6a0d0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dfcc44cc91a6a0d0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dfcc44cc91a6a0d0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dfcc44cc91a6a0d0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dfcc44cc91a6a0d0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dfcc44cc91a6a0d0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dfcc44cc91a6a0d0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dfcc44cc91a6a0d0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dfcc44cc91a6a0d0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dfcc44cc91a6a0d0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dfcc44cc91a6a0d0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dfcc44cc91a6a0d0)]
    fn reference_dfcc44cc91a6a0d0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dfcc44cc91a6a0d0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e108c350348482ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E108C350348482EE,
        GROUP_NAME,
        "count_rust_function_s_w_e108c350348482ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e108c350348482ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e108c350348482ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e108c350348482ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e108c350348482ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e108c350348482ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e108c350348482ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e108c350348482ee)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e108c350348482ee)]
    #[bench::space_run(args = (8usize), setup = setup_native_e108c350348482ee)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e108c350348482ee)]
    #[bench::alternating(args = (10usize), setup = setup_native_e108c350348482ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e108c350348482ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e108c350348482ee)]
    fn native_e108c350348482ee(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e108c350348482ee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e108c350348482ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E108C350348482EE,
        GROUP_NAME,
        "count_rust_function_s_w_e108c350348482ee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e108c350348482ee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e108c350348482ee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e108c350348482ee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e108c350348482ee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e108c350348482ee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e108c350348482ee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e108c350348482ee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e108c350348482ee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e108c350348482ee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e108c350348482ee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e108c350348482ee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e108c350348482ee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e108c350348482ee)]
    fn reference_e108c350348482ee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e108c350348482ee"
        );
        std::hint::black_box(result)
    }
    fn setup_native_62ab9671f71dd601(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_62AB9671F71DD601,
        GROUP_NAME,
        "count_rust_type_s_w_s_62ab9671f71dd601"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_62ab9671f71dd601)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_62ab9671f71dd601)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_62ab9671f71dd601)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_62ab9671f71dd601)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_62ab9671f71dd601)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_62ab9671f71dd601)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_62ab9671f71dd601)]
    #[bench::zero_run(args = (7usize), setup = setup_native_62ab9671f71dd601)]
    #[bench::space_run(args = (8usize), setup = setup_native_62ab9671f71dd601)]
    #[bench::newline_run(args = (9usize), setup = setup_native_62ab9671f71dd601)]
    #[bench::alternating(args = (10usize), setup = setup_native_62ab9671f71dd601)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_62ab9671f71dd601)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_62ab9671f71dd601)]
    fn native_62ab9671f71dd601(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_62ab9671f71dd601"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_62ab9671f71dd601(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_62AB9671F71DD601,
        GROUP_NAME,
        "count_rust_type_s_w_s_62ab9671f71dd601"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_62ab9671f71dd601)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_62ab9671f71dd601)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_62ab9671f71dd601)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_62ab9671f71dd601)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_62ab9671f71dd601)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_62ab9671f71dd601)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_62ab9671f71dd601)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_62ab9671f71dd601)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_62ab9671f71dd601)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_62ab9671f71dd601)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_62ab9671f71dd601)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_62ab9671f71dd601)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_62ab9671f71dd601)]
    fn reference_62ab9671f71dd601(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_62ab9671f71dd601"
        );
        std::hint::black_box(result)
    }
    fn setup_native_86eddee77115c61b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_86EDDEE77115C61B,
        GROUP_NAME,
        "count_rust_type_s_w_s_86eddee77115c61b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_86eddee77115c61b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_86eddee77115c61b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_86eddee77115c61b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_86eddee77115c61b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_86eddee77115c61b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_86eddee77115c61b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_86eddee77115c61b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_86eddee77115c61b)]
    #[bench::space_run(args = (8usize), setup = setup_native_86eddee77115c61b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_86eddee77115c61b)]
    #[bench::alternating(args = (10usize), setup = setup_native_86eddee77115c61b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_86eddee77115c61b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_86eddee77115c61b)]
    fn native_86eddee77115c61b(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_86eddee77115c61b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_86eddee77115c61b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_86EDDEE77115C61B,
        GROUP_NAME,
        "count_rust_type_s_w_s_86eddee77115c61b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_86eddee77115c61b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_86eddee77115c61b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_86eddee77115c61b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_86eddee77115c61b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_86eddee77115c61b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_86eddee77115c61b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_86eddee77115c61b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_86eddee77115c61b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_86eddee77115c61b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_86eddee77115c61b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_86eddee77115c61b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_86eddee77115c61b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_86eddee77115c61b)]
    fn reference_86eddee77115c61b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_86eddee77115c61b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d5b5ac4efee3355b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D5B5AC4EFEE3355B,
        GROUP_NAME,
        "count_rust_const_s_w_s_d5b5ac4efee3355b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d5b5ac4efee3355b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d5b5ac4efee3355b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d5b5ac4efee3355b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d5b5ac4efee3355b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d5b5ac4efee3355b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d5b5ac4efee3355b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d5b5ac4efee3355b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d5b5ac4efee3355b)]
    #[bench::space_run(args = (8usize), setup = setup_native_d5b5ac4efee3355b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d5b5ac4efee3355b)]
    #[bench::alternating(args = (10usize), setup = setup_native_d5b5ac4efee3355b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d5b5ac4efee3355b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d5b5ac4efee3355b)]
    fn native_d5b5ac4efee3355b(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d5b5ac4efee3355b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d5b5ac4efee3355b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D5B5AC4EFEE3355B,
        GROUP_NAME,
        "count_rust_const_s_w_s_d5b5ac4efee3355b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d5b5ac4efee3355b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d5b5ac4efee3355b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d5b5ac4efee3355b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d5b5ac4efee3355b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d5b5ac4efee3355b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d5b5ac4efee3355b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d5b5ac4efee3355b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d5b5ac4efee3355b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d5b5ac4efee3355b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d5b5ac4efee3355b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d5b5ac4efee3355b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d5b5ac4efee3355b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d5b5ac4efee3355b)]
    fn reference_d5b5ac4efee3355b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d5b5ac4efee3355b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0ab935b66849c3f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0AB935B66849C3F4,
        GROUP_NAME,
        "count_rust_const_s_w_s_0ab935b66849c3f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0ab935b66849c3f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0ab935b66849c3f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0ab935b66849c3f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0ab935b66849c3f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0ab935b66849c3f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0ab935b66849c3f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0ab935b66849c3f4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0ab935b66849c3f4)]
    #[bench::space_run(args = (8usize), setup = setup_native_0ab935b66849c3f4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0ab935b66849c3f4)]
    #[bench::alternating(args = (10usize), setup = setup_native_0ab935b66849c3f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0ab935b66849c3f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0ab935b66849c3f4)]
    fn native_0ab935b66849c3f4(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0ab935b66849c3f4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0ab935b66849c3f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0AB935B66849C3F4,
        GROUP_NAME,
        "count_rust_const_s_w_s_0ab935b66849c3f4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0ab935b66849c3f4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0ab935b66849c3f4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0ab935b66849c3f4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0ab935b66849c3f4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0ab935b66849c3f4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0ab935b66849c3f4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0ab935b66849c3f4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0ab935b66849c3f4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0ab935b66849c3f4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0ab935b66849c3f4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0ab935b66849c3f4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0ab935b66849c3f4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0ab935b66849c3f4)]
    fn reference_0ab935b66849c3f4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0ab935b66849c3f4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_89736c25e072d4f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_89736C25E072D4F8,
        GROUP_NAME,
        "count_rust_use_s_89736c25e072d4f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_89736c25e072d4f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_89736c25e072d4f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_89736c25e072d4f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_89736c25e072d4f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_89736c25e072d4f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_89736c25e072d4f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_89736c25e072d4f8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_89736c25e072d4f8)]
    #[bench::space_run(args = (8usize), setup = setup_native_89736c25e072d4f8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_89736c25e072d4f8)]
    #[bench::alternating(args = (10usize), setup = setup_native_89736c25e072d4f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_89736c25e072d4f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_89736c25e072d4f8)]
    fn native_89736c25e072d4f8(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_89736c25e072d4f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_89736c25e072d4f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_89736C25E072D4F8,
        GROUP_NAME,
        "count_rust_use_s_89736c25e072d4f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_89736c25e072d4f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_89736c25e072d4f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_89736c25e072d4f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_89736c25e072d4f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_89736c25e072d4f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_89736c25e072d4f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_89736c25e072d4f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_89736c25e072d4f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_89736c25e072d4f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_89736c25e072d4f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_89736c25e072d4f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_89736c25e072d4f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_89736c25e072d4f8)]
    fn reference_89736c25e072d4f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_89736c25e072d4f8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_653c78a869f5cdd1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_653C78A869F5CDD1,
        GROUP_NAME,
        "count_rust_sound_s_n_1_653c78a869f5cdd1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_653c78a869f5cdd1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_653c78a869f5cdd1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_653c78a869f5cdd1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_653c78a869f5cdd1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_653c78a869f5cdd1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_653c78a869f5cdd1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_653c78a869f5cdd1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_653c78a869f5cdd1)]
    #[bench::space_run(args = (8usize), setup = setup_native_653c78a869f5cdd1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_653c78a869f5cdd1)]
    #[bench::alternating(args = (10usize), setup = setup_native_653c78a869f5cdd1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_653c78a869f5cdd1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_653c78a869f5cdd1)]
    fn native_653c78a869f5cdd1(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_653c78a869f5cdd1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_653c78a869f5cdd1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_653C78A869F5CDD1,
        GROUP_NAME,
        "count_rust_sound_s_n_1_653c78a869f5cdd1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_653c78a869f5cdd1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_653c78a869f5cdd1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_653c78a869f5cdd1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_653c78a869f5cdd1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_653c78a869f5cdd1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_653c78a869f5cdd1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_653c78a869f5cdd1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_653c78a869f5cdd1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_653c78a869f5cdd1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_653c78a869f5cdd1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_653c78a869f5cdd1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_653c78a869f5cdd1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_653c78a869f5cdd1)]
    fn reference_653c78a869f5cdd1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_653c78a869f5cdd1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0de6a1bfe8076aa2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_0DE6A1BFE8076AA2, GROUP_NAME, "count_rust_w_0de6a1bfe8076aa2")]
    #[bench::empty(args = (0usize), setup = setup_native_0de6a1bfe8076aa2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0de6a1bfe8076aa2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0de6a1bfe8076aa2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0de6a1bfe8076aa2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0de6a1bfe8076aa2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0de6a1bfe8076aa2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0de6a1bfe8076aa2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0de6a1bfe8076aa2)]
    #[bench::space_run(args = (8usize), setup = setup_native_0de6a1bfe8076aa2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0de6a1bfe8076aa2)]
    #[bench::alternating(args = (10usize), setup = setup_native_0de6a1bfe8076aa2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0de6a1bfe8076aa2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0de6a1bfe8076aa2)]
    fn native_0de6a1bfe8076aa2(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0de6a1bfe8076aa2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0de6a1bfe8076aa2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0DE6A1BFE8076AA2,
        GROUP_NAME,
        "count_rust_w_0de6a1bfe8076aa2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0de6a1bfe8076aa2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0de6a1bfe8076aa2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0de6a1bfe8076aa2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0de6a1bfe8076aa2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0de6a1bfe8076aa2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0de6a1bfe8076aa2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0de6a1bfe8076aa2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0de6a1bfe8076aa2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0de6a1bfe8076aa2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0de6a1bfe8076aa2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0de6a1bfe8076aa2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0de6a1bfe8076aa2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0de6a1bfe8076aa2)]
    fn reference_0de6a1bfe8076aa2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0de6a1bfe8076aa2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7f1fdb17df689ace(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_7F1FDB17DF689ACE, GROUP_NAME, "count_rust_w_7f1fdb17df689ace")]
    #[bench::empty(args = (0usize), setup = setup_native_7f1fdb17df689ace)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7f1fdb17df689ace)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7f1fdb17df689ace)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7f1fdb17df689ace)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7f1fdb17df689ace)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7f1fdb17df689ace)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7f1fdb17df689ace)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7f1fdb17df689ace)]
    #[bench::space_run(args = (8usize), setup = setup_native_7f1fdb17df689ace)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7f1fdb17df689ace)]
    #[bench::alternating(args = (10usize), setup = setup_native_7f1fdb17df689ace)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7f1fdb17df689ace)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7f1fdb17df689ace)]
    fn native_7f1fdb17df689ace(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7f1fdb17df689ace"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7f1fdb17df689ace(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7F1FDB17DF689ACE,
        GROUP_NAME,
        "count_rust_w_7f1fdb17df689ace"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7f1fdb17df689ace)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7f1fdb17df689ace)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7f1fdb17df689ace)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7f1fdb17df689ace)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7f1fdb17df689ace)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7f1fdb17df689ace)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7f1fdb17df689ace)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7f1fdb17df689ace)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7f1fdb17df689ace)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7f1fdb17df689ace)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7f1fdb17df689ace)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7f1fdb17df689ace)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7f1fdb17df689ace)]
    fn reference_7f1fdb17df689ace(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7f1fdb17df689ace"
        );
        std::hint::black_box(result)
    }
    fn setup_native_91ef77ca2c706056(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_91EF77CA2C706056,
        GROUP_NAME,
        "count_rust_users_s_91ef77ca2c706056"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_91ef77ca2c706056)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_91ef77ca2c706056)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_91ef77ca2c706056)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_91ef77ca2c706056)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_91ef77ca2c706056)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_91ef77ca2c706056)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_91ef77ca2c706056)]
    #[bench::zero_run(args = (7usize), setup = setup_native_91ef77ca2c706056)]
    #[bench::space_run(args = (8usize), setup = setup_native_91ef77ca2c706056)]
    #[bench::newline_run(args = (9usize), setup = setup_native_91ef77ca2c706056)]
    #[bench::alternating(args = (10usize), setup = setup_native_91ef77ca2c706056)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_91ef77ca2c706056)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_91ef77ca2c706056)]
    fn native_91ef77ca2c706056(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_91ef77ca2c706056"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_91ef77ca2c706056(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_91EF77CA2C706056,
        GROUP_NAME,
        "count_rust_users_s_91ef77ca2c706056"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_91ef77ca2c706056)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_91ef77ca2c706056)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_91ef77ca2c706056)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_91ef77ca2c706056)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_91ef77ca2c706056)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_91ef77ca2c706056)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_91ef77ca2c706056)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_91ef77ca2c706056)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_91ef77ca2c706056)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_91ef77ca2c706056)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_91ef77ca2c706056)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_91ef77ca2c706056)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_91ef77ca2c706056)]
    fn reference_91ef77ca2c706056(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_91ef77ca2c706056"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ba944e26af043515(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BA944E26AF043515,
        GROUP_NAME,
        "count_rust_doc_s_ba944e26af043515"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ba944e26af043515)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ba944e26af043515)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ba944e26af043515)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ba944e26af043515)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ba944e26af043515)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ba944e26af043515)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ba944e26af043515)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ba944e26af043515)]
    #[bench::space_run(args = (8usize), setup = setup_native_ba944e26af043515)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ba944e26af043515)]
    #[bench::alternating(args = (10usize), setup = setup_native_ba944e26af043515)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ba944e26af043515)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ba944e26af043515)]
    fn native_ba944e26af043515(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ba944e26af043515"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ba944e26af043515(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BA944E26AF043515,
        GROUP_NAME,
        "count_rust_doc_s_ba944e26af043515"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ba944e26af043515)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ba944e26af043515)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ba944e26af043515)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ba944e26af043515)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ba944e26af043515)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ba944e26af043515)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ba944e26af043515)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ba944e26af043515)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ba944e26af043515)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ba944e26af043515)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ba944e26af043515)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ba944e26af043515)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ba944e26af043515)]
    fn reference_ba944e26af043515(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ba944e26af043515"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dd343021d27436cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DD343021D27436CC,
        GROUP_NAME,
        "count_rust_rspack_esm_chunk_dd343021d27436cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dd343021d27436cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dd343021d27436cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dd343021d27436cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dd343021d27436cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dd343021d27436cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dd343021d27436cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dd343021d27436cc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dd343021d27436cc)]
    #[bench::space_run(args = (8usize), setup = setup_native_dd343021d27436cc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dd343021d27436cc)]
    #[bench::alternating(args = (10usize), setup = setup_native_dd343021d27436cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dd343021d27436cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dd343021d27436cc)]
    fn native_dd343021d27436cc(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dd343021d27436cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dd343021d27436cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DD343021D27436CC,
        GROUP_NAME,
        "count_rust_rspack_esm_chunk_dd343021d27436cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dd343021d27436cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dd343021d27436cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dd343021d27436cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dd343021d27436cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dd343021d27436cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dd343021d27436cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dd343021d27436cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dd343021d27436cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dd343021d27436cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dd343021d27436cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dd343021d27436cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dd343021d27436cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dd343021d27436cc)]
    fn reference_dd343021d27436cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dd343021d27436cc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f6756bf37e78fb71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F6756BF37E78FB71,
        GROUP_NAME,
        "count_rust_home_s_f6756bf37e78fb71"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f6756bf37e78fb71)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f6756bf37e78fb71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f6756bf37e78fb71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f6756bf37e78fb71)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f6756bf37e78fb71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f6756bf37e78fb71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f6756bf37e78fb71)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f6756bf37e78fb71)]
    #[bench::space_run(args = (8usize), setup = setup_native_f6756bf37e78fb71)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f6756bf37e78fb71)]
    #[bench::alternating(args = (10usize), setup = setup_native_f6756bf37e78fb71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f6756bf37e78fb71)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f6756bf37e78fb71)]
    fn native_f6756bf37e78fb71(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f6756bf37e78fb71"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f6756bf37e78fb71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F6756BF37E78FB71,
        GROUP_NAME,
        "count_rust_home_s_f6756bf37e78fb71"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f6756bf37e78fb71)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f6756bf37e78fb71)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f6756bf37e78fb71)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f6756bf37e78fb71)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f6756bf37e78fb71)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f6756bf37e78fb71)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f6756bf37e78fb71)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f6756bf37e78fb71)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f6756bf37e78fb71)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f6756bf37e78fb71)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f6756bf37e78fb71)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f6756bf37e78fb71)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f6756bf37e78fb71)]
    fn reference_f6756bf37e78fb71(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f6756bf37e78fb71"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fc946996962b9b63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FC946996962B9B63,
        GROUP_NAME,
        "count_rust_import_s_fc946996962b9b63"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fc946996962b9b63)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fc946996962b9b63)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fc946996962b9b63)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fc946996962b9b63)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fc946996962b9b63)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fc946996962b9b63)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fc946996962b9b63)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fc946996962b9b63)]
    #[bench::space_run(args = (8usize), setup = setup_native_fc946996962b9b63)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fc946996962b9b63)]
    #[bench::alternating(args = (10usize), setup = setup_native_fc946996962b9b63)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fc946996962b9b63)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fc946996962b9b63)]
    fn native_fc946996962b9b63(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fc946996962b9b63"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fc946996962b9b63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FC946996962B9B63,
        GROUP_NAME,
        "count_rust_import_s_fc946996962b9b63"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fc946996962b9b63)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fc946996962b9b63)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fc946996962b9b63)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fc946996962b9b63)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fc946996962b9b63)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fc946996962b9b63)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fc946996962b9b63)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fc946996962b9b63)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fc946996962b9b63)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fc946996962b9b63)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fc946996962b9b63)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fc946996962b9b63)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fc946996962b9b63)]
    fn reference_fc946996962b9b63(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fc946996962b9b63"
        );
        std::hint::black_box(result)
    }
    fn setup_native_31164491d74fba07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_31164491D74FBA07,
        GROUP_NAME,
        "count_rust_oomd_kill_s_s_31164491d74fba07"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_31164491d74fba07)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_31164491d74fba07)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_31164491d74fba07)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_31164491d74fba07)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_31164491d74fba07)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_31164491d74fba07)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_31164491d74fba07)]
    #[bench::zero_run(args = (7usize), setup = setup_native_31164491d74fba07)]
    #[bench::space_run(args = (8usize), setup = setup_native_31164491d74fba07)]
    #[bench::newline_run(args = (9usize), setup = setup_native_31164491d74fba07)]
    #[bench::alternating(args = (10usize), setup = setup_native_31164491d74fba07)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_31164491d74fba07)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_31164491d74fba07)]
    fn native_31164491d74fba07(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_31164491d74fba07"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_31164491d74fba07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_31164491D74FBA07,
        GROUP_NAME,
        "count_rust_oomd_kill_s_s_31164491d74fba07"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_31164491d74fba07)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_31164491d74fba07)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_31164491d74fba07)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_31164491d74fba07)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_31164491d74fba07)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_31164491d74fba07)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_31164491d74fba07)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_31164491d74fba07)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_31164491d74fba07)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_31164491d74fba07)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_31164491d74fba07)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_31164491d74fba07)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_31164491d74fba07)]
    fn reference_31164491d74fba07(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_31164491d74fba07"
        );
        std::hint::black_box(result)
    }
    fn setup_native_23e08f1a03ac2d31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_23E08F1A03AC2D31,
        GROUP_NAME,
        "count_rust_const_s_w_s_23e08f1a03ac2d31"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_23e08f1a03ac2d31)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_23e08f1a03ac2d31)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_23e08f1a03ac2d31)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_23e08f1a03ac2d31)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_23e08f1a03ac2d31)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_23e08f1a03ac2d31)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_23e08f1a03ac2d31)]
    #[bench::zero_run(args = (7usize), setup = setup_native_23e08f1a03ac2d31)]
    #[bench::space_run(args = (8usize), setup = setup_native_23e08f1a03ac2d31)]
    #[bench::newline_run(args = (9usize), setup = setup_native_23e08f1a03ac2d31)]
    #[bench::alternating(args = (10usize), setup = setup_native_23e08f1a03ac2d31)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_23e08f1a03ac2d31)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_23e08f1a03ac2d31)]
    fn native_23e08f1a03ac2d31(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_23e08f1a03ac2d31"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_23e08f1a03ac2d31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_23E08F1A03AC2D31,
        GROUP_NAME,
        "count_rust_const_s_w_s_23e08f1a03ac2d31"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_23e08f1a03ac2d31)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_23e08f1a03ac2d31)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_23e08f1a03ac2d31)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_23e08f1a03ac2d31)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_23e08f1a03ac2d31)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_23e08f1a03ac2d31)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_23e08f1a03ac2d31)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_23e08f1a03ac2d31)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_23e08f1a03ac2d31)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_23e08f1a03ac2d31)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_23e08f1a03ac2d31)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_23e08f1a03ac2d31)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_23e08f1a03ac2d31)]
    fn reference_23e08f1a03ac2d31(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_23e08f1a03ac2d31"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ff714b2d8f058e6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FF714B2D8F058E6D,
        GROUP_NAME,
        "count_rust_const_s_s_use_ff714b2d8f058e6d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ff714b2d8f058e6d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ff714b2d8f058e6d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ff714b2d8f058e6d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ff714b2d8f058e6d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ff714b2d8f058e6d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ff714b2d8f058e6d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ff714b2d8f058e6d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ff714b2d8f058e6d)]
    #[bench::space_run(args = (8usize), setup = setup_native_ff714b2d8f058e6d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ff714b2d8f058e6d)]
    #[bench::alternating(args = (10usize), setup = setup_native_ff714b2d8f058e6d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ff714b2d8f058e6d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ff714b2d8f058e6d)]
    fn native_ff714b2d8f058e6d(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ff714b2d8f058e6d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ff714b2d8f058e6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FF714B2D8F058E6D,
        GROUP_NAME,
        "count_rust_const_s_s_use_ff714b2d8f058e6d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ff714b2d8f058e6d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ff714b2d8f058e6d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ff714b2d8f058e6d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ff714b2d8f058e6d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ff714b2d8f058e6d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ff714b2d8f058e6d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ff714b2d8f058e6d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ff714b2d8f058e6d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ff714b2d8f058e6d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ff714b2d8f058e6d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ff714b2d8f058e6d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ff714b2d8f058e6d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ff714b2d8f058e6d)]
    fn reference_ff714b2d8f058e6d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ff714b2d8f058e6d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_01b80b941f4d8fc6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_01B80B941F4D8FC6, GROUP_NAME, "count_rust_s_s_01b80b941f4d8fc6")]
    #[bench::empty(args = (0usize), setup = setup_native_01b80b941f4d8fc6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_01b80b941f4d8fc6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_01b80b941f4d8fc6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_01b80b941f4d8fc6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_01b80b941f4d8fc6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_01b80b941f4d8fc6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_01b80b941f4d8fc6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_01b80b941f4d8fc6)]
    #[bench::space_run(args = (8usize), setup = setup_native_01b80b941f4d8fc6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_01b80b941f4d8fc6)]
    #[bench::alternating(args = (10usize), setup = setup_native_01b80b941f4d8fc6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_01b80b941f4d8fc6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_01b80b941f4d8fc6)]
    fn native_01b80b941f4d8fc6(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_01b80b941f4d8fc6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_01b80b941f4d8fc6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_01B80B941F4D8FC6,
        GROUP_NAME,
        "count_rust_s_s_01b80b941f4d8fc6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_01b80b941f4d8fc6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_01b80b941f4d8fc6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_01b80b941f4d8fc6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_01b80b941f4d8fc6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_01b80b941f4d8fc6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_01b80b941f4d8fc6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_01b80b941f4d8fc6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_01b80b941f4d8fc6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_01b80b941f4d8fc6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_01b80b941f4d8fc6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_01b80b941f4d8fc6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_01b80b941f4d8fc6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_01b80b941f4d8fc6)]
    fn reference_01b80b941f4d8fc6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_01b80b941f4d8fc6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2ee15af9296736e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2EE15AF9296736E7,
        GROUP_NAME,
        "count_rust_apple_develop_w_2ee15af9296736e7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2ee15af9296736e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2ee15af9296736e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2ee15af9296736e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2ee15af9296736e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2ee15af9296736e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2ee15af9296736e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2ee15af9296736e7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2ee15af9296736e7)]
    #[bench::space_run(args = (8usize), setup = setup_native_2ee15af9296736e7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2ee15af9296736e7)]
    #[bench::alternating(args = (10usize), setup = setup_native_2ee15af9296736e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2ee15af9296736e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2ee15af9296736e7)]
    fn native_2ee15af9296736e7(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2ee15af9296736e7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2ee15af9296736e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2EE15AF9296736E7,
        GROUP_NAME,
        "count_rust_apple_develop_w_2ee15af9296736e7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2ee15af9296736e7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2ee15af9296736e7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2ee15af9296736e7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2ee15af9296736e7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2ee15af9296736e7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2ee15af9296736e7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2ee15af9296736e7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2ee15af9296736e7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2ee15af9296736e7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2ee15af9296736e7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2ee15af9296736e7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2ee15af9296736e7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2ee15af9296736e7)]
    fn reference_2ee15af9296736e7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2ee15af9296736e7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_10a38974b5dc1d5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_10A38974B5DC1D5F,
        GROUP_NAME,
        "count_rust_return_s_200_10a38974b5dc1d5f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_10a38974b5dc1d5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_10a38974b5dc1d5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_10a38974b5dc1d5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_10a38974b5dc1d5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_10a38974b5dc1d5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_10a38974b5dc1d5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_10a38974b5dc1d5f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_10a38974b5dc1d5f)]
    #[bench::space_run(args = (8usize), setup = setup_native_10a38974b5dc1d5f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_10a38974b5dc1d5f)]
    #[bench::alternating(args = (10usize), setup = setup_native_10a38974b5dc1d5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_10a38974b5dc1d5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_10a38974b5dc1d5f)]
    fn native_10a38974b5dc1d5f(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_10a38974b5dc1d5f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_10a38974b5dc1d5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_10A38974B5DC1D5F,
        GROUP_NAME,
        "count_rust_return_s_200_10a38974b5dc1d5f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_10a38974b5dc1d5f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_10a38974b5dc1d5f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_10a38974b5dc1d5f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_10a38974b5dc1d5f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_10a38974b5dc1d5f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_10a38974b5dc1d5f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_10a38974b5dc1d5f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_10a38974b5dc1d5f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_10a38974b5dc1d5f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_10a38974b5dc1d5f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_10a38974b5dc1d5f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_10a38974b5dc1d5f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_10a38974b5dc1d5f)]
    fn reference_10a38974b5dc1d5f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_10a38974b5dc1d5f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_203168ad65f2ec15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_203168AD65F2EC15, GROUP_NAME, "count_rust_s_203168ad65f2ec15")]
    #[bench::empty(args = (0usize), setup = setup_native_203168ad65f2ec15)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_203168ad65f2ec15)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_203168ad65f2ec15)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_203168ad65f2ec15)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_203168ad65f2ec15)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_203168ad65f2ec15)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_203168ad65f2ec15)]
    #[bench::zero_run(args = (7usize), setup = setup_native_203168ad65f2ec15)]
    #[bench::space_run(args = (8usize), setup = setup_native_203168ad65f2ec15)]
    #[bench::newline_run(args = (9usize), setup = setup_native_203168ad65f2ec15)]
    #[bench::alternating(args = (10usize), setup = setup_native_203168ad65f2ec15)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_203168ad65f2ec15)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_203168ad65f2ec15)]
    fn native_203168ad65f2ec15(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_203168ad65f2ec15"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_203168ad65f2ec15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_203168AD65F2EC15,
        GROUP_NAME,
        "count_rust_s_203168ad65f2ec15"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_203168ad65f2ec15)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_203168ad65f2ec15)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_203168ad65f2ec15)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_203168ad65f2ec15)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_203168ad65f2ec15)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_203168ad65f2ec15)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_203168ad65f2ec15)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_203168ad65f2ec15)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_203168ad65f2ec15)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_203168ad65f2ec15)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_203168ad65f2ec15)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_203168ad65f2ec15)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_203168ad65f2ec15)]
    fn reference_203168ad65f2ec15(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_203168ad65f2ec15"
        );
        std::hint::black_box(result)
    }
    fn setup_native_371a696abd34e9b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_371A696ABD34E9B1,
        GROUP_NAME,
        "count_rust_part_d_part_371a696abd34e9b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_371a696abd34e9b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_371a696abd34e9b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_371a696abd34e9b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_371a696abd34e9b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_371a696abd34e9b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_371a696abd34e9b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_371a696abd34e9b1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_371a696abd34e9b1)]
    #[bench::space_run(args = (8usize), setup = setup_native_371a696abd34e9b1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_371a696abd34e9b1)]
    #[bench::alternating(args = (10usize), setup = setup_native_371a696abd34e9b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_371a696abd34e9b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_371a696abd34e9b1)]
    fn native_371a696abd34e9b1(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_371a696abd34e9b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_371a696abd34e9b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_371A696ABD34E9B1,
        GROUP_NAME,
        "count_rust_part_d_part_371a696abd34e9b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_371a696abd34e9b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_371a696abd34e9b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_371a696abd34e9b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_371a696abd34e9b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_371a696abd34e9b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_371a696abd34e9b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_371a696abd34e9b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_371a696abd34e9b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_371a696abd34e9b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_371a696abd34e9b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_371a696abd34e9b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_371a696abd34e9b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_371a696abd34e9b1)]
    fn reference_371a696abd34e9b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_371a696abd34e9b1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_446cb8a65bdd36aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_446CB8A65BDD36AA,
        GROUP_NAME,
        "count_rust_timestampnanosecond_d_446cb8a65bdd36aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_446cb8a65bdd36aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_446cb8a65bdd36aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_446cb8a65bdd36aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_446cb8a65bdd36aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_446cb8a65bdd36aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_446cb8a65bdd36aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_446cb8a65bdd36aa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_446cb8a65bdd36aa)]
    #[bench::space_run(args = (8usize), setup = setup_native_446cb8a65bdd36aa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_446cb8a65bdd36aa)]
    #[bench::alternating(args = (10usize), setup = setup_native_446cb8a65bdd36aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_446cb8a65bdd36aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_446cb8a65bdd36aa)]
    fn native_446cb8a65bdd36aa(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_446cb8a65bdd36aa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_446cb8a65bdd36aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_446CB8A65BDD36AA,
        GROUP_NAME,
        "count_rust_timestampnanosecond_d_446cb8a65bdd36aa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_446cb8a65bdd36aa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_446cb8a65bdd36aa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_446cb8a65bdd36aa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_446cb8a65bdd36aa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_446cb8a65bdd36aa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_446cb8a65bdd36aa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_446cb8a65bdd36aa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_446cb8a65bdd36aa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_446cb8a65bdd36aa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_446cb8a65bdd36aa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_446cb8a65bdd36aa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_446cb8a65bdd36aa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_446cb8a65bdd36aa)]
    fn reference_446cb8a65bdd36aa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_446cb8a65bdd36aa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4b2b758a14bad881(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4B2B758A14BAD881,
        GROUP_NAME,
        "count_rust_record_d_4b2b758a14bad881"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4b2b758a14bad881)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4b2b758a14bad881)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4b2b758a14bad881)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4b2b758a14bad881)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4b2b758a14bad881)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4b2b758a14bad881)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4b2b758a14bad881)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4b2b758a14bad881)]
    #[bench::space_run(args = (8usize), setup = setup_native_4b2b758a14bad881)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4b2b758a14bad881)]
    #[bench::alternating(args = (10usize), setup = setup_native_4b2b758a14bad881)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4b2b758a14bad881)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4b2b758a14bad881)]
    fn native_4b2b758a14bad881(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4b2b758a14bad881"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4b2b758a14bad881(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4B2B758A14BAD881,
        GROUP_NAME,
        "count_rust_record_d_4b2b758a14bad881"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4b2b758a14bad881)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4b2b758a14bad881)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4b2b758a14bad881)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4b2b758a14bad881)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4b2b758a14bad881)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4b2b758a14bad881)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4b2b758a14bad881)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4b2b758a14bad881)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4b2b758a14bad881)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4b2b758a14bad881)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4b2b758a14bad881)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4b2b758a14bad881)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4b2b758a14bad881)]
    fn reference_4b2b758a14bad881(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4b2b758a14bad881"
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
                criterion::BenchmarkId::new(NATIVE_72B5DB757AC632C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_72b5db757ac632c4(regime);
                    bencher.iter(|| native_72b5db757ac632c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_72B5DB757AC632C4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_72b5db757ac632c4(regime);
                    bencher.iter(|| reference_72b5db757ac632c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_92BEF35B03766DAB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_92bef35b03766dab(regime);
                    bencher.iter(|| native_92bef35b03766dab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_92BEF35B03766DAB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_92bef35b03766dab(regime);
                    bencher.iter(|| reference_92bef35b03766dab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_92DD0FA8B908753C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_92dd0fa8b908753c(regime);
                    bencher.iter(|| native_92dd0fa8b908753c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_92DD0FA8B908753C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_92dd0fa8b908753c(regime);
                    bencher.iter(|| reference_92dd0fa8b908753c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AF6A6C633B5DA41B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_af6a6c633b5da41b(regime);
                    bencher.iter(|| native_af6a6c633b5da41b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF6A6C633B5DA41B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af6a6c633b5da41b(regime);
                    bencher.iter(|| reference_af6a6c633b5da41b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B2F0940967179502.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b2f0940967179502(regime);
                    bencher.iter(|| native_b2f0940967179502(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B2F0940967179502.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b2f0940967179502(regime);
                    bencher.iter(|| reference_b2f0940967179502(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C59803A2CAD9B13B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c59803a2cad9b13b(regime);
                    bencher.iter(|| native_c59803a2cad9b13b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C59803A2CAD9B13B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c59803a2cad9b13b(regime);
                    bencher.iter(|| reference_c59803a2cad9b13b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CA65411372C0D58D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ca65411372c0d58d(regime);
                    bencher.iter(|| native_ca65411372c0d58d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA65411372C0D58D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca65411372c0d58d(regime);
                    bencher.iter(|| reference_ca65411372c0d58d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DFCC44CC91A6A0D0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dfcc44cc91a6a0d0(regime);
                    bencher.iter(|| native_dfcc44cc91a6a0d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DFCC44CC91A6A0D0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dfcc44cc91a6a0d0(regime);
                    bencher.iter(|| reference_dfcc44cc91a6a0d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E108C350348482EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e108c350348482ee(regime);
                    bencher.iter(|| native_e108c350348482ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E108C350348482EE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e108c350348482ee(regime);
                    bencher.iter(|| reference_e108c350348482ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_62AB9671F71DD601.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_62ab9671f71dd601(regime);
                    bencher.iter(|| native_62ab9671f71dd601(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_62AB9671F71DD601.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_62ab9671f71dd601(regime);
                    bencher.iter(|| reference_62ab9671f71dd601(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_86EDDEE77115C61B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_86eddee77115c61b(regime);
                    bencher.iter(|| native_86eddee77115c61b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_86EDDEE77115C61B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_86eddee77115c61b(regime);
                    bencher.iter(|| reference_86eddee77115c61b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D5B5AC4EFEE3355B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d5b5ac4efee3355b(regime);
                    bencher.iter(|| native_d5b5ac4efee3355b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D5B5AC4EFEE3355B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d5b5ac4efee3355b(regime);
                    bencher.iter(|| reference_d5b5ac4efee3355b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0AB935B66849C3F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0ab935b66849c3f4(regime);
                    bencher.iter(|| native_0ab935b66849c3f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0AB935B66849C3F4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0ab935b66849c3f4(regime);
                    bencher.iter(|| reference_0ab935b66849c3f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_89736C25E072D4F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_89736c25e072d4f8(regime);
                    bencher.iter(|| native_89736c25e072d4f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_89736C25E072D4F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_89736c25e072d4f8(regime);
                    bencher.iter(|| reference_89736c25e072d4f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_653C78A869F5CDD1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_653c78a869f5cdd1(regime);
                    bencher.iter(|| native_653c78a869f5cdd1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_653C78A869F5CDD1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_653c78a869f5cdd1(regime);
                    bencher.iter(|| reference_653c78a869f5cdd1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0DE6A1BFE8076AA2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0de6a1bfe8076aa2(regime);
                    bencher.iter(|| native_0de6a1bfe8076aa2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0DE6A1BFE8076AA2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0de6a1bfe8076aa2(regime);
                    bencher.iter(|| reference_0de6a1bfe8076aa2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7F1FDB17DF689ACE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7f1fdb17df689ace(regime);
                    bencher.iter(|| native_7f1fdb17df689ace(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7F1FDB17DF689ACE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7f1fdb17df689ace(regime);
                    bencher.iter(|| reference_7f1fdb17df689ace(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_91EF77CA2C706056.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_91ef77ca2c706056(regime);
                    bencher.iter(|| native_91ef77ca2c706056(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_91EF77CA2C706056.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_91ef77ca2c706056(regime);
                    bencher.iter(|| reference_91ef77ca2c706056(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BA944E26AF043515.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ba944e26af043515(regime);
                    bencher.iter(|| native_ba944e26af043515(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BA944E26AF043515.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ba944e26af043515(regime);
                    bencher.iter(|| reference_ba944e26af043515(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DD343021D27436CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dd343021d27436cc(regime);
                    bencher.iter(|| native_dd343021d27436cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DD343021D27436CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dd343021d27436cc(regime);
                    bencher.iter(|| reference_dd343021d27436cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F6756BF37E78FB71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f6756bf37e78fb71(regime);
                    bencher.iter(|| native_f6756bf37e78fb71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F6756BF37E78FB71.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f6756bf37e78fb71(regime);
                    bencher.iter(|| reference_f6756bf37e78fb71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FC946996962B9B63.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fc946996962b9b63(regime);
                    bencher.iter(|| native_fc946996962b9b63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FC946996962B9B63.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fc946996962b9b63(regime);
                    bencher.iter(|| reference_fc946996962b9b63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_31164491D74FBA07.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_31164491d74fba07(regime);
                    bencher.iter(|| native_31164491d74fba07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_31164491D74FBA07.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_31164491d74fba07(regime);
                    bencher.iter(|| reference_31164491d74fba07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_23E08F1A03AC2D31.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_23e08f1a03ac2d31(regime);
                    bencher.iter(|| native_23e08f1a03ac2d31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_23E08F1A03AC2D31.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_23e08f1a03ac2d31(regime);
                    bencher.iter(|| reference_23e08f1a03ac2d31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FF714B2D8F058E6D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ff714b2d8f058e6d(regime);
                    bencher.iter(|| native_ff714b2d8f058e6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FF714B2D8F058E6D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ff714b2d8f058e6d(regime);
                    bencher.iter(|| reference_ff714b2d8f058e6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_01B80B941F4D8FC6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_01b80b941f4d8fc6(regime);
                    bencher.iter(|| native_01b80b941f4d8fc6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_01B80B941F4D8FC6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_01b80b941f4d8fc6(regime);
                    bencher.iter(|| reference_01b80b941f4d8fc6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2EE15AF9296736E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2ee15af9296736e7(regime);
                    bencher.iter(|| native_2ee15af9296736e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2EE15AF9296736E7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2ee15af9296736e7(regime);
                    bencher.iter(|| reference_2ee15af9296736e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_10A38974B5DC1D5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_10a38974b5dc1d5f(regime);
                    bencher.iter(|| native_10a38974b5dc1d5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_10A38974B5DC1D5F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_10a38974b5dc1d5f(regime);
                    bencher.iter(|| reference_10a38974b5dc1d5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_203168AD65F2EC15.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_203168ad65f2ec15(regime);
                    bencher.iter(|| native_203168ad65f2ec15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_203168AD65F2EC15.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_203168ad65f2ec15(regime);
                    bencher.iter(|| reference_203168ad65f2ec15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_371A696ABD34E9B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_371a696abd34e9b1(regime);
                    bencher.iter(|| native_371a696abd34e9b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_371A696ABD34E9B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_371a696abd34e9b1(regime);
                    bencher.iter(|| reference_371a696abd34e9b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_446CB8A65BDD36AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_446cb8a65bdd36aa(regime);
                    bencher.iter(|| native_446cb8a65bdd36aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_446CB8A65BDD36AA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_446cb8a65bdd36aa(regime);
                    bencher.iter(|| reference_446cb8a65bdd36aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4B2B758A14BAD881.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4b2b758a14bad881(regime);
                    bencher.iter(|| native_4b2b758a14bad881(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4B2B758A14BAD881.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4b2b758a14bad881(regime);
                    bencher.iter(|| reference_4b2b758a14bad881(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_72B5DB757AC632C4 , REFERENCE_72B5DB757AC632C4 , NATIVE_92BEF35B03766DAB , REFERENCE_92BEF35B03766DAB , NATIVE_92DD0FA8B908753C , REFERENCE_92DD0FA8B908753C , NATIVE_AF6A6C633B5DA41B , REFERENCE_AF6A6C633B5DA41B , NATIVE_B2F0940967179502 , REFERENCE_B2F0940967179502 , NATIVE_C59803A2CAD9B13B , REFERENCE_C59803A2CAD9B13B , NATIVE_CA65411372C0D58D , REFERENCE_CA65411372C0D58D , NATIVE_DFCC44CC91A6A0D0 , REFERENCE_DFCC44CC91A6A0D0 , NATIVE_E108C350348482EE , REFERENCE_E108C350348482EE , NATIVE_62AB9671F71DD601 , REFERENCE_62AB9671F71DD601 , NATIVE_86EDDEE77115C61B , REFERENCE_86EDDEE77115C61B , NATIVE_D5B5AC4EFEE3355B , REFERENCE_D5B5AC4EFEE3355B , NATIVE_0AB935B66849C3F4 , REFERENCE_0AB935B66849C3F4 , NATIVE_89736C25E072D4F8 , REFERENCE_89736C25E072D4F8 , NATIVE_653C78A869F5CDD1 , REFERENCE_653C78A869F5CDD1 , NATIVE_0DE6A1BFE8076AA2 , REFERENCE_0DE6A1BFE8076AA2 , NATIVE_7F1FDB17DF689ACE , REFERENCE_7F1FDB17DF689ACE , NATIVE_91EF77CA2C706056 , REFERENCE_91EF77CA2C706056 , NATIVE_BA944E26AF043515 , REFERENCE_BA944E26AF043515 , NATIVE_DD343021D27436CC , REFERENCE_DD343021D27436CC , NATIVE_F6756BF37E78FB71 , REFERENCE_F6756BF37E78FB71 , NATIVE_FC946996962B9B63 , REFERENCE_FC946996962B9B63 , NATIVE_31164491D74FBA07 , REFERENCE_31164491D74FBA07 , NATIVE_23E08F1A03AC2D31 , REFERENCE_23E08F1A03AC2D31 , NATIVE_FF714B2D8F058E6D , REFERENCE_FF714B2D8F058E6D , NATIVE_01B80B941F4D8FC6 , REFERENCE_01B80B941F4D8FC6 , NATIVE_2EE15AF9296736E7 , REFERENCE_2EE15AF9296736E7 , NATIVE_10A38974B5DC1D5F , REFERENCE_10A38974B5DC1D5F , NATIVE_203168AD65F2EC15 , REFERENCE_203168AD65F2EC15 , NATIVE_371A696ABD34E9B1 , REFERENCE_371A696ABD34E9B1 , NATIVE_446CB8A65BDD36AA , REFERENCE_446CB8A65BDD36AA , NATIVE_4B2B758A14BAD881 , REFERENCE_4B2B758A14BAD881] , } , } ,);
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
