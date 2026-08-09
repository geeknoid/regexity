//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_repeat_unicode_anchored_005";
regexity::regex!(Native0, "^poetry\\s+shell", dialect = Rust);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native1, "^\\[.+\\]: ", dialect = Rust);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native2, "^pipenv\\s+shell", dialect = Rust);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "^Binary files .+ differ$", dialect = Rust);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "^aws-vault\\s+exec\\b", dialect = Rust);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "^sw\\d+-\\d+_", dialect = Rust);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "^pyemscripten_(?:\\d+)_(?:\\d+)_wasm32$",
    dialect = Rust
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native7, "^error\\[E\\d+\\]:.*$", dialect = Rust);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, "^\\(\\d+ rows?\\)$", dialect = Rust);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "(?s)^Exit code:\\s*(-?\\d+).*?Output:\\n(.*)$",
    dialect = Rust
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "^====\\s*([A-Za-z0-9_]+)\\s*====\\s*$",
    dialect = Rust
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Native11, "^\\*[^/]*$", dialect = Rust);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "^---\\s*$", dialect = Rust);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "^android-.*$", dialect = Rust);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Native14, "^Traceback.*$", dialect = Rust);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Native15, "^# .*$\\n", dialect = Rust);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, "(?i)^/\\s*<reference\\s.*?/>", dialect = Rust);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Native17,
    "(?s)^---\\s*\\n.*?\\n---\\s*\\n(.*)$",
    dialect = Rust
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Native18, "\\A//[/!]?\\s?", dialect = Rust);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Native19, "\\A#\\s?", dialect = Rust);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Native20, "\\A--\\s?", dialect = Rust);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Native21, "^@!?U?P\\w+\\s+@!?U?P\\w+", dialect = Rust);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Native22, "^https?://[^\\s/$.?#].[^\\s]*$", dialect = Rust);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Native23, "^help\\sdocs\\s(\\w{1,})$", dialect = Rust);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Native24, "^help\\serror\\s(\\w{1,})$", dialect = Rust);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Native25,
    "(?m)^(\\S[^\\n]*)\\s+@fields\\s*\\(([^)]+)\\)",
    dialect = Rust
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Native26,
    "(?m)^\\s+\\w*span\\w*: \\d+\\.\\.\\d+,\\n",
    dialect = Rust
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Native27,
    "(?m)^\\s+\\w*span\\w*: Span \\{[^}]*\\},\\n",
    dialect = Rust
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Native28, "(?m)^ +(.*) *$", dialect = Rust);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Native29, "(?m)^#+.+", dialect = Rust);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Native30, "(?m)^\\s{4}[\\w\\-]+", dialect = Rust);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Native31, "(?m)^#{1,6}[ \\t]+(.+)$", dialect = Rust);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 14196usize,
        id: "74ffc141216d04b0",
        pattern: "^poetry\\s+shell",
        engine: "Rust regex",
        url: "https://github.com/warpdotdev/warp/blob/066ec71b736fc3755e29f58f733deadbdac3d1af/app/src/terminal/warpify/settings.rs#L243",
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
        index: 14010usize,
        id: "93d23a623cf8e6c6",
        pattern: "^\\[.+\\]: ",
        engine: "Rust regex",
        url: "https://github.com/rust-lang/rust/blob/6bb812b714cce8e08864b7b569303f25ab08eaad/src/doc/rustc-dev-guide/ci/sembr/src/main.rs#L25",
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
        index: 14197usize,
        id: "d11f5ae5e8363a8d",
        pattern: "^pipenv\\s+shell",
        engine: "Rust regex",
        url: "https://github.com/warpdotdev/warp/blob/066ec71b736fc3755e29f58f733deadbdac3d1af/app/src/terminal/warpify/settings.rs#L244",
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
        index: 14461usize,
        id: "eca7883c73e882f2",
        pattern: "^Binary files .+ differ$",
        engine: "Rust regex",
        url: "https://github.com/diegonmarcos/cloud-u-containers/blob/df3825f078ebc0c0c3ff0747ec65d3afc00a716b/user-ai_my-ai-api/src/code/vendor/headroom/crates/headroom-core/src/transforms/diff_compressor.rs#L666",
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
        index: 14201usize,
        id: "05838ecf3634e110",
        pattern: "^aws-vault\\s+exec\\b",
        engine: "Rust regex",
        url: "https://github.com/warpdotdev/warp/blob/066ec71b736fc3755e29f58f733deadbdac3d1af/app/src/terminal/warpify/settings.rs#L266",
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
        index: 14364usize,
        id: "44c85c2548e530d9",
        pattern: "^sw\\d+-\\d+_",
        engine: "Rust regex",
        url: "https://github.com/deanyou/virtuoso-cli/blob/d259fbfc3296210e4b94111269149eb420e720f8/src/spectre/parsers.rs#L190",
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
        index: 12805usize,
        id: "9a904a3348ed5ac0",
        pattern: "^pyemscripten_(?:\\d+)_(?:\\d+)_wasm32$",
        engine: "Rust regex",
        url: "https://github.com/PyO3/maturin/blob/479658ad9bce22c6e4955b2e47182111c166e37c/src/target/legacy_py.rs#L23",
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
        index: 14033usize,
        id: "f69041e74d7b01ad",
        pattern: "^error\\[E\\d+\\]:.*$",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/rust/runner.rs#L25",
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
        index: 14170usize,
        id: "6b36317b505a5845",
        pattern: "^\\(\\d+ rows?\\)$",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/cloud/psql_cmd.rs#L19",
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
        index: 14881usize,
        id: "e04fb8cdd1c9eca9",
        pattern: "(?s)^Exit code:\\s*(-?\\d+).*?Output:\\n(.*)$",
        engine: "Rust regex",
        url: "https://github.com/az9713/codex-cli-tutorial/blob/30e832c6a5d8bfdf8b1da1314aa03a84f86d83e7/codex-rs/core/tests/suite/request_permissions.rs#L67",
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
        index: 14603usize,
        id: "034bd73a670572f7",
        pattern: "^====\\s*([A-Za-z0-9_]+)\\s*====\\s*$",
        engine: "Rust regex",
        url: "https://github.com/zsrv/zed-runescript/blob/5878154e45b6215df28eb4dc84b532fccc681927/server/src/maps/parser.rs#L124",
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
        index: 14427usize,
        id: "02caf117d8bec1ec",
        pattern: "^\\*[^/]*$",
        engine: "Rust regex",
        url: "https://github.com/bounded-systems/hooksmith/blob/38793641efca1fe4c52a0d758dbd4c8ddf30dedf/crates/scripts/agreement_validator.rs#L242",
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
        index: 10320usize,
        id: "5a504679da610825",
        pattern: "^---\\s*$",
        engine: "Rust regex",
        url: "https://github.com/biomejs/biome/blob/e2fc03669886732ac9c768aa00f3ffae46241848/crates/biome_service/src/file_handlers/astro.rs#L25",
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
        index: 12375usize,
        id: "690b9bb1ea4b9305",
        pattern: "^android-.*$",
        engine: "Rust regex",
        url: "https://github.com/facebook/buck2/blob/6200659522f23add84a9cd842e6689ba7556caca/app/buck2_core/src/provider/flavors.rs#L26",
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
        index: 14035usize,
        id: "76d6bd60a007f533",
        pattern: "^Traceback.*$",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/rust/runner.rs#L28",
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
        index: 8637usize,
        id: "76a7c2aebc8c60f4",
        pattern: "^# .*$\\n",
        engine: "Rust regex",
        url: "https://github.com/facebook/buck2/blob/6200659522f23add84a9cd842e6689ba7556caca/starlark-rust/starlark/src/docs/parse.rs#L218",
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
        index: 1565usize,
        id: "9c91eb860758d662",
        pattern: "(?i)^/\\s*<reference\\s.*?/>",
        engine: "Rust regex",
        url: "https://github.com/denoland/deno_lint/blob/2dd8ec6b3796d4ae3a455456fa63b22f123e5cab/src/rules/no_invalid_triple_slash_reference.rs#L95",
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
        index: 14886usize,
        id: "f549219d9afec486",
        pattern: "(?s)^---\\s*\\n.*?\\n---\\s*\\n(.*)$",
        engine: "Rust regex",
        url: "https://github.com/linksplatform/mem-rs/blob/c373135da4dec66c946b504bb455af4aec732816/scripts/collect-changelog.rs#L98",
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
        index: 14113usize,
        id: "9397b6443c4c04a5",
        pattern: "\\A//[/!]?\\s?",
        engine: "Rust regex",
        url: "https://github.com/colbymchenry/codegraph/blob/6a056ec5db35172f9dc348f87b54ea415aa5169e/codegraph-kernel/src/docstring.rs#L55",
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
        index: 14115usize,
        id: "26e0cd1081e1c07b",
        pattern: "\\A#\\s?",
        engine: "Rust regex",
        url: "https://github.com/colbymchenry/codegraph/blob/6a056ec5db35172f9dc348f87b54ea415aa5169e/codegraph-kernel/src/docstring.rs#L57",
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
        index: 14114usize,
        id: "755753beda568de2",
        pattern: "\\A--\\s?",
        engine: "Rust regex",
        url: "https://github.com/colbymchenry/codegraph/blob/6a056ec5db35172f9dc348f87b54ea415aa5169e/codegraph-kernel/src/docstring.rs#L56",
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
        index: 14748usize,
        id: "9ad51c59739a495d",
        pattern: "^@!?U?P\\w+\\s+@!?U?P\\w+",
        engine: "Rust regex",
        url: "https://github.com/kacper-daftcode/cubit/blob/1eb8dc68d977c323fb6a24a60b8b76cc0813bc59/src/parser.rs#L526",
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
        index: 14613usize,
        id: "9e07f91423fe7dc6",
        pattern: "^https?://[^\\s/$.?#].[^\\s]*$",
        engine: "Rust regex",
        url: "https://github.com/altinakseven/avante.nvim/blob/22965dfb7dda53a11825d3dc9cf6a85b23931c1c/crates/avante-tokenizers/src/lib.rs#L32",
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
        index: 12562usize,
        id: "1052e71d4feeef34",
        pattern: "^help\\sdocs\\s(\\w{1,})$",
        engine: "Rust regex",
        url: "https://github.com/vectordotdev/vrl/blob/eae43fef51bbe122a87281b5edfae5e03fe8d168/src/cli/repl.rs#L157",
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
        index: 12563usize,
        id: "b5fa78e3d76f75f9",
        pattern: "^help\\serror\\s(\\w{1,})$",
        engine: "Rust regex",
        url: "https://github.com/vectordotdev/vrl/blob/eae43fef51bbe122a87281b5edfae5e03fe8d168/src/cli/repl.rs#L158",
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
        index: 14366usize,
        id: "a02c2ec0b13e6930",
        pattern: "(?m)^(\\S[^\\n]*)\\s+@fields\\s*\\(([^)]+)\\)",
        engine: "Rust regex",
        url: "https://github.com/deanyou/virtuoso-cli/blob/d259fbfc3296210e4b94111269149eb420e720f8/src/spectre/parsers.rs#L775",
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
        index: 1691usize,
        id: "033e5ecabe6fda5a",
        pattern: "(?m)^\\s+\\w*span\\w*: \\d+\\.\\.\\d+,\\n",
        engine: "Rust regex",
        url: "https://github.com/swc-project/swc/blob/b4d11a99fd79c54486a9466c1477a9eb0e07b443/crates/swc-ast-explorer/src/format.rs#L47",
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
        index: 1690usize,
        id: "c6a6a6f8920af601",
        pattern: "(?m)^\\s+\\w*span\\w*: Span \\{[^}]*\\},\\n",
        engine: "Rust regex",
        url: "https://github.com/swc-project/swc/blob/b4d11a99fd79c54486a9466c1477a9eb0e07b443/crates/swc-ast-explorer/src/format.rs#L43",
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
        index: 1655usize,
        id: "33eec89f80a8811c",
        pattern: "(?m)^ +(.*) *$",
        engine: "Rust regex",
        url: "https://github.com/medialab/xan/blob/60a89e5e2644400dec0f227f0d75ef3962ef92ed/src/moonblade/scrape.rs#L34",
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
        index: 1662usize,
        id: "a1408d2d255adbc5",
        pattern: "(?m)^#+.+",
        engine: "Rust regex",
        url: "https://github.com/medialab/xan/blob/60a89e5e2644400dec0f227f0d75ef3962ef92ed/src/util.rs#L67",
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
        index: 1692usize,
        id: "d50aff5a811e7b0c",
        pattern: "(?m)^\\s{4}[\\w\\-]+",
        engine: "Rust regex",
        url: "https://github.com/medialab/xan/blob/60a89e5e2644400dec0f227f0d75ef3962ef92ed/src/util.rs#L68",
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
        index: 14843usize,
        id: "c7eb422da33c9625",
        pattern: "(?m)^#{1,6}[ \\t]+(.+)$",
        engine: "Rust regex",
        url: "https://github.com/kawagami/api-server-axum/blob/998c94075871ed5b1d02b8c294ef5ee67f4087fa/backend/src/services/blogs.rs#L66",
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
    fn setup_native_74ffc141216d04b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_74FFC141216D04B0,
        GROUP_NAME,
        "count_rust_poetry_s_shell_74ffc141216d04b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_74ffc141216d04b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_74ffc141216d04b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_74ffc141216d04b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_74ffc141216d04b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_74ffc141216d04b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_74ffc141216d04b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_74ffc141216d04b0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_74ffc141216d04b0)]
    #[bench::space_run(args = (8usize), setup = setup_native_74ffc141216d04b0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_74ffc141216d04b0)]
    #[bench::alternating(args = (10usize), setup = setup_native_74ffc141216d04b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_74ffc141216d04b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_74ffc141216d04b0)]
    fn native_74ffc141216d04b0(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_74ffc141216d04b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_74ffc141216d04b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_74FFC141216D04B0,
        GROUP_NAME,
        "count_rust_poetry_s_shell_74ffc141216d04b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_74ffc141216d04b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_74ffc141216d04b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_74ffc141216d04b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_74ffc141216d04b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_74ffc141216d04b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_74ffc141216d04b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_74ffc141216d04b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_74ffc141216d04b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_74ffc141216d04b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_74ffc141216d04b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_74ffc141216d04b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_74ffc141216d04b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_74ffc141216d04b0)]
    fn reference_74ffc141216d04b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_74ffc141216d04b0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_93d23a623cf8e6c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_93D23A623CF8E6C6,
        GROUP_NAME,
        "count_rust_pattern_93d23a623cf8e6c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_93d23a623cf8e6c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_93d23a623cf8e6c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_93d23a623cf8e6c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_93d23a623cf8e6c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_93d23a623cf8e6c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_93d23a623cf8e6c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_93d23a623cf8e6c6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_93d23a623cf8e6c6)]
    #[bench::space_run(args = (8usize), setup = setup_native_93d23a623cf8e6c6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_93d23a623cf8e6c6)]
    #[bench::alternating(args = (10usize), setup = setup_native_93d23a623cf8e6c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_93d23a623cf8e6c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_93d23a623cf8e6c6)]
    fn native_93d23a623cf8e6c6(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_93d23a623cf8e6c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_93d23a623cf8e6c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_93D23A623CF8E6C6,
        GROUP_NAME,
        "count_rust_pattern_93d23a623cf8e6c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_93d23a623cf8e6c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_93d23a623cf8e6c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_93d23a623cf8e6c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_93d23a623cf8e6c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_93d23a623cf8e6c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_93d23a623cf8e6c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_93d23a623cf8e6c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_93d23a623cf8e6c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_93d23a623cf8e6c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_93d23a623cf8e6c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_93d23a623cf8e6c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_93d23a623cf8e6c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_93d23a623cf8e6c6)]
    fn reference_93d23a623cf8e6c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_93d23a623cf8e6c6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d11f5ae5e8363a8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D11F5AE5E8363A8D,
        GROUP_NAME,
        "count_rust_pipenv_s_shell_d11f5ae5e8363a8d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d11f5ae5e8363a8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d11f5ae5e8363a8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d11f5ae5e8363a8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d11f5ae5e8363a8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d11f5ae5e8363a8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d11f5ae5e8363a8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d11f5ae5e8363a8d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d11f5ae5e8363a8d)]
    #[bench::space_run(args = (8usize), setup = setup_native_d11f5ae5e8363a8d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d11f5ae5e8363a8d)]
    #[bench::alternating(args = (10usize), setup = setup_native_d11f5ae5e8363a8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d11f5ae5e8363a8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d11f5ae5e8363a8d)]
    fn native_d11f5ae5e8363a8d(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d11f5ae5e8363a8d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d11f5ae5e8363a8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D11F5AE5E8363A8D,
        GROUP_NAME,
        "count_rust_pipenv_s_shell_d11f5ae5e8363a8d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d11f5ae5e8363a8d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d11f5ae5e8363a8d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d11f5ae5e8363a8d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d11f5ae5e8363a8d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d11f5ae5e8363a8d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d11f5ae5e8363a8d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d11f5ae5e8363a8d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d11f5ae5e8363a8d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d11f5ae5e8363a8d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d11f5ae5e8363a8d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d11f5ae5e8363a8d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d11f5ae5e8363a8d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d11f5ae5e8363a8d)]
    fn reference_d11f5ae5e8363a8d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d11f5ae5e8363a8d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eca7883c73e882f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ECA7883C73E882F2,
        GROUP_NAME,
        "count_rust_binary_files_differ_eca7883c73e882f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eca7883c73e882f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eca7883c73e882f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eca7883c73e882f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eca7883c73e882f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eca7883c73e882f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eca7883c73e882f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eca7883c73e882f2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eca7883c73e882f2)]
    #[bench::space_run(args = (8usize), setup = setup_native_eca7883c73e882f2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eca7883c73e882f2)]
    #[bench::alternating(args = (10usize), setup = setup_native_eca7883c73e882f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eca7883c73e882f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eca7883c73e882f2)]
    fn native_eca7883c73e882f2(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eca7883c73e882f2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eca7883c73e882f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ECA7883C73E882F2,
        GROUP_NAME,
        "count_rust_binary_files_differ_eca7883c73e882f2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eca7883c73e882f2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eca7883c73e882f2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eca7883c73e882f2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eca7883c73e882f2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eca7883c73e882f2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eca7883c73e882f2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eca7883c73e882f2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eca7883c73e882f2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eca7883c73e882f2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eca7883c73e882f2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eca7883c73e882f2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eca7883c73e882f2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eca7883c73e882f2)]
    fn reference_eca7883c73e882f2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eca7883c73e882f2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_05838ecf3634e110(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_05838ECF3634E110,
        GROUP_NAME,
        "count_rust_aws_vault_s_exec_05838ecf3634e110"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_05838ecf3634e110)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_05838ecf3634e110)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_05838ecf3634e110)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_05838ecf3634e110)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_05838ecf3634e110)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_05838ecf3634e110)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_05838ecf3634e110)]
    #[bench::zero_run(args = (7usize), setup = setup_native_05838ecf3634e110)]
    #[bench::space_run(args = (8usize), setup = setup_native_05838ecf3634e110)]
    #[bench::newline_run(args = (9usize), setup = setup_native_05838ecf3634e110)]
    #[bench::alternating(args = (10usize), setup = setup_native_05838ecf3634e110)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_05838ecf3634e110)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_05838ecf3634e110)]
    fn native_05838ecf3634e110(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_05838ecf3634e110"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_05838ecf3634e110(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_05838ECF3634E110,
        GROUP_NAME,
        "count_rust_aws_vault_s_exec_05838ecf3634e110"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_05838ecf3634e110)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_05838ecf3634e110)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_05838ecf3634e110)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_05838ecf3634e110)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_05838ecf3634e110)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_05838ecf3634e110)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_05838ecf3634e110)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_05838ecf3634e110)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_05838ecf3634e110)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_05838ecf3634e110)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_05838ecf3634e110)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_05838ecf3634e110)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_05838ecf3634e110)]
    fn reference_05838ecf3634e110(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_05838ecf3634e110"
        );
        std::hint::black_box(result)
    }
    fn setup_native_44c85c2548e530d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_44C85C2548E530D9,
        GROUP_NAME,
        "count_rust_sw_d_d_44c85c2548e530d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_44c85c2548e530d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_44c85c2548e530d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_44c85c2548e530d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_44c85c2548e530d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_44c85c2548e530d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_44c85c2548e530d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_44c85c2548e530d9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_44c85c2548e530d9)]
    #[bench::space_run(args = (8usize), setup = setup_native_44c85c2548e530d9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_44c85c2548e530d9)]
    #[bench::alternating(args = (10usize), setup = setup_native_44c85c2548e530d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_44c85c2548e530d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_44c85c2548e530d9)]
    fn native_44c85c2548e530d9(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_44c85c2548e530d9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_44c85c2548e530d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_44C85C2548E530D9,
        GROUP_NAME,
        "count_rust_sw_d_d_44c85c2548e530d9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_44c85c2548e530d9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_44c85c2548e530d9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_44c85c2548e530d9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_44c85c2548e530d9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_44c85c2548e530d9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_44c85c2548e530d9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_44c85c2548e530d9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_44c85c2548e530d9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_44c85c2548e530d9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_44c85c2548e530d9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_44c85c2548e530d9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_44c85c2548e530d9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_44c85c2548e530d9)]
    fn reference_44c85c2548e530d9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_44c85c2548e530d9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9a904a3348ed5ac0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9A904A3348ED5AC0,
        GROUP_NAME,
        "count_rust_pyemscripten_d_d_wasm32_9a904a3348ed5ac0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9a904a3348ed5ac0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9a904a3348ed5ac0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9a904a3348ed5ac0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9a904a3348ed5ac0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9a904a3348ed5ac0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9a904a3348ed5ac0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9a904a3348ed5ac0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9a904a3348ed5ac0)]
    #[bench::space_run(args = (8usize), setup = setup_native_9a904a3348ed5ac0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9a904a3348ed5ac0)]
    #[bench::alternating(args = (10usize), setup = setup_native_9a904a3348ed5ac0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9a904a3348ed5ac0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9a904a3348ed5ac0)]
    fn native_9a904a3348ed5ac0(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9a904a3348ed5ac0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9a904a3348ed5ac0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9A904A3348ED5AC0,
        GROUP_NAME,
        "count_rust_pyemscripten_d_d_wasm32_9a904a3348ed5ac0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9a904a3348ed5ac0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9a904a3348ed5ac0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9a904a3348ed5ac0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9a904a3348ed5ac0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9a904a3348ed5ac0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9a904a3348ed5ac0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9a904a3348ed5ac0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9a904a3348ed5ac0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9a904a3348ed5ac0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9a904a3348ed5ac0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9a904a3348ed5ac0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9a904a3348ed5ac0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9a904a3348ed5ac0)]
    fn reference_9a904a3348ed5ac0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9a904a3348ed5ac0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f69041e74d7b01ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F69041E74D7B01AD,
        GROUP_NAME,
        "count_rust_error_e_d_f69041e74d7b01ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f69041e74d7b01ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f69041e74d7b01ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f69041e74d7b01ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f69041e74d7b01ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f69041e74d7b01ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f69041e74d7b01ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f69041e74d7b01ad)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f69041e74d7b01ad)]
    #[bench::space_run(args = (8usize), setup = setup_native_f69041e74d7b01ad)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f69041e74d7b01ad)]
    #[bench::alternating(args = (10usize), setup = setup_native_f69041e74d7b01ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f69041e74d7b01ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f69041e74d7b01ad)]
    fn native_f69041e74d7b01ad(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f69041e74d7b01ad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f69041e74d7b01ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F69041E74D7B01AD,
        GROUP_NAME,
        "count_rust_error_e_d_f69041e74d7b01ad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f69041e74d7b01ad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f69041e74d7b01ad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f69041e74d7b01ad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f69041e74d7b01ad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f69041e74d7b01ad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f69041e74d7b01ad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f69041e74d7b01ad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f69041e74d7b01ad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f69041e74d7b01ad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f69041e74d7b01ad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f69041e74d7b01ad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f69041e74d7b01ad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f69041e74d7b01ad)]
    fn reference_f69041e74d7b01ad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f69041e74d7b01ad"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6b36317b505a5845(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6B36317B505A5845,
        GROUP_NAME,
        "count_rust_d_rows_6b36317b505a5845"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6b36317b505a5845)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6b36317b505a5845)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6b36317b505a5845)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6b36317b505a5845)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6b36317b505a5845)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6b36317b505a5845)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6b36317b505a5845)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6b36317b505a5845)]
    #[bench::space_run(args = (8usize), setup = setup_native_6b36317b505a5845)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6b36317b505a5845)]
    #[bench::alternating(args = (10usize), setup = setup_native_6b36317b505a5845)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6b36317b505a5845)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6b36317b505a5845)]
    fn native_6b36317b505a5845(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6b36317b505a5845"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6b36317b505a5845(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6B36317B505A5845,
        GROUP_NAME,
        "count_rust_d_rows_6b36317b505a5845"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6b36317b505a5845)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6b36317b505a5845)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6b36317b505a5845)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6b36317b505a5845)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6b36317b505a5845)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6b36317b505a5845)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6b36317b505a5845)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6b36317b505a5845)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6b36317b505a5845)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6b36317b505a5845)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6b36317b505a5845)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6b36317b505a5845)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6b36317b505a5845)]
    fn reference_6b36317b505a5845(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6b36317b505a5845"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e04fb8cdd1c9eca9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E04FB8CDD1C9ECA9,
        GROUP_NAME,
        "count_rust_s_exit_code_s_e04fb8cdd1c9eca9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e04fb8cdd1c9eca9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e04fb8cdd1c9eca9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e04fb8cdd1c9eca9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e04fb8cdd1c9eca9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e04fb8cdd1c9eca9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e04fb8cdd1c9eca9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e04fb8cdd1c9eca9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e04fb8cdd1c9eca9)]
    #[bench::space_run(args = (8usize), setup = setup_native_e04fb8cdd1c9eca9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e04fb8cdd1c9eca9)]
    #[bench::alternating(args = (10usize), setup = setup_native_e04fb8cdd1c9eca9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e04fb8cdd1c9eca9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e04fb8cdd1c9eca9)]
    fn native_e04fb8cdd1c9eca9(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e04fb8cdd1c9eca9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e04fb8cdd1c9eca9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E04FB8CDD1C9ECA9,
        GROUP_NAME,
        "count_rust_s_exit_code_s_e04fb8cdd1c9eca9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e04fb8cdd1c9eca9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e04fb8cdd1c9eca9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e04fb8cdd1c9eca9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e04fb8cdd1c9eca9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e04fb8cdd1c9eca9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e04fb8cdd1c9eca9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e04fb8cdd1c9eca9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e04fb8cdd1c9eca9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e04fb8cdd1c9eca9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e04fb8cdd1c9eca9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e04fb8cdd1c9eca9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e04fb8cdd1c9eca9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e04fb8cdd1c9eca9)]
    fn reference_e04fb8cdd1c9eca9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e04fb8cdd1c9eca9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_034bd73a670572f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_034BD73A670572F7,
        GROUP_NAME,
        "count_rust_s_a_za_z0_034bd73a670572f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_034bd73a670572f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_034bd73a670572f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_034bd73a670572f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_034bd73a670572f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_034bd73a670572f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_034bd73a670572f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_034bd73a670572f7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_034bd73a670572f7)]
    #[bench::space_run(args = (8usize), setup = setup_native_034bd73a670572f7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_034bd73a670572f7)]
    #[bench::alternating(args = (10usize), setup = setup_native_034bd73a670572f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_034bd73a670572f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_034bd73a670572f7)]
    fn native_034bd73a670572f7(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_034bd73a670572f7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_034bd73a670572f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_034BD73A670572F7,
        GROUP_NAME,
        "count_rust_s_a_za_z0_034bd73a670572f7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_034bd73a670572f7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_034bd73a670572f7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_034bd73a670572f7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_034bd73a670572f7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_034bd73a670572f7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_034bd73a670572f7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_034bd73a670572f7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_034bd73a670572f7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_034bd73a670572f7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_034bd73a670572f7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_034bd73a670572f7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_034bd73a670572f7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_034bd73a670572f7)]
    fn reference_034bd73a670572f7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_034bd73a670572f7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_02caf117d8bec1ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_02CAF117D8BEC1EC,
        GROUP_NAME,
        "count_rust_pattern_02caf117d8bec1ec"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_02caf117d8bec1ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_02caf117d8bec1ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_02caf117d8bec1ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_02caf117d8bec1ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_02caf117d8bec1ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_02caf117d8bec1ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_02caf117d8bec1ec)]
    #[bench::zero_run(args = (7usize), setup = setup_native_02caf117d8bec1ec)]
    #[bench::space_run(args = (8usize), setup = setup_native_02caf117d8bec1ec)]
    #[bench::newline_run(args = (9usize), setup = setup_native_02caf117d8bec1ec)]
    #[bench::alternating(args = (10usize), setup = setup_native_02caf117d8bec1ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_02caf117d8bec1ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_02caf117d8bec1ec)]
    fn native_02caf117d8bec1ec(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_02caf117d8bec1ec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_02caf117d8bec1ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_02CAF117D8BEC1EC,
        GROUP_NAME,
        "count_rust_pattern_02caf117d8bec1ec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_02caf117d8bec1ec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_02caf117d8bec1ec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_02caf117d8bec1ec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_02caf117d8bec1ec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_02caf117d8bec1ec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_02caf117d8bec1ec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_02caf117d8bec1ec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_02caf117d8bec1ec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_02caf117d8bec1ec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_02caf117d8bec1ec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_02caf117d8bec1ec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_02caf117d8bec1ec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_02caf117d8bec1ec)]
    fn reference_02caf117d8bec1ec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_02caf117d8bec1ec"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5a504679da610825(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_5A504679DA610825, GROUP_NAME, "count_rust_s_5a504679da610825")]
    #[bench::empty(args = (0usize), setup = setup_native_5a504679da610825)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5a504679da610825)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5a504679da610825)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5a504679da610825)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5a504679da610825)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5a504679da610825)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5a504679da610825)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5a504679da610825)]
    #[bench::space_run(args = (8usize), setup = setup_native_5a504679da610825)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5a504679da610825)]
    #[bench::alternating(args = (10usize), setup = setup_native_5a504679da610825)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5a504679da610825)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5a504679da610825)]
    fn native_5a504679da610825(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5a504679da610825"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5a504679da610825(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5A504679DA610825,
        GROUP_NAME,
        "count_rust_s_5a504679da610825"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5a504679da610825)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5a504679da610825)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5a504679da610825)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5a504679da610825)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5a504679da610825)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5a504679da610825)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5a504679da610825)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5a504679da610825)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5a504679da610825)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5a504679da610825)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5a504679da610825)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5a504679da610825)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5a504679da610825)]
    fn reference_5a504679da610825(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5a504679da610825"
        );
        std::hint::black_box(result)
    }
    fn setup_native_690b9bb1ea4b9305(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_690B9BB1EA4B9305,
        GROUP_NAME,
        "count_rust_android_690b9bb1ea4b9305"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_690b9bb1ea4b9305)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_690b9bb1ea4b9305)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_690b9bb1ea4b9305)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_690b9bb1ea4b9305)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_690b9bb1ea4b9305)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_690b9bb1ea4b9305)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_690b9bb1ea4b9305)]
    #[bench::zero_run(args = (7usize), setup = setup_native_690b9bb1ea4b9305)]
    #[bench::space_run(args = (8usize), setup = setup_native_690b9bb1ea4b9305)]
    #[bench::newline_run(args = (9usize), setup = setup_native_690b9bb1ea4b9305)]
    #[bench::alternating(args = (10usize), setup = setup_native_690b9bb1ea4b9305)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_690b9bb1ea4b9305)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_690b9bb1ea4b9305)]
    fn native_690b9bb1ea4b9305(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_690b9bb1ea4b9305"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_690b9bb1ea4b9305(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_690B9BB1EA4B9305,
        GROUP_NAME,
        "count_rust_android_690b9bb1ea4b9305"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_690b9bb1ea4b9305)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_690b9bb1ea4b9305)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_690b9bb1ea4b9305)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_690b9bb1ea4b9305)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_690b9bb1ea4b9305)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_690b9bb1ea4b9305)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_690b9bb1ea4b9305)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_690b9bb1ea4b9305)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_690b9bb1ea4b9305)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_690b9bb1ea4b9305)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_690b9bb1ea4b9305)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_690b9bb1ea4b9305)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_690b9bb1ea4b9305)]
    fn reference_690b9bb1ea4b9305(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_690b9bb1ea4b9305"
        );
        std::hint::black_box(result)
    }
    fn setup_native_76d6bd60a007f533(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_76D6BD60A007F533,
        GROUP_NAME,
        "count_rust_traceback_76d6bd60a007f533"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_76d6bd60a007f533)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_76d6bd60a007f533)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_76d6bd60a007f533)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_76d6bd60a007f533)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_76d6bd60a007f533)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_76d6bd60a007f533)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_76d6bd60a007f533)]
    #[bench::zero_run(args = (7usize), setup = setup_native_76d6bd60a007f533)]
    #[bench::space_run(args = (8usize), setup = setup_native_76d6bd60a007f533)]
    #[bench::newline_run(args = (9usize), setup = setup_native_76d6bd60a007f533)]
    #[bench::alternating(args = (10usize), setup = setup_native_76d6bd60a007f533)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_76d6bd60a007f533)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_76d6bd60a007f533)]
    fn native_76d6bd60a007f533(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_76d6bd60a007f533"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_76d6bd60a007f533(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_76D6BD60A007F533,
        GROUP_NAME,
        "count_rust_traceback_76d6bd60a007f533"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_76d6bd60a007f533)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_76d6bd60a007f533)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_76d6bd60a007f533)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_76d6bd60a007f533)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_76d6bd60a007f533)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_76d6bd60a007f533)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_76d6bd60a007f533)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_76d6bd60a007f533)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_76d6bd60a007f533)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_76d6bd60a007f533)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_76d6bd60a007f533)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_76d6bd60a007f533)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_76d6bd60a007f533)]
    fn reference_76d6bd60a007f533(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_76d6bd60a007f533"
        );
        std::hint::black_box(result)
    }
    fn setup_native_76a7c2aebc8c60f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_76A7C2AEBC8C60F4, GROUP_NAME, "count_rust_n_76a7c2aebc8c60f4")]
    #[bench::empty(args = (0usize), setup = setup_native_76a7c2aebc8c60f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_76a7c2aebc8c60f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_76a7c2aebc8c60f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_76a7c2aebc8c60f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_76a7c2aebc8c60f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_76a7c2aebc8c60f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_76a7c2aebc8c60f4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_76a7c2aebc8c60f4)]
    #[bench::space_run(args = (8usize), setup = setup_native_76a7c2aebc8c60f4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_76a7c2aebc8c60f4)]
    #[bench::alternating(args = (10usize), setup = setup_native_76a7c2aebc8c60f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_76a7c2aebc8c60f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_76a7c2aebc8c60f4)]
    fn native_76a7c2aebc8c60f4(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_76a7c2aebc8c60f4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_76a7c2aebc8c60f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_76A7C2AEBC8C60F4,
        GROUP_NAME,
        "count_rust_n_76a7c2aebc8c60f4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_76a7c2aebc8c60f4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_76a7c2aebc8c60f4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_76a7c2aebc8c60f4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_76a7c2aebc8c60f4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_76a7c2aebc8c60f4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_76a7c2aebc8c60f4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_76a7c2aebc8c60f4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_76a7c2aebc8c60f4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_76a7c2aebc8c60f4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_76a7c2aebc8c60f4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_76a7c2aebc8c60f4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_76a7c2aebc8c60f4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_76a7c2aebc8c60f4)]
    fn reference_76a7c2aebc8c60f4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_76a7c2aebc8c60f4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9c91eb860758d662(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9C91EB860758D662,
        GROUP_NAME,
        "count_rust_i_s_reference_s_9c91eb860758d662"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9c91eb860758d662)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9c91eb860758d662)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9c91eb860758d662)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9c91eb860758d662)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9c91eb860758d662)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9c91eb860758d662)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9c91eb860758d662)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9c91eb860758d662)]
    #[bench::space_run(args = (8usize), setup = setup_native_9c91eb860758d662)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9c91eb860758d662)]
    #[bench::alternating(args = (10usize), setup = setup_native_9c91eb860758d662)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9c91eb860758d662)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9c91eb860758d662)]
    fn native_9c91eb860758d662(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9c91eb860758d662"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9c91eb860758d662(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9C91EB860758D662,
        GROUP_NAME,
        "count_rust_i_s_reference_s_9c91eb860758d662"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9c91eb860758d662)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9c91eb860758d662)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9c91eb860758d662)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9c91eb860758d662)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9c91eb860758d662)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9c91eb860758d662)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9c91eb860758d662)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9c91eb860758d662)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9c91eb860758d662)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9c91eb860758d662)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9c91eb860758d662)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9c91eb860758d662)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9c91eb860758d662)]
    fn reference_9c91eb860758d662(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9c91eb860758d662"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f549219d9afec486(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F549219D9AFEC486,
        GROUP_NAME,
        "count_rust_s_s_n_n_f549219d9afec486"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f549219d9afec486)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f549219d9afec486)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f549219d9afec486)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f549219d9afec486)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f549219d9afec486)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f549219d9afec486)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f549219d9afec486)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f549219d9afec486)]
    #[bench::space_run(args = (8usize), setup = setup_native_f549219d9afec486)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f549219d9afec486)]
    #[bench::alternating(args = (10usize), setup = setup_native_f549219d9afec486)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f549219d9afec486)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f549219d9afec486)]
    fn native_f549219d9afec486(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f549219d9afec486"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f549219d9afec486(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F549219D9AFEC486,
        GROUP_NAME,
        "count_rust_s_s_n_n_f549219d9afec486"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f549219d9afec486)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f549219d9afec486)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f549219d9afec486)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f549219d9afec486)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f549219d9afec486)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f549219d9afec486)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f549219d9afec486)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f549219d9afec486)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f549219d9afec486)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f549219d9afec486)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f549219d9afec486)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f549219d9afec486)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f549219d9afec486)]
    fn reference_f549219d9afec486(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f549219d9afec486"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9397b6443c4c04a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_9397B6443C4C04A5, GROUP_NAME, "count_rust_a_s_9397b6443c4c04a5")]
    #[bench::empty(args = (0usize), setup = setup_native_9397b6443c4c04a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9397b6443c4c04a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9397b6443c4c04a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9397b6443c4c04a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9397b6443c4c04a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9397b6443c4c04a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9397b6443c4c04a5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9397b6443c4c04a5)]
    #[bench::space_run(args = (8usize), setup = setup_native_9397b6443c4c04a5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9397b6443c4c04a5)]
    #[bench::alternating(args = (10usize), setup = setup_native_9397b6443c4c04a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9397b6443c4c04a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9397b6443c4c04a5)]
    fn native_9397b6443c4c04a5(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9397b6443c4c04a5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9397b6443c4c04a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9397B6443C4C04A5,
        GROUP_NAME,
        "count_rust_a_s_9397b6443c4c04a5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9397b6443c4c04a5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9397b6443c4c04a5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9397b6443c4c04a5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9397b6443c4c04a5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9397b6443c4c04a5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9397b6443c4c04a5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9397b6443c4c04a5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9397b6443c4c04a5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9397b6443c4c04a5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9397b6443c4c04a5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9397b6443c4c04a5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9397b6443c4c04a5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9397b6443c4c04a5)]
    fn reference_9397b6443c4c04a5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9397b6443c4c04a5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_26e0cd1081e1c07b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_26E0CD1081E1C07B, GROUP_NAME, "count_rust_a_s_26e0cd1081e1c07b")]
    #[bench::empty(args = (0usize), setup = setup_native_26e0cd1081e1c07b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_26e0cd1081e1c07b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_26e0cd1081e1c07b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_26e0cd1081e1c07b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_26e0cd1081e1c07b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_26e0cd1081e1c07b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_26e0cd1081e1c07b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_26e0cd1081e1c07b)]
    #[bench::space_run(args = (8usize), setup = setup_native_26e0cd1081e1c07b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_26e0cd1081e1c07b)]
    #[bench::alternating(args = (10usize), setup = setup_native_26e0cd1081e1c07b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_26e0cd1081e1c07b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_26e0cd1081e1c07b)]
    fn native_26e0cd1081e1c07b(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_26e0cd1081e1c07b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_26e0cd1081e1c07b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_26E0CD1081E1C07B,
        GROUP_NAME,
        "count_rust_a_s_26e0cd1081e1c07b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_26e0cd1081e1c07b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_26e0cd1081e1c07b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_26e0cd1081e1c07b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_26e0cd1081e1c07b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_26e0cd1081e1c07b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_26e0cd1081e1c07b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_26e0cd1081e1c07b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_26e0cd1081e1c07b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_26e0cd1081e1c07b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_26e0cd1081e1c07b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_26e0cd1081e1c07b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_26e0cd1081e1c07b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_26e0cd1081e1c07b)]
    fn reference_26e0cd1081e1c07b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_26e0cd1081e1c07b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_755753beda568de2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_755753BEDA568DE2, GROUP_NAME, "count_rust_a_s_755753beda568de2")]
    #[bench::empty(args = (0usize), setup = setup_native_755753beda568de2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_755753beda568de2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_755753beda568de2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_755753beda568de2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_755753beda568de2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_755753beda568de2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_755753beda568de2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_755753beda568de2)]
    #[bench::space_run(args = (8usize), setup = setup_native_755753beda568de2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_755753beda568de2)]
    #[bench::alternating(args = (10usize), setup = setup_native_755753beda568de2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_755753beda568de2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_755753beda568de2)]
    fn native_755753beda568de2(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_755753beda568de2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_755753beda568de2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_755753BEDA568DE2,
        GROUP_NAME,
        "count_rust_a_s_755753beda568de2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_755753beda568de2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_755753beda568de2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_755753beda568de2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_755753beda568de2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_755753beda568de2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_755753beda568de2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_755753beda568de2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_755753beda568de2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_755753beda568de2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_755753beda568de2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_755753beda568de2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_755753beda568de2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_755753beda568de2)]
    fn reference_755753beda568de2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_755753beda568de2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9ad51c59739a495d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9AD51C59739A495D,
        GROUP_NAME,
        "count_rust_u_p_w_s_9ad51c59739a495d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9ad51c59739a495d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9ad51c59739a495d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9ad51c59739a495d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9ad51c59739a495d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9ad51c59739a495d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9ad51c59739a495d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9ad51c59739a495d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9ad51c59739a495d)]
    #[bench::space_run(args = (8usize), setup = setup_native_9ad51c59739a495d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9ad51c59739a495d)]
    #[bench::alternating(args = (10usize), setup = setup_native_9ad51c59739a495d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9ad51c59739a495d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9ad51c59739a495d)]
    fn native_9ad51c59739a495d(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9ad51c59739a495d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9ad51c59739a495d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9AD51C59739A495D,
        GROUP_NAME,
        "count_rust_u_p_w_s_9ad51c59739a495d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9ad51c59739a495d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9ad51c59739a495d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9ad51c59739a495d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9ad51c59739a495d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9ad51c59739a495d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9ad51c59739a495d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9ad51c59739a495d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9ad51c59739a495d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9ad51c59739a495d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9ad51c59739a495d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9ad51c59739a495d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9ad51c59739a495d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9ad51c59739a495d)]
    fn reference_9ad51c59739a495d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9ad51c59739a495d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9e07f91423fe7dc6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9E07F91423FE7DC6,
        GROUP_NAME,
        "count_rust_https_s_s_9e07f91423fe7dc6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9e07f91423fe7dc6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9e07f91423fe7dc6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9e07f91423fe7dc6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9e07f91423fe7dc6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9e07f91423fe7dc6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9e07f91423fe7dc6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9e07f91423fe7dc6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9e07f91423fe7dc6)]
    #[bench::space_run(args = (8usize), setup = setup_native_9e07f91423fe7dc6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9e07f91423fe7dc6)]
    #[bench::alternating(args = (10usize), setup = setup_native_9e07f91423fe7dc6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9e07f91423fe7dc6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9e07f91423fe7dc6)]
    fn native_9e07f91423fe7dc6(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9e07f91423fe7dc6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9e07f91423fe7dc6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9E07F91423FE7DC6,
        GROUP_NAME,
        "count_rust_https_s_s_9e07f91423fe7dc6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9e07f91423fe7dc6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9e07f91423fe7dc6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9e07f91423fe7dc6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9e07f91423fe7dc6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9e07f91423fe7dc6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9e07f91423fe7dc6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9e07f91423fe7dc6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9e07f91423fe7dc6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9e07f91423fe7dc6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9e07f91423fe7dc6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9e07f91423fe7dc6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9e07f91423fe7dc6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9e07f91423fe7dc6)]
    fn reference_9e07f91423fe7dc6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9e07f91423fe7dc6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1052e71d4feeef34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1052E71D4FEEEF34,
        GROUP_NAME,
        "count_rust_help_sdocs_s_w_1052e71d4feeef34"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1052e71d4feeef34)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1052e71d4feeef34)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1052e71d4feeef34)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1052e71d4feeef34)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1052e71d4feeef34)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1052e71d4feeef34)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1052e71d4feeef34)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1052e71d4feeef34)]
    #[bench::space_run(args = (8usize), setup = setup_native_1052e71d4feeef34)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1052e71d4feeef34)]
    #[bench::alternating(args = (10usize), setup = setup_native_1052e71d4feeef34)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1052e71d4feeef34)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1052e71d4feeef34)]
    fn native_1052e71d4feeef34(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1052e71d4feeef34"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1052e71d4feeef34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1052E71D4FEEEF34,
        GROUP_NAME,
        "count_rust_help_sdocs_s_w_1052e71d4feeef34"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1052e71d4feeef34)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1052e71d4feeef34)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1052e71d4feeef34)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1052e71d4feeef34)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1052e71d4feeef34)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1052e71d4feeef34)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1052e71d4feeef34)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1052e71d4feeef34)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1052e71d4feeef34)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1052e71d4feeef34)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1052e71d4feeef34)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1052e71d4feeef34)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1052e71d4feeef34)]
    fn reference_1052e71d4feeef34(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1052e71d4feeef34"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b5fa78e3d76f75f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B5FA78E3D76F75F9,
        GROUP_NAME,
        "count_rust_help_serror_s_w_b5fa78e3d76f75f9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b5fa78e3d76f75f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b5fa78e3d76f75f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b5fa78e3d76f75f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b5fa78e3d76f75f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b5fa78e3d76f75f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b5fa78e3d76f75f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b5fa78e3d76f75f9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b5fa78e3d76f75f9)]
    #[bench::space_run(args = (8usize), setup = setup_native_b5fa78e3d76f75f9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b5fa78e3d76f75f9)]
    #[bench::alternating(args = (10usize), setup = setup_native_b5fa78e3d76f75f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b5fa78e3d76f75f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b5fa78e3d76f75f9)]
    fn native_b5fa78e3d76f75f9(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b5fa78e3d76f75f9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b5fa78e3d76f75f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B5FA78E3D76F75F9,
        GROUP_NAME,
        "count_rust_help_serror_s_w_b5fa78e3d76f75f9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b5fa78e3d76f75f9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b5fa78e3d76f75f9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b5fa78e3d76f75f9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b5fa78e3d76f75f9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b5fa78e3d76f75f9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b5fa78e3d76f75f9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b5fa78e3d76f75f9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b5fa78e3d76f75f9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b5fa78e3d76f75f9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b5fa78e3d76f75f9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b5fa78e3d76f75f9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b5fa78e3d76f75f9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b5fa78e3d76f75f9)]
    fn reference_b5fa78e3d76f75f9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b5fa78e3d76f75f9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a02c2ec0b13e6930(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A02C2EC0B13E6930,
        GROUP_NAME,
        "count_rust_m_s_n_s_a02c2ec0b13e6930"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a02c2ec0b13e6930)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a02c2ec0b13e6930)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a02c2ec0b13e6930)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a02c2ec0b13e6930)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a02c2ec0b13e6930)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a02c2ec0b13e6930)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a02c2ec0b13e6930)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a02c2ec0b13e6930)]
    #[bench::space_run(args = (8usize), setup = setup_native_a02c2ec0b13e6930)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a02c2ec0b13e6930)]
    #[bench::alternating(args = (10usize), setup = setup_native_a02c2ec0b13e6930)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a02c2ec0b13e6930)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a02c2ec0b13e6930)]
    fn native_a02c2ec0b13e6930(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a02c2ec0b13e6930"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a02c2ec0b13e6930(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A02C2EC0B13E6930,
        GROUP_NAME,
        "count_rust_m_s_n_s_a02c2ec0b13e6930"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a02c2ec0b13e6930)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a02c2ec0b13e6930)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a02c2ec0b13e6930)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a02c2ec0b13e6930)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a02c2ec0b13e6930)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a02c2ec0b13e6930)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a02c2ec0b13e6930)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a02c2ec0b13e6930)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a02c2ec0b13e6930)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a02c2ec0b13e6930)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a02c2ec0b13e6930)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a02c2ec0b13e6930)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a02c2ec0b13e6930)]
    fn reference_a02c2ec0b13e6930(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a02c2ec0b13e6930"
        );
        std::hint::black_box(result)
    }
    fn setup_native_033e5ecabe6fda5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_033E5ECABE6FDA5A,
        GROUP_NAME,
        "count_rust_m_s_w_span_033e5ecabe6fda5a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_033e5ecabe6fda5a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_033e5ecabe6fda5a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_033e5ecabe6fda5a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_033e5ecabe6fda5a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_033e5ecabe6fda5a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_033e5ecabe6fda5a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_033e5ecabe6fda5a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_033e5ecabe6fda5a)]
    #[bench::space_run(args = (8usize), setup = setup_native_033e5ecabe6fda5a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_033e5ecabe6fda5a)]
    #[bench::alternating(args = (10usize), setup = setup_native_033e5ecabe6fda5a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_033e5ecabe6fda5a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_033e5ecabe6fda5a)]
    fn native_033e5ecabe6fda5a(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_033e5ecabe6fda5a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_033e5ecabe6fda5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_033E5ECABE6FDA5A,
        GROUP_NAME,
        "count_rust_m_s_w_span_033e5ecabe6fda5a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_033e5ecabe6fda5a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_033e5ecabe6fda5a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_033e5ecabe6fda5a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_033e5ecabe6fda5a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_033e5ecabe6fda5a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_033e5ecabe6fda5a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_033e5ecabe6fda5a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_033e5ecabe6fda5a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_033e5ecabe6fda5a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_033e5ecabe6fda5a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_033e5ecabe6fda5a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_033e5ecabe6fda5a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_033e5ecabe6fda5a)]
    fn reference_033e5ecabe6fda5a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_033e5ecabe6fda5a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c6a6a6f8920af601(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C6A6A6F8920AF601,
        GROUP_NAME,
        "count_rust_m_s_w_span_c6a6a6f8920af601"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c6a6a6f8920af601)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c6a6a6f8920af601)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c6a6a6f8920af601)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c6a6a6f8920af601)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c6a6a6f8920af601)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c6a6a6f8920af601)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c6a6a6f8920af601)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c6a6a6f8920af601)]
    #[bench::space_run(args = (8usize), setup = setup_native_c6a6a6f8920af601)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c6a6a6f8920af601)]
    #[bench::alternating(args = (10usize), setup = setup_native_c6a6a6f8920af601)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c6a6a6f8920af601)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c6a6a6f8920af601)]
    fn native_c6a6a6f8920af601(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c6a6a6f8920af601"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c6a6a6f8920af601(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C6A6A6F8920AF601,
        GROUP_NAME,
        "count_rust_m_s_w_span_c6a6a6f8920af601"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c6a6a6f8920af601)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c6a6a6f8920af601)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c6a6a6f8920af601)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c6a6a6f8920af601)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c6a6a6f8920af601)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c6a6a6f8920af601)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c6a6a6f8920af601)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c6a6a6f8920af601)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c6a6a6f8920af601)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c6a6a6f8920af601)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c6a6a6f8920af601)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c6a6a6f8920af601)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c6a6a6f8920af601)]
    fn reference_c6a6a6f8920af601(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c6a6a6f8920af601"
        );
        std::hint::black_box(result)
    }
    fn setup_native_33eec89f80a8811c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_33EEC89F80A8811C, GROUP_NAME, "count_rust_m_33eec89f80a8811c")]
    #[bench::empty(args = (0usize), setup = setup_native_33eec89f80a8811c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_33eec89f80a8811c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_33eec89f80a8811c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_33eec89f80a8811c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_33eec89f80a8811c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_33eec89f80a8811c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_33eec89f80a8811c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_33eec89f80a8811c)]
    #[bench::space_run(args = (8usize), setup = setup_native_33eec89f80a8811c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_33eec89f80a8811c)]
    #[bench::alternating(args = (10usize), setup = setup_native_33eec89f80a8811c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_33eec89f80a8811c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_33eec89f80a8811c)]
    fn native_33eec89f80a8811c(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_33eec89f80a8811c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_33eec89f80a8811c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_33EEC89F80A8811C,
        GROUP_NAME,
        "count_rust_m_33eec89f80a8811c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_33eec89f80a8811c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_33eec89f80a8811c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_33eec89f80a8811c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_33eec89f80a8811c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_33eec89f80a8811c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_33eec89f80a8811c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_33eec89f80a8811c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_33eec89f80a8811c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_33eec89f80a8811c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_33eec89f80a8811c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_33eec89f80a8811c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_33eec89f80a8811c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_33eec89f80a8811c)]
    fn reference_33eec89f80a8811c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_33eec89f80a8811c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a1408d2d255adbc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_A1408D2D255ADBC5, GROUP_NAME, "count_rust_m_a1408d2d255adbc5")]
    #[bench::empty(args = (0usize), setup = setup_native_a1408d2d255adbc5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a1408d2d255adbc5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a1408d2d255adbc5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a1408d2d255adbc5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a1408d2d255adbc5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a1408d2d255adbc5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a1408d2d255adbc5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a1408d2d255adbc5)]
    #[bench::space_run(args = (8usize), setup = setup_native_a1408d2d255adbc5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a1408d2d255adbc5)]
    #[bench::alternating(args = (10usize), setup = setup_native_a1408d2d255adbc5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a1408d2d255adbc5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a1408d2d255adbc5)]
    fn native_a1408d2d255adbc5(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a1408d2d255adbc5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a1408d2d255adbc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A1408D2D255ADBC5,
        GROUP_NAME,
        "count_rust_m_a1408d2d255adbc5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a1408d2d255adbc5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a1408d2d255adbc5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a1408d2d255adbc5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a1408d2d255adbc5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a1408d2d255adbc5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a1408d2d255adbc5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a1408d2d255adbc5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a1408d2d255adbc5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a1408d2d255adbc5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a1408d2d255adbc5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a1408d2d255adbc5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a1408d2d255adbc5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a1408d2d255adbc5)]
    fn reference_a1408d2d255adbc5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a1408d2d255adbc5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d50aff5a811e7b0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D50AFF5A811E7B0C,
        GROUP_NAME,
        "count_rust_m_s_4_w_d50aff5a811e7b0c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d50aff5a811e7b0c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d50aff5a811e7b0c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d50aff5a811e7b0c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d50aff5a811e7b0c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d50aff5a811e7b0c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d50aff5a811e7b0c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d50aff5a811e7b0c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d50aff5a811e7b0c)]
    #[bench::space_run(args = (8usize), setup = setup_native_d50aff5a811e7b0c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d50aff5a811e7b0c)]
    #[bench::alternating(args = (10usize), setup = setup_native_d50aff5a811e7b0c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d50aff5a811e7b0c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d50aff5a811e7b0c)]
    fn native_d50aff5a811e7b0c(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d50aff5a811e7b0c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d50aff5a811e7b0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D50AFF5A811E7B0C,
        GROUP_NAME,
        "count_rust_m_s_4_w_d50aff5a811e7b0c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d50aff5a811e7b0c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d50aff5a811e7b0c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d50aff5a811e7b0c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d50aff5a811e7b0c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d50aff5a811e7b0c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d50aff5a811e7b0c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d50aff5a811e7b0c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d50aff5a811e7b0c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d50aff5a811e7b0c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d50aff5a811e7b0c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d50aff5a811e7b0c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d50aff5a811e7b0c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d50aff5a811e7b0c)]
    fn reference_d50aff5a811e7b0c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d50aff5a811e7b0c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c7eb422da33c9625(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C7EB422DA33C9625,
        GROUP_NAME,
        "count_rust_m_1_6_t_c7eb422da33c9625"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c7eb422da33c9625)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c7eb422da33c9625)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c7eb422da33c9625)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c7eb422da33c9625)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c7eb422da33c9625)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c7eb422da33c9625)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c7eb422da33c9625)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c7eb422da33c9625)]
    #[bench::space_run(args = (8usize), setup = setup_native_c7eb422da33c9625)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c7eb422da33c9625)]
    #[bench::alternating(args = (10usize), setup = setup_native_c7eb422da33c9625)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c7eb422da33c9625)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c7eb422da33c9625)]
    fn native_c7eb422da33c9625(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c7eb422da33c9625"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c7eb422da33c9625(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C7EB422DA33C9625,
        GROUP_NAME,
        "count_rust_m_1_6_t_c7eb422da33c9625"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c7eb422da33c9625)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c7eb422da33c9625)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c7eb422da33c9625)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c7eb422da33c9625)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c7eb422da33c9625)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c7eb422da33c9625)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c7eb422da33c9625)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c7eb422da33c9625)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c7eb422da33c9625)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c7eb422da33c9625)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c7eb422da33c9625)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c7eb422da33c9625)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c7eb422da33c9625)]
    fn reference_c7eb422da33c9625(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c7eb422da33c9625"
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
                criterion::BenchmarkId::new(NATIVE_74FFC141216D04B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_74ffc141216d04b0(regime);
                    bencher.iter(|| native_74ffc141216d04b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_74FFC141216D04B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_74ffc141216d04b0(regime);
                    bencher.iter(|| reference_74ffc141216d04b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_93D23A623CF8E6C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_93d23a623cf8e6c6(regime);
                    bencher.iter(|| native_93d23a623cf8e6c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_93D23A623CF8E6C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_93d23a623cf8e6c6(regime);
                    bencher.iter(|| reference_93d23a623cf8e6c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D11F5AE5E8363A8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d11f5ae5e8363a8d(regime);
                    bencher.iter(|| native_d11f5ae5e8363a8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D11F5AE5E8363A8D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d11f5ae5e8363a8d(regime);
                    bencher.iter(|| reference_d11f5ae5e8363a8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ECA7883C73E882F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eca7883c73e882f2(regime);
                    bencher.iter(|| native_eca7883c73e882f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ECA7883C73E882F2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eca7883c73e882f2(regime);
                    bencher.iter(|| reference_eca7883c73e882f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_05838ECF3634E110.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_05838ecf3634e110(regime);
                    bencher.iter(|| native_05838ecf3634e110(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_05838ECF3634E110.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_05838ecf3634e110(regime);
                    bencher.iter(|| reference_05838ecf3634e110(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_44C85C2548E530D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_44c85c2548e530d9(regime);
                    bencher.iter(|| native_44c85c2548e530d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_44C85C2548E530D9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_44c85c2548e530d9(regime);
                    bencher.iter(|| reference_44c85c2548e530d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9A904A3348ED5AC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9a904a3348ed5ac0(regime);
                    bencher.iter(|| native_9a904a3348ed5ac0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9A904A3348ED5AC0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9a904a3348ed5ac0(regime);
                    bencher.iter(|| reference_9a904a3348ed5ac0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F69041E74D7B01AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f69041e74d7b01ad(regime);
                    bencher.iter(|| native_f69041e74d7b01ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F69041E74D7B01AD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f69041e74d7b01ad(regime);
                    bencher.iter(|| reference_f69041e74d7b01ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6B36317B505A5845.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6b36317b505a5845(regime);
                    bencher.iter(|| native_6b36317b505a5845(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6B36317B505A5845.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6b36317b505a5845(regime);
                    bencher.iter(|| reference_6b36317b505a5845(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E04FB8CDD1C9ECA9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e04fb8cdd1c9eca9(regime);
                    bencher.iter(|| native_e04fb8cdd1c9eca9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E04FB8CDD1C9ECA9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e04fb8cdd1c9eca9(regime);
                    bencher.iter(|| reference_e04fb8cdd1c9eca9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_034BD73A670572F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_034bd73a670572f7(regime);
                    bencher.iter(|| native_034bd73a670572f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_034BD73A670572F7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_034bd73a670572f7(regime);
                    bencher.iter(|| reference_034bd73a670572f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_02CAF117D8BEC1EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_02caf117d8bec1ec(regime);
                    bencher.iter(|| native_02caf117d8bec1ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_02CAF117D8BEC1EC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_02caf117d8bec1ec(regime);
                    bencher.iter(|| reference_02caf117d8bec1ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5A504679DA610825.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5a504679da610825(regime);
                    bencher.iter(|| native_5a504679da610825(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5A504679DA610825.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5a504679da610825(regime);
                    bencher.iter(|| reference_5a504679da610825(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_690B9BB1EA4B9305.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_690b9bb1ea4b9305(regime);
                    bencher.iter(|| native_690b9bb1ea4b9305(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_690B9BB1EA4B9305.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_690b9bb1ea4b9305(regime);
                    bencher.iter(|| reference_690b9bb1ea4b9305(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_76D6BD60A007F533.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_76d6bd60a007f533(regime);
                    bencher.iter(|| native_76d6bd60a007f533(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_76D6BD60A007F533.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_76d6bd60a007f533(regime);
                    bencher.iter(|| reference_76d6bd60a007f533(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_76A7C2AEBC8C60F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_76a7c2aebc8c60f4(regime);
                    bencher.iter(|| native_76a7c2aebc8c60f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_76A7C2AEBC8C60F4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_76a7c2aebc8c60f4(regime);
                    bencher.iter(|| reference_76a7c2aebc8c60f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9C91EB860758D662.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9c91eb860758d662(regime);
                    bencher.iter(|| native_9c91eb860758d662(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9C91EB860758D662.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9c91eb860758d662(regime);
                    bencher.iter(|| reference_9c91eb860758d662(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F549219D9AFEC486.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f549219d9afec486(regime);
                    bencher.iter(|| native_f549219d9afec486(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F549219D9AFEC486.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f549219d9afec486(regime);
                    bencher.iter(|| reference_f549219d9afec486(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9397B6443C4C04A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9397b6443c4c04a5(regime);
                    bencher.iter(|| native_9397b6443c4c04a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9397B6443C4C04A5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9397b6443c4c04a5(regime);
                    bencher.iter(|| reference_9397b6443c4c04a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_26E0CD1081E1C07B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_26e0cd1081e1c07b(regime);
                    bencher.iter(|| native_26e0cd1081e1c07b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_26E0CD1081E1C07B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_26e0cd1081e1c07b(regime);
                    bencher.iter(|| reference_26e0cd1081e1c07b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_755753BEDA568DE2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_755753beda568de2(regime);
                    bencher.iter(|| native_755753beda568de2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_755753BEDA568DE2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_755753beda568de2(regime);
                    bencher.iter(|| reference_755753beda568de2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9AD51C59739A495D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9ad51c59739a495d(regime);
                    bencher.iter(|| native_9ad51c59739a495d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9AD51C59739A495D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9ad51c59739a495d(regime);
                    bencher.iter(|| reference_9ad51c59739a495d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9E07F91423FE7DC6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9e07f91423fe7dc6(regime);
                    bencher.iter(|| native_9e07f91423fe7dc6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9E07F91423FE7DC6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9e07f91423fe7dc6(regime);
                    bencher.iter(|| reference_9e07f91423fe7dc6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1052E71D4FEEEF34.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1052e71d4feeef34(regime);
                    bencher.iter(|| native_1052e71d4feeef34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1052E71D4FEEEF34.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1052e71d4feeef34(regime);
                    bencher.iter(|| reference_1052e71d4feeef34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B5FA78E3D76F75F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b5fa78e3d76f75f9(regime);
                    bencher.iter(|| native_b5fa78e3d76f75f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B5FA78E3D76F75F9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b5fa78e3d76f75f9(regime);
                    bencher.iter(|| reference_b5fa78e3d76f75f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A02C2EC0B13E6930.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a02c2ec0b13e6930(regime);
                    bencher.iter(|| native_a02c2ec0b13e6930(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A02C2EC0B13E6930.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a02c2ec0b13e6930(regime);
                    bencher.iter(|| reference_a02c2ec0b13e6930(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_033E5ECABE6FDA5A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_033e5ecabe6fda5a(regime);
                    bencher.iter(|| native_033e5ecabe6fda5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_033E5ECABE6FDA5A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_033e5ecabe6fda5a(regime);
                    bencher.iter(|| reference_033e5ecabe6fda5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C6A6A6F8920AF601.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c6a6a6f8920af601(regime);
                    bencher.iter(|| native_c6a6a6f8920af601(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C6A6A6F8920AF601.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c6a6a6f8920af601(regime);
                    bencher.iter(|| reference_c6a6a6f8920af601(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_33EEC89F80A8811C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_33eec89f80a8811c(regime);
                    bencher.iter(|| native_33eec89f80a8811c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_33EEC89F80A8811C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_33eec89f80a8811c(regime);
                    bencher.iter(|| reference_33eec89f80a8811c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A1408D2D255ADBC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a1408d2d255adbc5(regime);
                    bencher.iter(|| native_a1408d2d255adbc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A1408D2D255ADBC5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a1408d2d255adbc5(regime);
                    bencher.iter(|| reference_a1408d2d255adbc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D50AFF5A811E7B0C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d50aff5a811e7b0c(regime);
                    bencher.iter(|| native_d50aff5a811e7b0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D50AFF5A811E7B0C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d50aff5a811e7b0c(regime);
                    bencher.iter(|| reference_d50aff5a811e7b0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C7EB422DA33C9625.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c7eb422da33c9625(regime);
                    bencher.iter(|| native_c7eb422da33c9625(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C7EB422DA33C9625.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c7eb422da33c9625(regime);
                    bencher.iter(|| reference_c7eb422da33c9625(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_74FFC141216D04B0 , REFERENCE_74FFC141216D04B0 , NATIVE_93D23A623CF8E6C6 , REFERENCE_93D23A623CF8E6C6 , NATIVE_D11F5AE5E8363A8D , REFERENCE_D11F5AE5E8363A8D , NATIVE_ECA7883C73E882F2 , REFERENCE_ECA7883C73E882F2 , NATIVE_05838ECF3634E110 , REFERENCE_05838ECF3634E110 , NATIVE_44C85C2548E530D9 , REFERENCE_44C85C2548E530D9 , NATIVE_9A904A3348ED5AC0 , REFERENCE_9A904A3348ED5AC0 , NATIVE_F69041E74D7B01AD , REFERENCE_F69041E74D7B01AD , NATIVE_6B36317B505A5845 , REFERENCE_6B36317B505A5845 , NATIVE_E04FB8CDD1C9ECA9 , REFERENCE_E04FB8CDD1C9ECA9 , NATIVE_034BD73A670572F7 , REFERENCE_034BD73A670572F7 , NATIVE_02CAF117D8BEC1EC , REFERENCE_02CAF117D8BEC1EC , NATIVE_5A504679DA610825 , REFERENCE_5A504679DA610825 , NATIVE_690B9BB1EA4B9305 , REFERENCE_690B9BB1EA4B9305 , NATIVE_76D6BD60A007F533 , REFERENCE_76D6BD60A007F533 , NATIVE_76A7C2AEBC8C60F4 , REFERENCE_76A7C2AEBC8C60F4 , NATIVE_9C91EB860758D662 , REFERENCE_9C91EB860758D662 , NATIVE_F549219D9AFEC486 , REFERENCE_F549219D9AFEC486 , NATIVE_9397B6443C4C04A5 , REFERENCE_9397B6443C4C04A5 , NATIVE_26E0CD1081E1C07B , REFERENCE_26E0CD1081E1C07B , NATIVE_755753BEDA568DE2 , REFERENCE_755753BEDA568DE2 , NATIVE_9AD51C59739A495D , REFERENCE_9AD51C59739A495D , NATIVE_9E07F91423FE7DC6 , REFERENCE_9E07F91423FE7DC6 , NATIVE_1052E71D4FEEEF34 , REFERENCE_1052E71D4FEEEF34 , NATIVE_B5FA78E3D76F75F9 , REFERENCE_B5FA78E3D76F75F9 , NATIVE_A02C2EC0B13E6930 , REFERENCE_A02C2EC0B13E6930 , NATIVE_033E5ECABE6FDA5A , REFERENCE_033E5ECABE6FDA5A , NATIVE_C6A6A6F8920AF601 , REFERENCE_C6A6A6F8920AF601 , NATIVE_33EEC89F80A8811C , REFERENCE_33EEC89F80A8811C , NATIVE_A1408D2D255ADBC5 , REFERENCE_A1408D2D255ADBC5 , NATIVE_D50AFF5A811E7B0C , REFERENCE_D50AFF5A811E7B0C , NATIVE_C7EB422DA33C9625 , REFERENCE_C7EB422DA33C9625] , } , } ,);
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
