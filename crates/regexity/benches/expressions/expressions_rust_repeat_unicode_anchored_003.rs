//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_repeat_unicode_anchored_003";
regexity::regex!(Native0, "^\\s*Caused by:", dialect = Rust);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native1, "^\\s*ERROR\\b", dialect = Rust);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native2, "^\\s*FAILED\\b", dialect = Rust);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "(?i)^[\\s*]*@jsxImportSource\\s+(\\S+)",
    dialect = Rust
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "(?i)^[\\s*]*@jsxFrag\\s+(\\S+)", dialect = Rust);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "(?i)^[\\s*]*@jsx\\s+(\\S+)", dialect = Rust);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "^\\s*/\\*[0-9a-f]+\\*/\\s*", dialect = Rust);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native7, "^\\s*-->\\s+(\\S+):(\\d+):(\\d+)", dialect = Rust);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, "^\\s*E\\s+", dialect = Rust);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "^\\s*at .+:\\d+:\\d+.*$", dialect = Rust);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Native10, "^.*\\.go:\\d+:.*$", dialect = Rust);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "(?s)^\\s*```[a-zA-Z]*\\s*\\n(.*?)\\n\\s*```\\s*$",
    dialect = Rust
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "(?ms)\\A\\s*---[ \\t]*\\r?\\n(.*?)\\r?\\n---[ \\t]*\\r?\\n",
    dialect = Rust
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "(?i)^.*#\\s*([0-9]{2,5})\\s*$", dialect = Rust);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Native14, "^\\s*```\\s*$", dialect = Rust);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Native15, "^\\s*at \\S*$", dialect = Rust);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, "^\\s*@\\s*\\w*\\s*(.*)$", dialect = Rust);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Native17, "^\\s*File \".*\", line \\d+.*$", dialect = Rust);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Native18, "^\\s*--> .*:\\d+:\\d+$", dialect = Rust);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Native19, "^\\s*at .*:\\d+:\\d+.*$", dialect = Rust);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Native20,
    "^.*has exceeded quota.*DemandControl.*$",
    dialect = Rust
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Native21, "\\A\\s*\\*\\s?", dialect = Rust);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Native22, "^\\s*\\* ?", dialect = Rust);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Native23, "^/*\\s*@ts-expect-error\\s*$", dialect = Rust);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Native24, "^/*\\s*@ts-nocheck\\s*$", dialect = Rust);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Native25, "^/*\\s*@ts-ignore\\s*$", dialect = Rust);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Native26, "^[+-]?[\\d]+", dialect = Rust);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Native27,
    "^\\^?([\\w._/]+)/\\(\\?:\\.\\*/\\)\\?([\\w._]+)(\\(\\?:/\\|\\$\\))?$",
    dialect = Rust
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Native28,
    "^\\^?([\\w._/]+)/\\(\\?!([\\w._/]+)\\)$",
    dialect = Rust
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Native29, "^\\*{0,2}(\\w+):\\s*(.*)", dialect = Rust);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Native30, "^\\^?([\\w._/]+)/\\\\.\\.\\*$", dialect = Rust);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Native31, "^\\+?[1-9]\\d{1,14}$", dialect = Rust);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 14051usize,
        id: "f66fbdbb9f58d802",
        pattern: "^\\s*Caused by:",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/python/uv_cmd.rs#L37",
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
        index: 14049usize,
        id: "4becc0567e38f4de",
        pattern: "^\\s*ERROR\\b",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/python/uv_cmd.rs#L35",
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
        index: 14048usize,
        id: "eedd00ff800f60ad",
        pattern: "^\\s*FAILED\\b",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/python/uv_cmd.rs#L34",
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
        index: 14075usize,
        id: "a8e323ec6463b09b",
        pattern: "(?i)^[\\s*]*@jsxImportSource\\s+(\\S+)",
        engine: "Rust regex",
        url: "https://github.com/denoland/deno/blob/1aa88c0388ba56970ec1bc7e8196bf688cb22ac9/cli/tools/repl/session.rs#L1069",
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
        index: 14077usize,
        id: "6217cb41221626f7",
        pattern: "(?i)^[\\s*]*@jsxFrag\\s+(\\S+)",
        engine: "Rust regex",
        url: "https://github.com/denoland/deno/blob/1aa88c0388ba56970ec1bc7e8196bf688cb22ac9/cli/tools/repl/session.rs#L1075",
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
        index: 14076usize,
        id: "2a7f84ad258aefcb",
        pattern: "(?i)^[\\s*]*@jsx\\s+(\\S+)",
        engine: "Rust regex",
        url: "https://github.com/denoland/deno/blob/1aa88c0388ba56970ec1bc7e8196bf688cb22ac9/cli/tools/repl/session.rs#L1072",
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
        index: 14750usize,
        id: "7c913577eb755878",
        pattern: "^\\s*/\\*[0-9a-f]+\\*/\\s*",
        engine: "Rust regex",
        url: "https://github.com/kacper-daftcode/cubit/blob/1eb8dc68d977c323fb6a24a60b8b76cc0813bc59/src/parser.rs#L684",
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
        index: 14376usize,
        id: "3e13befd8bd2a9ed",
        pattern: "^\\s*-->\\s+(\\S+):(\\d+):(\\d+)",
        engine: "Rust regex",
        url: "https://github.com/LHagfoss/rustcode/blob/adc236b05135e64a09d8c816b15b9792c65b8199/src/network/compiler.rs#L205",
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
        index: 14050usize,
        id: "d3e2b6048fc96109",
        pattern: "^\\s*E\\s+",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/python/uv_cmd.rs#L36",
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
        index: 14040usize,
        id: "ee07ef45acba03d2",
        pattern: "^\\s*at .+:\\d+:\\d+.*$",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/python/uv_cmd.rs#L24",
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
        index: 14038usize,
        id: "c380b90713c5b15c",
        pattern: "^.*\\.go:\\d+:.*$",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/rust/runner.rs#L33",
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
        index: 14597usize,
        id: "9a066fb9d937d336",
        pattern: "(?s)^\\s*```[a-zA-Z]*\\s*\\n(.*?)\\n\\s*```\\s*$",
        engine: "Rust regex",
        url: "https://github.com/MAQSOODAWANhaha/KnowledgeBrain/blob/eab724becb44119bea82cf250a0983b7a98b9ff8/crates/knowledge/src/enrichment/ocr.rs#L8",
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
        index: 14155usize,
        id: "3a41648e655900d8",
        pattern: "(?ms)\\A\\s*---[ \\t]*\\r?\\n(.*?)\\r?\\n---[ \\t]*\\r?\\n",
        engine: "Rust regex",
        url: "https://github.com/warpdotdev/warp/blob/066ec71b736fc3755e29f58f733deadbdac3d1af/crates/ai/src/skills/parser.rs#L31",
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
        index: 14590usize,
        id: "7ddc4873cda1f485",
        pattern: "(?i)^.*#\\s*([0-9]{2,5})\\s*$",
        engine: "Rust regex",
        url: "https://github.com/Endle/beanbeaver-core/blob/9e5ec225c24611bb62ad28c8a8ba47ae05da3628/crates/receipt-core/src/merchant_details.rs#L96",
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
        index: 14125usize,
        id: "9b3c0237c62ba039",
        pattern: "^\\s*```\\s*$",
        engine: "Rust regex",
        url: "https://github.com/warpdotdev/warp/blob/066ec71b736fc3755e29f58f733deadbdac3d1af/app/src/ai/agent/util.rs#L27",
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
        index: 12217usize,
        id: "a95df1d8fb8ca8e6",
        pattern: "^\\s*at \\S*$",
        engine: "Rust regex",
        url: "https://github.com/facebook/buck2/blob/6200659522f23add84a9cd842e6689ba7556caca/app/buck2_client_ctx/src/subscribers/classify_server_stderr.rs#L87",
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
        index: 12152usize,
        id: "0a74a01b3c61c99e",
        pattern: "^\\s*@\\s*\\w*\\s*(.*)$",
        engine: "Rust regex",
        url: "https://github.com/facebook/buck2/blob/6200659522f23add84a9cd842e6689ba7556caca/app/buck2_client_ctx/src/subscribers/classify_server_stderr.rs#L110",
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
        index: 14036usize,
        id: "ebb2d44cdc05e571",
        pattern: "^\\s*File \".*\", line \\d+.*$",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/rust/runner.rs#L29",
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
        index: 14034usize,
        id: "a9223b3c0f44162a",
        pattern: "^\\s*--> .*:\\d+:\\d+$",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/rust/runner.rs#L26",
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
        index: 14037usize,
        id: "598591d9e4faf937",
        pattern: "^\\s*at .*:\\d+:\\d+.*$",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/rust/runner.rs#L31",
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
        index: 10398usize,
        id: "784d854c6d8146b8",
        pattern: "^.*has exceeded quota.*DemandControl.*$",
        engine: "Rust regex",
        url: "https://github.com/facebook/buck2/blob/6200659522f23add84a9cd842e6689ba7556caca/app/buck2_execute_impl/src/storage_resource_exhausted.rs#L51",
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
        index: 14117usize,
        id: "ff6bc241be9318e1",
        pattern: "\\A\\s*\\*\\s?",
        engine: "Rust regex",
        url: "https://github.com/colbymchenry/codegraph/blob/6a056ec5db35172f9dc348f87b54ea415aa5169e/codegraph-kernel/src/docstring.rs#L59",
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
        index: 12186usize,
        id: "44fbb6c458a4323d",
        pattern: "^\\s*\\* ?",
        engine: "Rust regex",
        url: "https://github.com/denoland/deno_doc/blob/3f60f02414ba3e4087fd4d36e110c6fa1ee5bf41/src/util/swc.rs#L18",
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
        index: 10436usize,
        id: "0a30d4bc2c13323c",
        pattern: "^/*\\s*@ts-expect-error\\s*$",
        engine: "Rust regex",
        url: "https://github.com/denoland/deno_lint/blob/2dd8ec6b3796d4ae3a455456fa63b22f123e5cab/src/rules/ban_ts_comment.rs#L106",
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
        index: 10438usize,
        id: "6ee9c59675785101",
        pattern: "^/*\\s*@ts-nocheck\\s*$",
        engine: "Rust regex",
        url: "https://github.com/denoland/deno_lint/blob/2dd8ec6b3796d4ae3a455456fa63b22f123e5cab/src/rules/ban_ts_comment.rs#L110",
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
        index: 10437usize,
        id: "921dd82a0643df40",
        pattern: "^/*\\s*@ts-ignore\\s*$",
        engine: "Rust regex",
        url: "https://github.com/denoland/deno_lint/blob/2dd8ec6b3796d4ae3a455456fa63b22f123e5cab/src/rules/ban_ts_comment.rs#L108",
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
        index: 10973usize,
        id: "275cf94f8b21892b",
        pattern: "^[+-]?[\\d]+",
        engine: "Rust regex",
        url: "https://github.com/tikv/tikv/blob/1ef0a1961c2f1647736730dfe72eefd8251ab778/components/tidb_query_datatype/src/codec/mysql/time/interval.rs#L123",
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
        index: 11950usize,
        id: "dc08c6754b4b15bd",
        pattern: "^\\^?([\\w._/]+)/\\(\\?:\\.\\*/\\)\\?([\\w._]+)(\\(\\?:/\\|\\$\\))?$",
        engine: "Rust regex",
        url: "https://github.com/facebook/sapling/blob/ec5a6d75a0f6cccccdeeb78195281fcc4b532f93/eden/scm/lib/sparse/src/lib.rs#L768",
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
        index: 11949usize,
        id: "5bfc175a5ed9a964",
        pattern: "^\\^?([\\w._/]+)/\\(\\?!([\\w._/]+)\\)$",
        engine: "Rust regex",
        url: "https://github.com/facebook/sapling/blob/ec5a6d75a0f6cccccdeeb78195281fcc4b532f93/eden/scm/lib/sparse/src/lib.rs#L764",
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
        index: 11758usize,
        id: "cd46f350e3907b76",
        pattern: "^\\*{0,2}(\\w+):\\s*(.*)",
        engine: "Rust regex",
        url: "https://github.com/facebook/buck2/blob/6200659522f23add84a9cd842e6689ba7556caca/starlark-rust/starlark/src/docs/parse.rs#L389",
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
        index: 11951usize,
        id: "459b5122bbd82692",
        pattern: "^\\^?([\\w._/]+)/\\\\.\\.\\*$",
        engine: "Rust regex",
        url: "https://github.com/facebook/sapling/blob/ec5a6d75a0f6cccccdeeb78195281fcc4b532f93/eden/scm/lib/sparse/src/lib.rs#L773",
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
        index: 11766usize,
        id: "f841bab0889896a2",
        pattern: "^\\+?[1-9]\\d{1,14}$",
        engine: "Rust regex",
        url: "https://github.com/biomejs/biome/blob/e2fc03669886732ac9c768aa00f3ffae46241848/crates/biome_js_analyze/src/lint/security/no_secrets.rs#L369",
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
    fn setup_native_f66fbdbb9f58d802(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F66FBDBB9F58D802,
        GROUP_NAME,
        "count_rust_s_caused_by_f66fbdbb9f58d802"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f66fbdbb9f58d802)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f66fbdbb9f58d802)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f66fbdbb9f58d802)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f66fbdbb9f58d802)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f66fbdbb9f58d802)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f66fbdbb9f58d802)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f66fbdbb9f58d802)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f66fbdbb9f58d802)]
    #[bench::space_run(args = (8usize), setup = setup_native_f66fbdbb9f58d802)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f66fbdbb9f58d802)]
    #[bench::alternating(args = (10usize), setup = setup_native_f66fbdbb9f58d802)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f66fbdbb9f58d802)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f66fbdbb9f58d802)]
    fn native_f66fbdbb9f58d802(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f66fbdbb9f58d802"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f66fbdbb9f58d802(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F66FBDBB9F58D802,
        GROUP_NAME,
        "count_rust_s_caused_by_f66fbdbb9f58d802"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f66fbdbb9f58d802)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f66fbdbb9f58d802)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f66fbdbb9f58d802)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f66fbdbb9f58d802)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f66fbdbb9f58d802)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f66fbdbb9f58d802)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f66fbdbb9f58d802)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f66fbdbb9f58d802)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f66fbdbb9f58d802)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f66fbdbb9f58d802)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f66fbdbb9f58d802)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f66fbdbb9f58d802)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f66fbdbb9f58d802)]
    fn reference_f66fbdbb9f58d802(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f66fbdbb9f58d802"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4becc0567e38f4de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4BECC0567E38F4DE,
        GROUP_NAME,
        "count_rust_s_error_b_4becc0567e38f4de"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4becc0567e38f4de)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4becc0567e38f4de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4becc0567e38f4de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4becc0567e38f4de)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4becc0567e38f4de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4becc0567e38f4de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4becc0567e38f4de)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4becc0567e38f4de)]
    #[bench::space_run(args = (8usize), setup = setup_native_4becc0567e38f4de)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4becc0567e38f4de)]
    #[bench::alternating(args = (10usize), setup = setup_native_4becc0567e38f4de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4becc0567e38f4de)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4becc0567e38f4de)]
    fn native_4becc0567e38f4de(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4becc0567e38f4de"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4becc0567e38f4de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4BECC0567E38F4DE,
        GROUP_NAME,
        "count_rust_s_error_b_4becc0567e38f4de"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4becc0567e38f4de)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4becc0567e38f4de)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4becc0567e38f4de)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4becc0567e38f4de)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4becc0567e38f4de)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4becc0567e38f4de)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4becc0567e38f4de)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4becc0567e38f4de)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4becc0567e38f4de)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4becc0567e38f4de)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4becc0567e38f4de)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4becc0567e38f4de)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4becc0567e38f4de)]
    fn reference_4becc0567e38f4de(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4becc0567e38f4de"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eedd00ff800f60ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EEDD00FF800F60AD,
        GROUP_NAME,
        "count_rust_s_failed_b_eedd00ff800f60ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eedd00ff800f60ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eedd00ff800f60ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eedd00ff800f60ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eedd00ff800f60ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eedd00ff800f60ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eedd00ff800f60ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eedd00ff800f60ad)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eedd00ff800f60ad)]
    #[bench::space_run(args = (8usize), setup = setup_native_eedd00ff800f60ad)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eedd00ff800f60ad)]
    #[bench::alternating(args = (10usize), setup = setup_native_eedd00ff800f60ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eedd00ff800f60ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eedd00ff800f60ad)]
    fn native_eedd00ff800f60ad(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eedd00ff800f60ad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eedd00ff800f60ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EEDD00FF800F60AD,
        GROUP_NAME,
        "count_rust_s_failed_b_eedd00ff800f60ad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eedd00ff800f60ad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eedd00ff800f60ad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eedd00ff800f60ad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eedd00ff800f60ad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eedd00ff800f60ad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eedd00ff800f60ad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eedd00ff800f60ad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eedd00ff800f60ad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eedd00ff800f60ad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eedd00ff800f60ad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eedd00ff800f60ad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eedd00ff800f60ad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eedd00ff800f60ad)]
    fn reference_eedd00ff800f60ad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eedd00ff800f60ad"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a8e323ec6463b09b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A8E323EC6463B09B,
        GROUP_NAME,
        "count_rust_i_s_jsximportsource_s_a8e323ec6463b09b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a8e323ec6463b09b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a8e323ec6463b09b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a8e323ec6463b09b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a8e323ec6463b09b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a8e323ec6463b09b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a8e323ec6463b09b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a8e323ec6463b09b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a8e323ec6463b09b)]
    #[bench::space_run(args = (8usize), setup = setup_native_a8e323ec6463b09b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a8e323ec6463b09b)]
    #[bench::alternating(args = (10usize), setup = setup_native_a8e323ec6463b09b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a8e323ec6463b09b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a8e323ec6463b09b)]
    fn native_a8e323ec6463b09b(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a8e323ec6463b09b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a8e323ec6463b09b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A8E323EC6463B09B,
        GROUP_NAME,
        "count_rust_i_s_jsximportsource_s_a8e323ec6463b09b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a8e323ec6463b09b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a8e323ec6463b09b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a8e323ec6463b09b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a8e323ec6463b09b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a8e323ec6463b09b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a8e323ec6463b09b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a8e323ec6463b09b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a8e323ec6463b09b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a8e323ec6463b09b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a8e323ec6463b09b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a8e323ec6463b09b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a8e323ec6463b09b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a8e323ec6463b09b)]
    fn reference_a8e323ec6463b09b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a8e323ec6463b09b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6217cb41221626f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6217CB41221626F7,
        GROUP_NAME,
        "count_rust_i_s_jsxfrag_s_6217cb41221626f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6217cb41221626f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6217cb41221626f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6217cb41221626f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6217cb41221626f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6217cb41221626f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6217cb41221626f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6217cb41221626f7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6217cb41221626f7)]
    #[bench::space_run(args = (8usize), setup = setup_native_6217cb41221626f7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6217cb41221626f7)]
    #[bench::alternating(args = (10usize), setup = setup_native_6217cb41221626f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6217cb41221626f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6217cb41221626f7)]
    fn native_6217cb41221626f7(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6217cb41221626f7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6217cb41221626f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6217CB41221626F7,
        GROUP_NAME,
        "count_rust_i_s_jsxfrag_s_6217cb41221626f7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6217cb41221626f7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6217cb41221626f7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6217cb41221626f7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6217cb41221626f7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6217cb41221626f7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6217cb41221626f7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6217cb41221626f7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6217cb41221626f7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6217cb41221626f7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6217cb41221626f7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6217cb41221626f7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6217cb41221626f7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6217cb41221626f7)]
    fn reference_6217cb41221626f7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6217cb41221626f7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2a7f84ad258aefcb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2A7F84AD258AEFCB,
        GROUP_NAME,
        "count_rust_i_s_jsx_s_2a7f84ad258aefcb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2a7f84ad258aefcb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2a7f84ad258aefcb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2a7f84ad258aefcb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2a7f84ad258aefcb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2a7f84ad258aefcb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2a7f84ad258aefcb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2a7f84ad258aefcb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2a7f84ad258aefcb)]
    #[bench::space_run(args = (8usize), setup = setup_native_2a7f84ad258aefcb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2a7f84ad258aefcb)]
    #[bench::alternating(args = (10usize), setup = setup_native_2a7f84ad258aefcb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2a7f84ad258aefcb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2a7f84ad258aefcb)]
    fn native_2a7f84ad258aefcb(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2a7f84ad258aefcb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2a7f84ad258aefcb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2A7F84AD258AEFCB,
        GROUP_NAME,
        "count_rust_i_s_jsx_s_2a7f84ad258aefcb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2a7f84ad258aefcb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2a7f84ad258aefcb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2a7f84ad258aefcb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2a7f84ad258aefcb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2a7f84ad258aefcb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2a7f84ad258aefcb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2a7f84ad258aefcb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2a7f84ad258aefcb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2a7f84ad258aefcb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2a7f84ad258aefcb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2a7f84ad258aefcb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2a7f84ad258aefcb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2a7f84ad258aefcb)]
    fn reference_2a7f84ad258aefcb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2a7f84ad258aefcb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7c913577eb755878(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7C913577EB755878,
        GROUP_NAME,
        "count_rust_s_0_9a_f_7c913577eb755878"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7c913577eb755878)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7c913577eb755878)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7c913577eb755878)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7c913577eb755878)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7c913577eb755878)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7c913577eb755878)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7c913577eb755878)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7c913577eb755878)]
    #[bench::space_run(args = (8usize), setup = setup_native_7c913577eb755878)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7c913577eb755878)]
    #[bench::alternating(args = (10usize), setup = setup_native_7c913577eb755878)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7c913577eb755878)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7c913577eb755878)]
    fn native_7c913577eb755878(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7c913577eb755878"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7c913577eb755878(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7C913577EB755878,
        GROUP_NAME,
        "count_rust_s_0_9a_f_7c913577eb755878"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7c913577eb755878)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7c913577eb755878)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7c913577eb755878)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7c913577eb755878)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7c913577eb755878)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7c913577eb755878)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7c913577eb755878)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7c913577eb755878)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7c913577eb755878)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7c913577eb755878)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7c913577eb755878)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7c913577eb755878)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7c913577eb755878)]
    fn reference_7c913577eb755878(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7c913577eb755878"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3e13befd8bd2a9ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3E13BEFD8BD2A9ED,
        GROUP_NAME,
        "count_rust_s_s_s_d_3e13befd8bd2a9ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3e13befd8bd2a9ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3e13befd8bd2a9ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3e13befd8bd2a9ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3e13befd8bd2a9ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3e13befd8bd2a9ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3e13befd8bd2a9ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3e13befd8bd2a9ed)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3e13befd8bd2a9ed)]
    #[bench::space_run(args = (8usize), setup = setup_native_3e13befd8bd2a9ed)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3e13befd8bd2a9ed)]
    #[bench::alternating(args = (10usize), setup = setup_native_3e13befd8bd2a9ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3e13befd8bd2a9ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3e13befd8bd2a9ed)]
    fn native_3e13befd8bd2a9ed(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3e13befd8bd2a9ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3e13befd8bd2a9ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3E13BEFD8BD2A9ED,
        GROUP_NAME,
        "count_rust_s_s_s_d_3e13befd8bd2a9ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3e13befd8bd2a9ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3e13befd8bd2a9ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3e13befd8bd2a9ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3e13befd8bd2a9ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3e13befd8bd2a9ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3e13befd8bd2a9ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3e13befd8bd2a9ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3e13befd8bd2a9ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3e13befd8bd2a9ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3e13befd8bd2a9ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3e13befd8bd2a9ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3e13befd8bd2a9ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3e13befd8bd2a9ed)]
    fn reference_3e13befd8bd2a9ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3e13befd8bd2a9ed"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d3e2b6048fc96109(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D3E2B6048FC96109,
        GROUP_NAME,
        "count_rust_s_e_s_d3e2b6048fc96109"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d3e2b6048fc96109)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d3e2b6048fc96109)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d3e2b6048fc96109)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d3e2b6048fc96109)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d3e2b6048fc96109)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d3e2b6048fc96109)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d3e2b6048fc96109)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d3e2b6048fc96109)]
    #[bench::space_run(args = (8usize), setup = setup_native_d3e2b6048fc96109)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d3e2b6048fc96109)]
    #[bench::alternating(args = (10usize), setup = setup_native_d3e2b6048fc96109)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d3e2b6048fc96109)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d3e2b6048fc96109)]
    fn native_d3e2b6048fc96109(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d3e2b6048fc96109"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d3e2b6048fc96109(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D3E2B6048FC96109,
        GROUP_NAME,
        "count_rust_s_e_s_d3e2b6048fc96109"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d3e2b6048fc96109)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d3e2b6048fc96109)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d3e2b6048fc96109)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d3e2b6048fc96109)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d3e2b6048fc96109)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d3e2b6048fc96109)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d3e2b6048fc96109)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d3e2b6048fc96109)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d3e2b6048fc96109)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d3e2b6048fc96109)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d3e2b6048fc96109)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d3e2b6048fc96109)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d3e2b6048fc96109)]
    fn reference_d3e2b6048fc96109(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d3e2b6048fc96109"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ee07ef45acba03d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EE07EF45ACBA03D2,
        GROUP_NAME,
        "count_rust_s_at_d_d_ee07ef45acba03d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ee07ef45acba03d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ee07ef45acba03d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ee07ef45acba03d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ee07ef45acba03d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ee07ef45acba03d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ee07ef45acba03d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ee07ef45acba03d2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ee07ef45acba03d2)]
    #[bench::space_run(args = (8usize), setup = setup_native_ee07ef45acba03d2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ee07ef45acba03d2)]
    #[bench::alternating(args = (10usize), setup = setup_native_ee07ef45acba03d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ee07ef45acba03d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ee07ef45acba03d2)]
    fn native_ee07ef45acba03d2(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ee07ef45acba03d2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ee07ef45acba03d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EE07EF45ACBA03D2,
        GROUP_NAME,
        "count_rust_s_at_d_d_ee07ef45acba03d2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ee07ef45acba03d2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ee07ef45acba03d2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ee07ef45acba03d2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ee07ef45acba03d2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ee07ef45acba03d2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ee07ef45acba03d2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ee07ef45acba03d2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ee07ef45acba03d2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ee07ef45acba03d2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ee07ef45acba03d2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ee07ef45acba03d2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ee07ef45acba03d2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ee07ef45acba03d2)]
    fn reference_ee07ef45acba03d2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ee07ef45acba03d2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c380b90713c5b15c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C380B90713C5B15C,
        GROUP_NAME,
        "count_rust_go_d_c380b90713c5b15c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c380b90713c5b15c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c380b90713c5b15c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c380b90713c5b15c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c380b90713c5b15c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c380b90713c5b15c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c380b90713c5b15c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c380b90713c5b15c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c380b90713c5b15c)]
    #[bench::space_run(args = (8usize), setup = setup_native_c380b90713c5b15c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c380b90713c5b15c)]
    #[bench::alternating(args = (10usize), setup = setup_native_c380b90713c5b15c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c380b90713c5b15c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c380b90713c5b15c)]
    fn native_c380b90713c5b15c(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c380b90713c5b15c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c380b90713c5b15c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C380B90713C5B15C,
        GROUP_NAME,
        "count_rust_go_d_c380b90713c5b15c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c380b90713c5b15c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c380b90713c5b15c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c380b90713c5b15c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c380b90713c5b15c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c380b90713c5b15c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c380b90713c5b15c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c380b90713c5b15c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c380b90713c5b15c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c380b90713c5b15c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c380b90713c5b15c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c380b90713c5b15c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c380b90713c5b15c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c380b90713c5b15c)]
    fn reference_c380b90713c5b15c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c380b90713c5b15c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9a066fb9d937d336(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9A066FB9D937D336,
        GROUP_NAME,
        "count_rust_s_s_a_za_9a066fb9d937d336"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9a066fb9d937d336)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9a066fb9d937d336)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9a066fb9d937d336)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9a066fb9d937d336)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9a066fb9d937d336)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9a066fb9d937d336)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9a066fb9d937d336)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9a066fb9d937d336)]
    #[bench::space_run(args = (8usize), setup = setup_native_9a066fb9d937d336)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9a066fb9d937d336)]
    #[bench::alternating(args = (10usize), setup = setup_native_9a066fb9d937d336)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9a066fb9d937d336)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9a066fb9d937d336)]
    fn native_9a066fb9d937d336(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9a066fb9d937d336"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9a066fb9d937d336(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9A066FB9D937D336,
        GROUP_NAME,
        "count_rust_s_s_a_za_9a066fb9d937d336"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9a066fb9d937d336)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9a066fb9d937d336)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9a066fb9d937d336)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9a066fb9d937d336)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9a066fb9d937d336)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9a066fb9d937d336)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9a066fb9d937d336)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9a066fb9d937d336)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9a066fb9d937d336)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9a066fb9d937d336)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9a066fb9d937d336)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9a066fb9d937d336)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9a066fb9d937d336)]
    fn reference_9a066fb9d937d336(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9a066fb9d937d336"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3a41648e655900d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3A41648E655900D8,
        GROUP_NAME,
        "count_rust_ms_a_s_t_3a41648e655900d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3a41648e655900d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3a41648e655900d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3a41648e655900d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3a41648e655900d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3a41648e655900d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3a41648e655900d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3a41648e655900d8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3a41648e655900d8)]
    #[bench::space_run(args = (8usize), setup = setup_native_3a41648e655900d8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3a41648e655900d8)]
    #[bench::alternating(args = (10usize), setup = setup_native_3a41648e655900d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3a41648e655900d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3a41648e655900d8)]
    fn native_3a41648e655900d8(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3a41648e655900d8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3a41648e655900d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3A41648E655900D8,
        GROUP_NAME,
        "count_rust_ms_a_s_t_3a41648e655900d8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3a41648e655900d8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3a41648e655900d8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3a41648e655900d8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3a41648e655900d8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3a41648e655900d8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3a41648e655900d8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3a41648e655900d8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3a41648e655900d8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3a41648e655900d8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3a41648e655900d8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3a41648e655900d8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3a41648e655900d8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3a41648e655900d8)]
    fn reference_3a41648e655900d8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3a41648e655900d8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7ddc4873cda1f485(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7DDC4873CDA1F485,
        GROUP_NAME,
        "count_rust_i_s_0_9_7ddc4873cda1f485"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7ddc4873cda1f485)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7ddc4873cda1f485)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7ddc4873cda1f485)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7ddc4873cda1f485)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7ddc4873cda1f485)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7ddc4873cda1f485)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7ddc4873cda1f485)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7ddc4873cda1f485)]
    #[bench::space_run(args = (8usize), setup = setup_native_7ddc4873cda1f485)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7ddc4873cda1f485)]
    #[bench::alternating(args = (10usize), setup = setup_native_7ddc4873cda1f485)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7ddc4873cda1f485)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7ddc4873cda1f485)]
    fn native_7ddc4873cda1f485(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7ddc4873cda1f485"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7ddc4873cda1f485(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7DDC4873CDA1F485,
        GROUP_NAME,
        "count_rust_i_s_0_9_7ddc4873cda1f485"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7ddc4873cda1f485)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7ddc4873cda1f485)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7ddc4873cda1f485)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7ddc4873cda1f485)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7ddc4873cda1f485)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7ddc4873cda1f485)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7ddc4873cda1f485)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7ddc4873cda1f485)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7ddc4873cda1f485)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7ddc4873cda1f485)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7ddc4873cda1f485)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7ddc4873cda1f485)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7ddc4873cda1f485)]
    fn reference_7ddc4873cda1f485(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7ddc4873cda1f485"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9b3c0237c62ba039(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_9B3C0237C62BA039, GROUP_NAME, "count_rust_s_s_9b3c0237c62ba039")]
    #[bench::empty(args = (0usize), setup = setup_native_9b3c0237c62ba039)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9b3c0237c62ba039)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9b3c0237c62ba039)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9b3c0237c62ba039)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9b3c0237c62ba039)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9b3c0237c62ba039)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9b3c0237c62ba039)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9b3c0237c62ba039)]
    #[bench::space_run(args = (8usize), setup = setup_native_9b3c0237c62ba039)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9b3c0237c62ba039)]
    #[bench::alternating(args = (10usize), setup = setup_native_9b3c0237c62ba039)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9b3c0237c62ba039)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9b3c0237c62ba039)]
    fn native_9b3c0237c62ba039(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9b3c0237c62ba039"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9b3c0237c62ba039(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9B3C0237C62BA039,
        GROUP_NAME,
        "count_rust_s_s_9b3c0237c62ba039"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9b3c0237c62ba039)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9b3c0237c62ba039)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9b3c0237c62ba039)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9b3c0237c62ba039)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9b3c0237c62ba039)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9b3c0237c62ba039)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9b3c0237c62ba039)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9b3c0237c62ba039)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9b3c0237c62ba039)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9b3c0237c62ba039)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9b3c0237c62ba039)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9b3c0237c62ba039)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9b3c0237c62ba039)]
    fn reference_9b3c0237c62ba039(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9b3c0237c62ba039"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a95df1d8fb8ca8e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A95DF1D8FB8CA8E6,
        GROUP_NAME,
        "count_rust_s_at_s_a95df1d8fb8ca8e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a95df1d8fb8ca8e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a95df1d8fb8ca8e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a95df1d8fb8ca8e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a95df1d8fb8ca8e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a95df1d8fb8ca8e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a95df1d8fb8ca8e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a95df1d8fb8ca8e6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a95df1d8fb8ca8e6)]
    #[bench::space_run(args = (8usize), setup = setup_native_a95df1d8fb8ca8e6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a95df1d8fb8ca8e6)]
    #[bench::alternating(args = (10usize), setup = setup_native_a95df1d8fb8ca8e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a95df1d8fb8ca8e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a95df1d8fb8ca8e6)]
    fn native_a95df1d8fb8ca8e6(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a95df1d8fb8ca8e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a95df1d8fb8ca8e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A95DF1D8FB8CA8E6,
        GROUP_NAME,
        "count_rust_s_at_s_a95df1d8fb8ca8e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a95df1d8fb8ca8e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a95df1d8fb8ca8e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a95df1d8fb8ca8e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a95df1d8fb8ca8e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a95df1d8fb8ca8e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a95df1d8fb8ca8e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a95df1d8fb8ca8e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a95df1d8fb8ca8e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a95df1d8fb8ca8e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a95df1d8fb8ca8e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a95df1d8fb8ca8e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a95df1d8fb8ca8e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a95df1d8fb8ca8e6)]
    fn reference_a95df1d8fb8ca8e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a95df1d8fb8ca8e6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0a74a01b3c61c99e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0A74A01B3C61C99E,
        GROUP_NAME,
        "count_rust_s_s_w_s_0a74a01b3c61c99e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0a74a01b3c61c99e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0a74a01b3c61c99e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0a74a01b3c61c99e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0a74a01b3c61c99e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0a74a01b3c61c99e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0a74a01b3c61c99e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0a74a01b3c61c99e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0a74a01b3c61c99e)]
    #[bench::space_run(args = (8usize), setup = setup_native_0a74a01b3c61c99e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0a74a01b3c61c99e)]
    #[bench::alternating(args = (10usize), setup = setup_native_0a74a01b3c61c99e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0a74a01b3c61c99e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0a74a01b3c61c99e)]
    fn native_0a74a01b3c61c99e(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0a74a01b3c61c99e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0a74a01b3c61c99e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0A74A01B3C61C99E,
        GROUP_NAME,
        "count_rust_s_s_w_s_0a74a01b3c61c99e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0a74a01b3c61c99e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0a74a01b3c61c99e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0a74a01b3c61c99e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0a74a01b3c61c99e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0a74a01b3c61c99e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0a74a01b3c61c99e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0a74a01b3c61c99e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0a74a01b3c61c99e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0a74a01b3c61c99e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0a74a01b3c61c99e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0a74a01b3c61c99e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0a74a01b3c61c99e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0a74a01b3c61c99e)]
    fn reference_0a74a01b3c61c99e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0a74a01b3c61c99e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ebb2d44cdc05e571(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EBB2D44CDC05E571,
        GROUP_NAME,
        "count_rust_s_file_line_d_ebb2d44cdc05e571"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ebb2d44cdc05e571)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ebb2d44cdc05e571)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ebb2d44cdc05e571)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ebb2d44cdc05e571)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ebb2d44cdc05e571)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ebb2d44cdc05e571)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ebb2d44cdc05e571)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ebb2d44cdc05e571)]
    #[bench::space_run(args = (8usize), setup = setup_native_ebb2d44cdc05e571)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ebb2d44cdc05e571)]
    #[bench::alternating(args = (10usize), setup = setup_native_ebb2d44cdc05e571)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ebb2d44cdc05e571)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ebb2d44cdc05e571)]
    fn native_ebb2d44cdc05e571(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ebb2d44cdc05e571"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ebb2d44cdc05e571(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EBB2D44CDC05E571,
        GROUP_NAME,
        "count_rust_s_file_line_d_ebb2d44cdc05e571"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ebb2d44cdc05e571)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ebb2d44cdc05e571)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ebb2d44cdc05e571)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ebb2d44cdc05e571)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ebb2d44cdc05e571)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ebb2d44cdc05e571)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ebb2d44cdc05e571)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ebb2d44cdc05e571)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ebb2d44cdc05e571)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ebb2d44cdc05e571)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ebb2d44cdc05e571)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ebb2d44cdc05e571)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ebb2d44cdc05e571)]
    fn reference_ebb2d44cdc05e571(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ebb2d44cdc05e571"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a9223b3c0f44162a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A9223B3C0F44162A,
        GROUP_NAME,
        "count_rust_s_d_d_a9223b3c0f44162a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a9223b3c0f44162a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a9223b3c0f44162a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a9223b3c0f44162a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a9223b3c0f44162a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a9223b3c0f44162a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a9223b3c0f44162a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a9223b3c0f44162a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a9223b3c0f44162a)]
    #[bench::space_run(args = (8usize), setup = setup_native_a9223b3c0f44162a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a9223b3c0f44162a)]
    #[bench::alternating(args = (10usize), setup = setup_native_a9223b3c0f44162a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a9223b3c0f44162a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a9223b3c0f44162a)]
    fn native_a9223b3c0f44162a(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a9223b3c0f44162a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a9223b3c0f44162a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A9223B3C0F44162A,
        GROUP_NAME,
        "count_rust_s_d_d_a9223b3c0f44162a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a9223b3c0f44162a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a9223b3c0f44162a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a9223b3c0f44162a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a9223b3c0f44162a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a9223b3c0f44162a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a9223b3c0f44162a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a9223b3c0f44162a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a9223b3c0f44162a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a9223b3c0f44162a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a9223b3c0f44162a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a9223b3c0f44162a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a9223b3c0f44162a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a9223b3c0f44162a)]
    fn reference_a9223b3c0f44162a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a9223b3c0f44162a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_598591d9e4faf937(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_598591D9E4FAF937,
        GROUP_NAME,
        "count_rust_s_at_d_d_598591d9e4faf937"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_598591d9e4faf937)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_598591d9e4faf937)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_598591d9e4faf937)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_598591d9e4faf937)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_598591d9e4faf937)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_598591d9e4faf937)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_598591d9e4faf937)]
    #[bench::zero_run(args = (7usize), setup = setup_native_598591d9e4faf937)]
    #[bench::space_run(args = (8usize), setup = setup_native_598591d9e4faf937)]
    #[bench::newline_run(args = (9usize), setup = setup_native_598591d9e4faf937)]
    #[bench::alternating(args = (10usize), setup = setup_native_598591d9e4faf937)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_598591d9e4faf937)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_598591d9e4faf937)]
    fn native_598591d9e4faf937(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_598591d9e4faf937"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_598591d9e4faf937(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_598591D9E4FAF937,
        GROUP_NAME,
        "count_rust_s_at_d_d_598591d9e4faf937"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_598591d9e4faf937)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_598591d9e4faf937)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_598591d9e4faf937)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_598591d9e4faf937)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_598591d9e4faf937)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_598591d9e4faf937)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_598591d9e4faf937)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_598591d9e4faf937)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_598591d9e4faf937)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_598591d9e4faf937)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_598591d9e4faf937)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_598591d9e4faf937)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_598591d9e4faf937)]
    fn reference_598591d9e4faf937(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_598591d9e4faf937"
        );
        std::hint::black_box(result)
    }
    fn setup_native_784d854c6d8146b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_784D854C6D8146B8,
        GROUP_NAME,
        "count_rust_has_exceeded_quota_demandcon_784d854c6d8146b8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_784d854c6d8146b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_784d854c6d8146b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_784d854c6d8146b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_784d854c6d8146b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_784d854c6d8146b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_784d854c6d8146b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_784d854c6d8146b8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_784d854c6d8146b8)]
    #[bench::space_run(args = (8usize), setup = setup_native_784d854c6d8146b8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_784d854c6d8146b8)]
    #[bench::alternating(args = (10usize), setup = setup_native_784d854c6d8146b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_784d854c6d8146b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_784d854c6d8146b8)]
    fn native_784d854c6d8146b8(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_784d854c6d8146b8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_784d854c6d8146b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_784D854C6D8146B8,
        GROUP_NAME,
        "count_rust_has_exceeded_quota_demandcon_784d854c6d8146b8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_784d854c6d8146b8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_784d854c6d8146b8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_784d854c6d8146b8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_784d854c6d8146b8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_784d854c6d8146b8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_784d854c6d8146b8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_784d854c6d8146b8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_784d854c6d8146b8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_784d854c6d8146b8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_784d854c6d8146b8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_784d854c6d8146b8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_784d854c6d8146b8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_784d854c6d8146b8)]
    fn reference_784d854c6d8146b8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_784d854c6d8146b8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ff6bc241be9318e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FF6BC241BE9318E1,
        GROUP_NAME,
        "count_rust_a_s_s_ff6bc241be9318e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ff6bc241be9318e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ff6bc241be9318e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ff6bc241be9318e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ff6bc241be9318e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ff6bc241be9318e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ff6bc241be9318e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ff6bc241be9318e1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ff6bc241be9318e1)]
    #[bench::space_run(args = (8usize), setup = setup_native_ff6bc241be9318e1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ff6bc241be9318e1)]
    #[bench::alternating(args = (10usize), setup = setup_native_ff6bc241be9318e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ff6bc241be9318e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ff6bc241be9318e1)]
    fn native_ff6bc241be9318e1(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ff6bc241be9318e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ff6bc241be9318e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FF6BC241BE9318E1,
        GROUP_NAME,
        "count_rust_a_s_s_ff6bc241be9318e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ff6bc241be9318e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ff6bc241be9318e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ff6bc241be9318e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ff6bc241be9318e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ff6bc241be9318e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ff6bc241be9318e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ff6bc241be9318e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ff6bc241be9318e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ff6bc241be9318e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ff6bc241be9318e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ff6bc241be9318e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ff6bc241be9318e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ff6bc241be9318e1)]
    fn reference_ff6bc241be9318e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ff6bc241be9318e1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_44fbb6c458a4323d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_44FBB6C458A4323D, GROUP_NAME, "count_rust_s_44fbb6c458a4323d")]
    #[bench::empty(args = (0usize), setup = setup_native_44fbb6c458a4323d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_44fbb6c458a4323d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_44fbb6c458a4323d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_44fbb6c458a4323d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_44fbb6c458a4323d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_44fbb6c458a4323d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_44fbb6c458a4323d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_44fbb6c458a4323d)]
    #[bench::space_run(args = (8usize), setup = setup_native_44fbb6c458a4323d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_44fbb6c458a4323d)]
    #[bench::alternating(args = (10usize), setup = setup_native_44fbb6c458a4323d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_44fbb6c458a4323d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_44fbb6c458a4323d)]
    fn native_44fbb6c458a4323d(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_44fbb6c458a4323d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_44fbb6c458a4323d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_44FBB6C458A4323D,
        GROUP_NAME,
        "count_rust_s_44fbb6c458a4323d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_44fbb6c458a4323d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_44fbb6c458a4323d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_44fbb6c458a4323d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_44fbb6c458a4323d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_44fbb6c458a4323d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_44fbb6c458a4323d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_44fbb6c458a4323d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_44fbb6c458a4323d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_44fbb6c458a4323d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_44fbb6c458a4323d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_44fbb6c458a4323d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_44fbb6c458a4323d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_44fbb6c458a4323d)]
    fn reference_44fbb6c458a4323d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_44fbb6c458a4323d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0a30d4bc2c13323c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0A30D4BC2C13323C,
        GROUP_NAME,
        "count_rust_s_ts_expect_error_0a30d4bc2c13323c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0a30d4bc2c13323c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0a30d4bc2c13323c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0a30d4bc2c13323c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0a30d4bc2c13323c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0a30d4bc2c13323c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0a30d4bc2c13323c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0a30d4bc2c13323c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0a30d4bc2c13323c)]
    #[bench::space_run(args = (8usize), setup = setup_native_0a30d4bc2c13323c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0a30d4bc2c13323c)]
    #[bench::alternating(args = (10usize), setup = setup_native_0a30d4bc2c13323c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0a30d4bc2c13323c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0a30d4bc2c13323c)]
    fn native_0a30d4bc2c13323c(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0a30d4bc2c13323c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0a30d4bc2c13323c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0A30D4BC2C13323C,
        GROUP_NAME,
        "count_rust_s_ts_expect_error_0a30d4bc2c13323c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0a30d4bc2c13323c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0a30d4bc2c13323c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0a30d4bc2c13323c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0a30d4bc2c13323c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0a30d4bc2c13323c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0a30d4bc2c13323c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0a30d4bc2c13323c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0a30d4bc2c13323c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0a30d4bc2c13323c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0a30d4bc2c13323c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0a30d4bc2c13323c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0a30d4bc2c13323c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0a30d4bc2c13323c)]
    fn reference_0a30d4bc2c13323c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0a30d4bc2c13323c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6ee9c59675785101(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6EE9C59675785101,
        GROUP_NAME,
        "count_rust_s_ts_nocheck_s_6ee9c59675785101"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6ee9c59675785101)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6ee9c59675785101)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6ee9c59675785101)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6ee9c59675785101)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6ee9c59675785101)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6ee9c59675785101)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6ee9c59675785101)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6ee9c59675785101)]
    #[bench::space_run(args = (8usize), setup = setup_native_6ee9c59675785101)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6ee9c59675785101)]
    #[bench::alternating(args = (10usize), setup = setup_native_6ee9c59675785101)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6ee9c59675785101)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6ee9c59675785101)]
    fn native_6ee9c59675785101(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6ee9c59675785101"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6ee9c59675785101(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6EE9C59675785101,
        GROUP_NAME,
        "count_rust_s_ts_nocheck_s_6ee9c59675785101"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6ee9c59675785101)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6ee9c59675785101)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6ee9c59675785101)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6ee9c59675785101)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6ee9c59675785101)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6ee9c59675785101)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6ee9c59675785101)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6ee9c59675785101)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6ee9c59675785101)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6ee9c59675785101)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6ee9c59675785101)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6ee9c59675785101)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6ee9c59675785101)]
    fn reference_6ee9c59675785101(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6ee9c59675785101"
        );
        std::hint::black_box(result)
    }
    fn setup_native_921dd82a0643df40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_921DD82A0643DF40,
        GROUP_NAME,
        "count_rust_s_ts_ignore_s_921dd82a0643df40"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_921dd82a0643df40)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_921dd82a0643df40)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_921dd82a0643df40)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_921dd82a0643df40)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_921dd82a0643df40)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_921dd82a0643df40)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_921dd82a0643df40)]
    #[bench::zero_run(args = (7usize), setup = setup_native_921dd82a0643df40)]
    #[bench::space_run(args = (8usize), setup = setup_native_921dd82a0643df40)]
    #[bench::newline_run(args = (9usize), setup = setup_native_921dd82a0643df40)]
    #[bench::alternating(args = (10usize), setup = setup_native_921dd82a0643df40)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_921dd82a0643df40)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_921dd82a0643df40)]
    fn native_921dd82a0643df40(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_921dd82a0643df40"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_921dd82a0643df40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_921DD82A0643DF40,
        GROUP_NAME,
        "count_rust_s_ts_ignore_s_921dd82a0643df40"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_921dd82a0643df40)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_921dd82a0643df40)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_921dd82a0643df40)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_921dd82a0643df40)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_921dd82a0643df40)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_921dd82a0643df40)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_921dd82a0643df40)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_921dd82a0643df40)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_921dd82a0643df40)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_921dd82a0643df40)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_921dd82a0643df40)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_921dd82a0643df40)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_921dd82a0643df40)]
    fn reference_921dd82a0643df40(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_921dd82a0643df40"
        );
        std::hint::black_box(result)
    }
    fn setup_native_275cf94f8b21892b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_275CF94F8B21892B, GROUP_NAME, "count_rust_d_275cf94f8b21892b")]
    #[bench::empty(args = (0usize), setup = setup_native_275cf94f8b21892b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_275cf94f8b21892b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_275cf94f8b21892b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_275cf94f8b21892b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_275cf94f8b21892b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_275cf94f8b21892b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_275cf94f8b21892b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_275cf94f8b21892b)]
    #[bench::space_run(args = (8usize), setup = setup_native_275cf94f8b21892b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_275cf94f8b21892b)]
    #[bench::alternating(args = (10usize), setup = setup_native_275cf94f8b21892b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_275cf94f8b21892b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_275cf94f8b21892b)]
    fn native_275cf94f8b21892b(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_275cf94f8b21892b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_275cf94f8b21892b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_275CF94F8B21892B,
        GROUP_NAME,
        "count_rust_d_275cf94f8b21892b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_275cf94f8b21892b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_275cf94f8b21892b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_275cf94f8b21892b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_275cf94f8b21892b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_275cf94f8b21892b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_275cf94f8b21892b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_275cf94f8b21892b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_275cf94f8b21892b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_275cf94f8b21892b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_275cf94f8b21892b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_275cf94f8b21892b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_275cf94f8b21892b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_275cf94f8b21892b)]
    fn reference_275cf94f8b21892b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_275cf94f8b21892b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dc08c6754b4b15bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_DC08C6754B4B15BD, GROUP_NAME, "count_rust_w_w_dc08c6754b4b15bd")]
    #[bench::empty(args = (0usize), setup = setup_native_dc08c6754b4b15bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dc08c6754b4b15bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dc08c6754b4b15bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dc08c6754b4b15bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dc08c6754b4b15bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dc08c6754b4b15bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dc08c6754b4b15bd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dc08c6754b4b15bd)]
    #[bench::space_run(args = (8usize), setup = setup_native_dc08c6754b4b15bd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dc08c6754b4b15bd)]
    #[bench::alternating(args = (10usize), setup = setup_native_dc08c6754b4b15bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dc08c6754b4b15bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dc08c6754b4b15bd)]
    fn native_dc08c6754b4b15bd(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dc08c6754b4b15bd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dc08c6754b4b15bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DC08C6754B4B15BD,
        GROUP_NAME,
        "count_rust_w_w_dc08c6754b4b15bd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dc08c6754b4b15bd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dc08c6754b4b15bd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dc08c6754b4b15bd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dc08c6754b4b15bd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dc08c6754b4b15bd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dc08c6754b4b15bd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dc08c6754b4b15bd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dc08c6754b4b15bd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dc08c6754b4b15bd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dc08c6754b4b15bd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dc08c6754b4b15bd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dc08c6754b4b15bd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dc08c6754b4b15bd)]
    fn reference_dc08c6754b4b15bd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dc08c6754b4b15bd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5bfc175a5ed9a964(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_5BFC175A5ED9A964, GROUP_NAME, "count_rust_w_w_5bfc175a5ed9a964")]
    #[bench::empty(args = (0usize), setup = setup_native_5bfc175a5ed9a964)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5bfc175a5ed9a964)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5bfc175a5ed9a964)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5bfc175a5ed9a964)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5bfc175a5ed9a964)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5bfc175a5ed9a964)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5bfc175a5ed9a964)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5bfc175a5ed9a964)]
    #[bench::space_run(args = (8usize), setup = setup_native_5bfc175a5ed9a964)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5bfc175a5ed9a964)]
    #[bench::alternating(args = (10usize), setup = setup_native_5bfc175a5ed9a964)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5bfc175a5ed9a964)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5bfc175a5ed9a964)]
    fn native_5bfc175a5ed9a964(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5bfc175a5ed9a964"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5bfc175a5ed9a964(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5BFC175A5ED9A964,
        GROUP_NAME,
        "count_rust_w_w_5bfc175a5ed9a964"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5bfc175a5ed9a964)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5bfc175a5ed9a964)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5bfc175a5ed9a964)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5bfc175a5ed9a964)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5bfc175a5ed9a964)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5bfc175a5ed9a964)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5bfc175a5ed9a964)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5bfc175a5ed9a964)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5bfc175a5ed9a964)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5bfc175a5ed9a964)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5bfc175a5ed9a964)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5bfc175a5ed9a964)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5bfc175a5ed9a964)]
    fn reference_5bfc175a5ed9a964(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5bfc175a5ed9a964"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cd46f350e3907b76(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CD46F350E3907B76,
        GROUP_NAME,
        "count_rust_0_2_w_s_cd46f350e3907b76"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cd46f350e3907b76)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cd46f350e3907b76)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cd46f350e3907b76)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cd46f350e3907b76)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cd46f350e3907b76)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cd46f350e3907b76)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cd46f350e3907b76)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cd46f350e3907b76)]
    #[bench::space_run(args = (8usize), setup = setup_native_cd46f350e3907b76)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cd46f350e3907b76)]
    #[bench::alternating(args = (10usize), setup = setup_native_cd46f350e3907b76)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cd46f350e3907b76)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cd46f350e3907b76)]
    fn native_cd46f350e3907b76(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cd46f350e3907b76"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cd46f350e3907b76(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CD46F350E3907B76,
        GROUP_NAME,
        "count_rust_0_2_w_s_cd46f350e3907b76"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cd46f350e3907b76)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cd46f350e3907b76)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cd46f350e3907b76)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cd46f350e3907b76)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cd46f350e3907b76)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cd46f350e3907b76)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cd46f350e3907b76)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cd46f350e3907b76)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cd46f350e3907b76)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cd46f350e3907b76)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cd46f350e3907b76)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cd46f350e3907b76)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cd46f350e3907b76)]
    fn reference_cd46f350e3907b76(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cd46f350e3907b76"
        );
        std::hint::black_box(result)
    }
    fn setup_native_459b5122bbd82692(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_459B5122BBD82692, GROUP_NAME, "count_rust_w_459b5122bbd82692")]
    #[bench::empty(args = (0usize), setup = setup_native_459b5122bbd82692)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_459b5122bbd82692)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_459b5122bbd82692)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_459b5122bbd82692)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_459b5122bbd82692)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_459b5122bbd82692)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_459b5122bbd82692)]
    #[bench::zero_run(args = (7usize), setup = setup_native_459b5122bbd82692)]
    #[bench::space_run(args = (8usize), setup = setup_native_459b5122bbd82692)]
    #[bench::newline_run(args = (9usize), setup = setup_native_459b5122bbd82692)]
    #[bench::alternating(args = (10usize), setup = setup_native_459b5122bbd82692)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_459b5122bbd82692)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_459b5122bbd82692)]
    fn native_459b5122bbd82692(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_459b5122bbd82692"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_459b5122bbd82692(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_459B5122BBD82692,
        GROUP_NAME,
        "count_rust_w_459b5122bbd82692"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_459b5122bbd82692)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_459b5122bbd82692)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_459b5122bbd82692)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_459b5122bbd82692)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_459b5122bbd82692)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_459b5122bbd82692)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_459b5122bbd82692)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_459b5122bbd82692)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_459b5122bbd82692)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_459b5122bbd82692)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_459b5122bbd82692)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_459b5122bbd82692)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_459b5122bbd82692)]
    fn reference_459b5122bbd82692(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_459b5122bbd82692"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f841bab0889896a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F841BAB0889896A2,
        GROUP_NAME,
        "count_rust_1_9_d_1_f841bab0889896a2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f841bab0889896a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f841bab0889896a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f841bab0889896a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f841bab0889896a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f841bab0889896a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f841bab0889896a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f841bab0889896a2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f841bab0889896a2)]
    #[bench::space_run(args = (8usize), setup = setup_native_f841bab0889896a2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f841bab0889896a2)]
    #[bench::alternating(args = (10usize), setup = setup_native_f841bab0889896a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f841bab0889896a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f841bab0889896a2)]
    fn native_f841bab0889896a2(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f841bab0889896a2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f841bab0889896a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F841BAB0889896A2,
        GROUP_NAME,
        "count_rust_1_9_d_1_f841bab0889896a2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f841bab0889896a2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f841bab0889896a2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f841bab0889896a2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f841bab0889896a2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f841bab0889896a2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f841bab0889896a2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f841bab0889896a2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f841bab0889896a2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f841bab0889896a2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f841bab0889896a2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f841bab0889896a2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f841bab0889896a2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f841bab0889896a2)]
    fn reference_f841bab0889896a2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f841bab0889896a2"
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
                criterion::BenchmarkId::new(NATIVE_F66FBDBB9F58D802.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f66fbdbb9f58d802(regime);
                    bencher.iter(|| native_f66fbdbb9f58d802(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F66FBDBB9F58D802.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f66fbdbb9f58d802(regime);
                    bencher.iter(|| reference_f66fbdbb9f58d802(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4BECC0567E38F4DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4becc0567e38f4de(regime);
                    bencher.iter(|| native_4becc0567e38f4de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4BECC0567E38F4DE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4becc0567e38f4de(regime);
                    bencher.iter(|| reference_4becc0567e38f4de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EEDD00FF800F60AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eedd00ff800f60ad(regime);
                    bencher.iter(|| native_eedd00ff800f60ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EEDD00FF800F60AD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eedd00ff800f60ad(regime);
                    bencher.iter(|| reference_eedd00ff800f60ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A8E323EC6463B09B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a8e323ec6463b09b(regime);
                    bencher.iter(|| native_a8e323ec6463b09b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A8E323EC6463B09B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a8e323ec6463b09b(regime);
                    bencher.iter(|| reference_a8e323ec6463b09b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6217CB41221626F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6217cb41221626f7(regime);
                    bencher.iter(|| native_6217cb41221626f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6217CB41221626F7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6217cb41221626f7(regime);
                    bencher.iter(|| reference_6217cb41221626f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2A7F84AD258AEFCB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2a7f84ad258aefcb(regime);
                    bencher.iter(|| native_2a7f84ad258aefcb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2A7F84AD258AEFCB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2a7f84ad258aefcb(regime);
                    bencher.iter(|| reference_2a7f84ad258aefcb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7C913577EB755878.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7c913577eb755878(regime);
                    bencher.iter(|| native_7c913577eb755878(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7C913577EB755878.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7c913577eb755878(regime);
                    bencher.iter(|| reference_7c913577eb755878(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3E13BEFD8BD2A9ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3e13befd8bd2a9ed(regime);
                    bencher.iter(|| native_3e13befd8bd2a9ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3E13BEFD8BD2A9ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3e13befd8bd2a9ed(regime);
                    bencher.iter(|| reference_3e13befd8bd2a9ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D3E2B6048FC96109.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d3e2b6048fc96109(regime);
                    bencher.iter(|| native_d3e2b6048fc96109(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D3E2B6048FC96109.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d3e2b6048fc96109(regime);
                    bencher.iter(|| reference_d3e2b6048fc96109(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EE07EF45ACBA03D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ee07ef45acba03d2(regime);
                    bencher.iter(|| native_ee07ef45acba03d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EE07EF45ACBA03D2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ee07ef45acba03d2(regime);
                    bencher.iter(|| reference_ee07ef45acba03d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C380B90713C5B15C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c380b90713c5b15c(regime);
                    bencher.iter(|| native_c380b90713c5b15c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C380B90713C5B15C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c380b90713c5b15c(regime);
                    bencher.iter(|| reference_c380b90713c5b15c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9A066FB9D937D336.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9a066fb9d937d336(regime);
                    bencher.iter(|| native_9a066fb9d937d336(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9A066FB9D937D336.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9a066fb9d937d336(regime);
                    bencher.iter(|| reference_9a066fb9d937d336(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3A41648E655900D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3a41648e655900d8(regime);
                    bencher.iter(|| native_3a41648e655900d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3A41648E655900D8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3a41648e655900d8(regime);
                    bencher.iter(|| reference_3a41648e655900d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7DDC4873CDA1F485.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7ddc4873cda1f485(regime);
                    bencher.iter(|| native_7ddc4873cda1f485(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7DDC4873CDA1F485.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7ddc4873cda1f485(regime);
                    bencher.iter(|| reference_7ddc4873cda1f485(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9B3C0237C62BA039.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9b3c0237c62ba039(regime);
                    bencher.iter(|| native_9b3c0237c62ba039(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9B3C0237C62BA039.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9b3c0237c62ba039(regime);
                    bencher.iter(|| reference_9b3c0237c62ba039(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A95DF1D8FB8CA8E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a95df1d8fb8ca8e6(regime);
                    bencher.iter(|| native_a95df1d8fb8ca8e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A95DF1D8FB8CA8E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a95df1d8fb8ca8e6(regime);
                    bencher.iter(|| reference_a95df1d8fb8ca8e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0A74A01B3C61C99E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0a74a01b3c61c99e(regime);
                    bencher.iter(|| native_0a74a01b3c61c99e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0A74A01B3C61C99E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0a74a01b3c61c99e(regime);
                    bencher.iter(|| reference_0a74a01b3c61c99e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EBB2D44CDC05E571.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ebb2d44cdc05e571(regime);
                    bencher.iter(|| native_ebb2d44cdc05e571(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EBB2D44CDC05E571.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ebb2d44cdc05e571(regime);
                    bencher.iter(|| reference_ebb2d44cdc05e571(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A9223B3C0F44162A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a9223b3c0f44162a(regime);
                    bencher.iter(|| native_a9223b3c0f44162a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A9223B3C0F44162A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a9223b3c0f44162a(regime);
                    bencher.iter(|| reference_a9223b3c0f44162a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_598591D9E4FAF937.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_598591d9e4faf937(regime);
                    bencher.iter(|| native_598591d9e4faf937(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_598591D9E4FAF937.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_598591d9e4faf937(regime);
                    bencher.iter(|| reference_598591d9e4faf937(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_784D854C6D8146B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_784d854c6d8146b8(regime);
                    bencher.iter(|| native_784d854c6d8146b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_784D854C6D8146B8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_784d854c6d8146b8(regime);
                    bencher.iter(|| reference_784d854c6d8146b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FF6BC241BE9318E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ff6bc241be9318e1(regime);
                    bencher.iter(|| native_ff6bc241be9318e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FF6BC241BE9318E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ff6bc241be9318e1(regime);
                    bencher.iter(|| reference_ff6bc241be9318e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_44FBB6C458A4323D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_44fbb6c458a4323d(regime);
                    bencher.iter(|| native_44fbb6c458a4323d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_44FBB6C458A4323D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_44fbb6c458a4323d(regime);
                    bencher.iter(|| reference_44fbb6c458a4323d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0A30D4BC2C13323C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0a30d4bc2c13323c(regime);
                    bencher.iter(|| native_0a30d4bc2c13323c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0A30D4BC2C13323C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0a30d4bc2c13323c(regime);
                    bencher.iter(|| reference_0a30d4bc2c13323c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6EE9C59675785101.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6ee9c59675785101(regime);
                    bencher.iter(|| native_6ee9c59675785101(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6EE9C59675785101.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6ee9c59675785101(regime);
                    bencher.iter(|| reference_6ee9c59675785101(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_921DD82A0643DF40.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_921dd82a0643df40(regime);
                    bencher.iter(|| native_921dd82a0643df40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_921DD82A0643DF40.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_921dd82a0643df40(regime);
                    bencher.iter(|| reference_921dd82a0643df40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_275CF94F8B21892B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_275cf94f8b21892b(regime);
                    bencher.iter(|| native_275cf94f8b21892b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_275CF94F8B21892B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_275cf94f8b21892b(regime);
                    bencher.iter(|| reference_275cf94f8b21892b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DC08C6754B4B15BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dc08c6754b4b15bd(regime);
                    bencher.iter(|| native_dc08c6754b4b15bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DC08C6754B4B15BD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dc08c6754b4b15bd(regime);
                    bencher.iter(|| reference_dc08c6754b4b15bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5BFC175A5ED9A964.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5bfc175a5ed9a964(regime);
                    bencher.iter(|| native_5bfc175a5ed9a964(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5BFC175A5ED9A964.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5bfc175a5ed9a964(regime);
                    bencher.iter(|| reference_5bfc175a5ed9a964(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CD46F350E3907B76.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cd46f350e3907b76(regime);
                    bencher.iter(|| native_cd46f350e3907b76(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CD46F350E3907B76.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cd46f350e3907b76(regime);
                    bencher.iter(|| reference_cd46f350e3907b76(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_459B5122BBD82692.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_459b5122bbd82692(regime);
                    bencher.iter(|| native_459b5122bbd82692(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_459B5122BBD82692.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_459b5122bbd82692(regime);
                    bencher.iter(|| reference_459b5122bbd82692(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F841BAB0889896A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f841bab0889896a2(regime);
                    bencher.iter(|| native_f841bab0889896a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F841BAB0889896A2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f841bab0889896a2(regime);
                    bencher.iter(|| reference_f841bab0889896a2(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_F66FBDBB9F58D802 , REFERENCE_F66FBDBB9F58D802 , NATIVE_4BECC0567E38F4DE , REFERENCE_4BECC0567E38F4DE , NATIVE_EEDD00FF800F60AD , REFERENCE_EEDD00FF800F60AD , NATIVE_A8E323EC6463B09B , REFERENCE_A8E323EC6463B09B , NATIVE_6217CB41221626F7 , REFERENCE_6217CB41221626F7 , NATIVE_2A7F84AD258AEFCB , REFERENCE_2A7F84AD258AEFCB , NATIVE_7C913577EB755878 , REFERENCE_7C913577EB755878 , NATIVE_3E13BEFD8BD2A9ED , REFERENCE_3E13BEFD8BD2A9ED , NATIVE_D3E2B6048FC96109 , REFERENCE_D3E2B6048FC96109 , NATIVE_EE07EF45ACBA03D2 , REFERENCE_EE07EF45ACBA03D2 , NATIVE_C380B90713C5B15C , REFERENCE_C380B90713C5B15C , NATIVE_9A066FB9D937D336 , REFERENCE_9A066FB9D937D336 , NATIVE_3A41648E655900D8 , REFERENCE_3A41648E655900D8 , NATIVE_7DDC4873CDA1F485 , REFERENCE_7DDC4873CDA1F485 , NATIVE_9B3C0237C62BA039 , REFERENCE_9B3C0237C62BA039 , NATIVE_A95DF1D8FB8CA8E6 , REFERENCE_A95DF1D8FB8CA8E6 , NATIVE_0A74A01B3C61C99E , REFERENCE_0A74A01B3C61C99E , NATIVE_EBB2D44CDC05E571 , REFERENCE_EBB2D44CDC05E571 , NATIVE_A9223B3C0F44162A , REFERENCE_A9223B3C0F44162A , NATIVE_598591D9E4FAF937 , REFERENCE_598591D9E4FAF937 , NATIVE_784D854C6D8146B8 , REFERENCE_784D854C6D8146B8 , NATIVE_FF6BC241BE9318E1 , REFERENCE_FF6BC241BE9318E1 , NATIVE_44FBB6C458A4323D , REFERENCE_44FBB6C458A4323D , NATIVE_0A30D4BC2C13323C , REFERENCE_0A30D4BC2C13323C , NATIVE_6EE9C59675785101 , REFERENCE_6EE9C59675785101 , NATIVE_921DD82A0643DF40 , REFERENCE_921DD82A0643DF40 , NATIVE_275CF94F8B21892B , REFERENCE_275CF94F8B21892B , NATIVE_DC08C6754B4B15BD , REFERENCE_DC08C6754B4B15BD , NATIVE_5BFC175A5ED9A964 , REFERENCE_5BFC175A5ED9A964 , NATIVE_CD46F350E3907B76 , REFERENCE_CD46F350E3907B76 , NATIVE_459B5122BBD82692 , REFERENCE_459B5122BBD82692 , NATIVE_F841BAB0889896A2 , REFERENCE_F841BAB0889896A2] , } , } ,);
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
