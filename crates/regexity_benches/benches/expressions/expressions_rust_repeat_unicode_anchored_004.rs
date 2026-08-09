//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_repeat_unicode_anchored_004";
regexity::regex!(Native0, "^(?:\\* )?`(\\w+)`:?\\s*(.*)", dialect = Rust);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native1, "(?i)^Someone's(?-u:\\b)(.*)$", dialect = Rust);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native2, "(?i)^SHOW (.*?);?$", dialect = Rust);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "(?i)^SET TRANSACTION (.*?);?$", dialect = Rust);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "(?i)^sha512sums?\\.txt$", dialect = Rust);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "(?i)^sha256sums?\\.txt$", dialect = Rust);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "(?i)^[a-z0-9][a-z0-9_-]{0,63}$", dialect = Rust);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native7, "(?i)^\\[(p[0-3])\\]\\s*", dialect = Rust);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "^c\\[(?P<Bank>0x[0-9a-fA-F]+)\\]\\[(?P<Inner>[^\\]]+)\\]$",
    dialect = Rust
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "^I([uUsS])(\\d+)", dialect = Rust);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Native10, "^\\$(\\d+)", dialect = Rust);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Native11, "^Nmap scan report for (.+)$", dialect = Rust);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "^diff --combined (.+)$", dialect = Rust);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "^diff --cc (.+)$", dialect = Rust);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Native14, "^# ([\\w -]+)\\s*$", dialect = Rust);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "^temporary file: path \"([^\"]+)\", size (\\d+)",
    dialect = Rust
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, "^diff --git a/(.+) b/(.+)$", dialect = Rust);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Native17,
    "^macosx_(?P<major>\\d+)_(?P<minor>\\d+)_(?P<arch>.+)$",
    dialect = Rust
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Native18, "^\\$\\{(\\d+):(.*?)\\}", dialect = Rust);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Native19, "^@img/sharp-([\\w-]+)/", dialect = Rust);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Native20, "^\\$\\{(\\d+)\\}", dialect = Rust);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Native21, "^-\\[ RECORD (\\d+) \\]-", dialect = Rust);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Native22, "^\"(.+)\"$", dialect = Rust);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "^\\[(?P<CC>[^\\]]+)\\]\\s*(?P<Asm>.+)$",
    dialect = Rust
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Native24, "^Program (.*) invoke.*$", dialect = Rust);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Native25, "^Program (.*) success*$", dialect = Rust);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Native26,
    "^next[/\\\\]dist[/\\\\]compiled[/\\\\].*\\.mjs$",
    dialect = Rust
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Native27,
    "^next[/\\\\]dist[/\\\\]compiled[/\\\\].*\\.c?js$",
    dialect = Rust
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Native28, "^Total output lines: \\d+$", dialect = Rust);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Native29,
    "^libpython3\\.\\d+m?u?t?\\.so\\.\\d+\\.\\d+$",
    dialect = Rust
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Native30, "^android_(?:\\d+)_(?P<arch>.+)$", dialect = Rust);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Native31, "^sw\\d+-(\\d+)_", dialect = Rust);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 9169usize,
        id: "2e6861405be20d5a",
        pattern: "^(?:\\* )?`(\\w+)`:?\\s*(.*)",
        engine: "Rust regex",
        url: "https://github.com/facebook/buck2/blob/6200659522f23add84a9cd842e6689ba7556caca/starlark-rust/starlark/src/docs/parse.rs#L391",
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
        index: 14533usize,
        id: "e9d66b2868efa53b",
        pattern: "(?i)^Someone's(?-u:\\b)(.*)$",
        engine: "Rust regex",
        url: "https://github.com/jmoyers/everquest-companion/blob/52713f4b46cd6201b6eff044c54e644bb8242cb2/engine/crates/eqlog/src/spelldb/mod.rs#L170",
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
        index: 1570usize,
        id: "18d52f3e612033e9",
        pattern: "(?i)^SHOW (.*?);?$",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/postgres/fixtures.rs#L51",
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
        index: 1568usize,
        id: "bde0d2eb70df9c9e",
        pattern: "(?i)^SET TRANSACTION (.*?);?$",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/postgres/fixtures.rs#L53",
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
        index: 1584usize,
        id: "97d26731bc47bee5",
        pattern: "(?i)^sha512sums?\\.txt$",
        engine: "Rust regex",
        url: "https://github.com/jdx/mise/blob/1b78447a2850cd245dcf1636ebd699fc09cdc989/src/backend/asset_matcher.rs#L887",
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
        index: 1583usize,
        id: "d79be40819f9777e",
        pattern: "(?i)^sha256sums?\\.txt$",
        engine: "Rust regex",
        url: "https://github.com/jdx/mise/blob/1b78447a2850cd245dcf1636ebd699fc09cdc989/src/backend/asset_matcher.rs#L886",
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
        index: 14683usize,
        id: "76343442490f45ef",
        pattern: "(?i)^[a-z0-9][a-z0-9_-]{0,63}$",
        engine: "Rust regex",
        url: "https://github.com/onepointconsulting/rust-bot/blob/518aa4cbe50b6dd0cc469ce743b3666a2f4f282d/src/channels/websocket/runtime.rs#L2114",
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
        index: 14721usize,
        id: "bf0f47381403dc00",
        pattern: "(?i)^\\[(p[0-3])\\]\\s*",
        engine: "Rust regex",
        url: "https://github.com/0xSero/litter/blob/e5138f495f94a74d2897417404209fadd4213450/shared/rust-bridge/codex-mobile-client/src/parser.rs#L426",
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
        index: 14745usize,
        id: "50f0ebc532afd779",
        pattern: "^c\\[(?P<Bank>0x[0-9a-fA-F]+)\\]\\[(?P<Inner>[^\\]]+)\\]$",
        engine: "Rust regex",
        url: "https://github.com/kacper-daftcode/cubit/blob/1eb8dc68d977c323fb6a24a60b8b76cc0813bc59/src/parser.rs#L26",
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
        index: 14193usize,
        id: "baf5309045df5059",
        pattern: "^I([uUsS])(\\d+)",
        engine: "Rust regex",
        url: "https://github.com/rust-lang/rust/blob/6bb812b714cce8e08864b7b569303f25ab08eaad/library/stdarch/crates/stdarch-gen-hexagon/src/scalar.rs#L312",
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
        index: 11696usize,
        id: "65793fddf8da082b",
        pattern: "^\\$(\\d+)",
        engine: "Rust regex",
        url: "https://github.com/lapce/lapce/blob/c9e4c33948033f10f003991a037d949a708eedf8/lapce-app/src/snippet.rs#L131",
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
        index: 14558usize,
        id: "46192dd766e29de1",
        pattern: "^Nmap scan report for (.+)$",
        engine: "Rust regex",
        url: "https://github.com/Hacck3y/pentoken/blob/810204ac108c3bb8190562b512626270edda47f9/src/cmds/security/nmap_cmd.rs#L9",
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
        index: 14457usize,
        id: "e71500741c3188d5",
        pattern: "^diff --combined (.+)$",
        engine: "Rust regex",
        url: "https://github.com/diegonmarcos/cloud-u-containers/blob/df3825f078ebc0c0c3ff0747ec65d3afc00a716b/user-ai_my-ai-api/src/code/vendor/headroom/crates/headroom-core/src/transforms/diff_compressor.rs#L638",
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
        index: 14458usize,
        id: "fa58ac741d24c114",
        pattern: "^diff --cc (.+)$",
        engine: "Rust regex",
        url: "https://github.com/diegonmarcos/cloud-u-containers/blob/df3825f078ebc0c0c3ff0747ec65d3afc00a716b/user-ai_my-ai-api/src/code/vendor/headroom/crates/headroom-core/src/transforms/diff_compressor.rs#L643",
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
        index: 8636usize,
        id: "5655564b9ff7a64f",
        pattern: "^# ([\\w -]+)\\s*$",
        engine: "Rust regex",
        url: "https://github.com/facebook/buck2/blob/6200659522f23add84a9cd842e6689ba7556caca/starlark-rust/starlark/src/docs/parse.rs#L268",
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
        index: 14231usize,
        id: "7f6af39b6c1385de",
        pattern: "^temporary file: path \"([^\"]+)\", size (\\d+)",
        engine: "Rust regex",
        url: "https://github.com/PostHog/posthog/blob/bb9b07e671770c3fca26b2f1cc52a7a9000be94d/rust/pgcollector/src/logs/parse.rs#L262",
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
        index: 14456usize,
        id: "52848e3c63eeccc1",
        pattern: "^diff --git a/(.+) b/(.+)$",
        engine: "Rust regex",
        url: "https://github.com/diegonmarcos/cloud-u-containers/blob/df3825f078ebc0c0c3ff0747ec65d3afc00a716b/user-ai_my-ai-api/src/code/vendor/headroom/crates/headroom-core/src/transforms/diff_compressor.rs#L628",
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
        index: 12709usize,
        id: "8549957b9d6c452c",
        pattern: "^macosx_(?P<major>\\d+)_(?P<minor>\\d+)_(?P<arch>.+)$",
        engine: "Rust regex",
        url: "https://github.com/PyO3/maturin/blob/479658ad9bce22c6e4955b2e47182111c166e37c/src/target/legacy_py.rs#L9",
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
        index: 11702usize,
        id: "6e9969d7ea86a469",
        pattern: "^\\$\\{(\\d+):(.*?)\\}",
        engine: "Rust regex",
        url: "https://github.com/lapce/lapce/blob/c9e4c33948033f10f003991a037d949a708eedf8/lapce-app/src/snippet.rs#L179",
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
        index: 14213usize,
        id: "89dabcce14cc7d57",
        pattern: "^@img/sharp-([\\w-]+)/",
        engine: "Rust regex",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/turbopack/crates/turbopack-core/src/node_addon_module.rs#L55",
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
        index: 11703usize,
        id: "dd1e25b5f86afdff",
        pattern: "^\\$\\{(\\d+)\\}",
        engine: "Rust regex",
        url: "https://github.com/lapce/lapce/blob/c9e4c33948033f10f003991a037d949a708eedf8/lapce-app/src/snippet.rs#L134",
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
        index: 14171usize,
        id: "f2c27b02e6803d50",
        pattern: "^-\\[ RECORD (\\d+) \\]-",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/cloud/psql_cmd.rs#L21",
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
        index: 8614usize,
        id: "0fdaf032c5483281",
        pattern: "^\"(.+)\"$",
        engine: "Rust regex",
        url: "https://github.com/vectordotdev/vrl/blob/eae43fef51bbe122a87281b5edfae5e03fe8d168/src/datadog/search/node.rs#L345",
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
        index: 14744usize,
        id: "9ac442073d925e30",
        pattern: "^\\[(?P<CC>[^\\]]+)\\]\\s*(?P<Asm>.+)$",
        engine: "Rust regex",
        url: "https://github.com/kacper-daftcode/cubit/blob/1eb8dc68d977c323fb6a24a60b8b76cc0813bc59/src/parser.rs#L22",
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
        index: 14723usize,
        id: "3fa99f477a2b18d2",
        pattern: "^Program (.*) invoke.*$",
        engine: "Rust regex",
        url: "https://github.com/raydium-io/raydium-clmm/blob/ed7c84a54ced59c55981780546adb0b4583dcf85/client/src/instructions/events_instructions_parse.rs#L77",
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
        index: 14724usize,
        id: "d2c616d0d0727013",
        pattern: "^Program (.*) success*$",
        engine: "Rust regex",
        url: "https://github.com/raydium-io/raydium-clmm/blob/ed7c84a54ced59c55981780546adb0b4583dcf85/client/src/instructions/events_instructions_parse.rs#L205",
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
        index: 14400usize,
        id: "dbbdaf0aef0089c4",
        pattern: "^next[/\\\\]dist[/\\\\]compiled[/\\\\].*\\.mjs$",
        engine: "Rust regex",
        url: "https://github.com/Aloys7878/ROYAL-MIX-/blob/1ab0ab6779e24a00996644e7d4ed5484e6a0dbc8/rspack/crates/binding/src/handle_externals.rs#L52",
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
        index: 14398usize,
        id: "e35aeef199abe913",
        pattern: "^next[/\\\\]dist[/\\\\]compiled[/\\\\].*\\.c?js$",
        engine: "Rust regex",
        url: "https://github.com/Aloys7878/ROYAL-MIX-/blob/1ab0ab6779e24a00996644e7d4ed5484e6a0dbc8/rspack/crates/binding/src/handle_externals.rs#L44",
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
        index: 14315usize,
        id: "2cb2f67b18d8866c",
        pattern: "^Total output lines: \\d+$",
        engine: "Rust regex",
        url: "https://github.com/Dicklesworthstone/pi_agent_rust/blob/b7b5988b3a4ee83cb2baae24c6a44fb182c68e58/src/bin/pi_legacy_capture.rs#L1681",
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
        index: 12698usize,
        id: "3c8b50fd2c296267",
        pattern: "^libpython3\\.\\d+m?u?t?\\.so\\.\\d+\\.\\d+$",
        engine: "Rust regex",
        url: "https://github.com/PyO3/maturin/blob/479658ad9bce22c6e4955b2e47182111c166e37c/src/auditwheel/linux.rs#L31",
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
        index: 12376usize,
        id: "6cc99c12ddf4a9ca",
        pattern: "^android_(?:\\d+)_(?P<arch>.+)$",
        engine: "Rust regex",
        url: "https://github.com/PyO3/maturin/blob/479658ad9bce22c6e4955b2e47182111c166e37c/src/target/legacy_py.rs#L16",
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
        index: 14365usize,
        id: "f9050366828b9be2",
        pattern: "^sw\\d+-(\\d+)_",
        engine: "Rust regex",
        url: "https://github.com/deanyou/virtuoso-cli/blob/d259fbfc3296210e4b94111269149eb420e720f8/src/spectre/parsers.rs#L191",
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
    fn setup_native_2e6861405be20d5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_2E6861405BE20D5A, GROUP_NAME, "count_rust_w_s_2e6861405be20d5a")]
    #[bench::empty(args = (0usize), setup = setup_native_2e6861405be20d5a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2e6861405be20d5a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2e6861405be20d5a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2e6861405be20d5a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2e6861405be20d5a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2e6861405be20d5a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2e6861405be20d5a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2e6861405be20d5a)]
    #[bench::space_run(args = (8usize), setup = setup_native_2e6861405be20d5a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2e6861405be20d5a)]
    #[bench::alternating(args = (10usize), setup = setup_native_2e6861405be20d5a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2e6861405be20d5a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2e6861405be20d5a)]
    fn native_2e6861405be20d5a(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2e6861405be20d5a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2e6861405be20d5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2E6861405BE20D5A,
        GROUP_NAME,
        "count_rust_w_s_2e6861405be20d5a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2e6861405be20d5a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2e6861405be20d5a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2e6861405be20d5a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2e6861405be20d5a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2e6861405be20d5a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2e6861405be20d5a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2e6861405be20d5a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2e6861405be20d5a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2e6861405be20d5a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2e6861405be20d5a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2e6861405be20d5a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2e6861405be20d5a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2e6861405be20d5a)]
    fn reference_2e6861405be20d5a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2e6861405be20d5a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e9d66b2868efa53b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E9D66B2868EFA53B,
        GROUP_NAME,
        "count_rust_i_someone_s_u_e9d66b2868efa53b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e9d66b2868efa53b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e9d66b2868efa53b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e9d66b2868efa53b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e9d66b2868efa53b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e9d66b2868efa53b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e9d66b2868efa53b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e9d66b2868efa53b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e9d66b2868efa53b)]
    #[bench::space_run(args = (8usize), setup = setup_native_e9d66b2868efa53b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e9d66b2868efa53b)]
    #[bench::alternating(args = (10usize), setup = setup_native_e9d66b2868efa53b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e9d66b2868efa53b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e9d66b2868efa53b)]
    fn native_e9d66b2868efa53b(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e9d66b2868efa53b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9d66b2868efa53b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9D66B2868EFA53B,
        GROUP_NAME,
        "count_rust_i_someone_s_u_e9d66b2868efa53b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9d66b2868efa53b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9d66b2868efa53b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9d66b2868efa53b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9d66b2868efa53b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9d66b2868efa53b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9d66b2868efa53b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9d66b2868efa53b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9d66b2868efa53b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9d66b2868efa53b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9d66b2868efa53b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9d66b2868efa53b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9d66b2868efa53b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9d66b2868efa53b)]
    fn reference_e9d66b2868efa53b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9d66b2868efa53b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_18d52f3e612033e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_18D52F3E612033E9,
        GROUP_NAME,
        "count_rust_i_show_18d52f3e612033e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_18d52f3e612033e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_18d52f3e612033e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_18d52f3e612033e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_18d52f3e612033e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_18d52f3e612033e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_18d52f3e612033e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_18d52f3e612033e9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_18d52f3e612033e9)]
    #[bench::space_run(args = (8usize), setup = setup_native_18d52f3e612033e9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_18d52f3e612033e9)]
    #[bench::alternating(args = (10usize), setup = setup_native_18d52f3e612033e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_18d52f3e612033e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_18d52f3e612033e9)]
    fn native_18d52f3e612033e9(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_18d52f3e612033e9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_18d52f3e612033e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_18D52F3E612033E9,
        GROUP_NAME,
        "count_rust_i_show_18d52f3e612033e9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_18d52f3e612033e9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_18d52f3e612033e9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_18d52f3e612033e9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_18d52f3e612033e9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_18d52f3e612033e9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_18d52f3e612033e9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_18d52f3e612033e9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_18d52f3e612033e9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_18d52f3e612033e9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_18d52f3e612033e9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_18d52f3e612033e9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_18d52f3e612033e9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_18d52f3e612033e9)]
    fn reference_18d52f3e612033e9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_18d52f3e612033e9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bde0d2eb70df9c9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BDE0D2EB70DF9C9E,
        GROUP_NAME,
        "count_rust_i_set_transaction_bde0d2eb70df9c9e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bde0d2eb70df9c9e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bde0d2eb70df9c9e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bde0d2eb70df9c9e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bde0d2eb70df9c9e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bde0d2eb70df9c9e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bde0d2eb70df9c9e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bde0d2eb70df9c9e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bde0d2eb70df9c9e)]
    #[bench::space_run(args = (8usize), setup = setup_native_bde0d2eb70df9c9e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bde0d2eb70df9c9e)]
    #[bench::alternating(args = (10usize), setup = setup_native_bde0d2eb70df9c9e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bde0d2eb70df9c9e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bde0d2eb70df9c9e)]
    fn native_bde0d2eb70df9c9e(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bde0d2eb70df9c9e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bde0d2eb70df9c9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BDE0D2EB70DF9C9E,
        GROUP_NAME,
        "count_rust_i_set_transaction_bde0d2eb70df9c9e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bde0d2eb70df9c9e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bde0d2eb70df9c9e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bde0d2eb70df9c9e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bde0d2eb70df9c9e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bde0d2eb70df9c9e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bde0d2eb70df9c9e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bde0d2eb70df9c9e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bde0d2eb70df9c9e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bde0d2eb70df9c9e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bde0d2eb70df9c9e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bde0d2eb70df9c9e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bde0d2eb70df9c9e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bde0d2eb70df9c9e)]
    fn reference_bde0d2eb70df9c9e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bde0d2eb70df9c9e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_97d26731bc47bee5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_97D26731BC47BEE5,
        GROUP_NAME,
        "count_rust_i_sha512sums_txt_97d26731bc47bee5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_97d26731bc47bee5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_97d26731bc47bee5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_97d26731bc47bee5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_97d26731bc47bee5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_97d26731bc47bee5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_97d26731bc47bee5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_97d26731bc47bee5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_97d26731bc47bee5)]
    #[bench::space_run(args = (8usize), setup = setup_native_97d26731bc47bee5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_97d26731bc47bee5)]
    #[bench::alternating(args = (10usize), setup = setup_native_97d26731bc47bee5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_97d26731bc47bee5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_97d26731bc47bee5)]
    fn native_97d26731bc47bee5(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_97d26731bc47bee5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_97d26731bc47bee5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_97D26731BC47BEE5,
        GROUP_NAME,
        "count_rust_i_sha512sums_txt_97d26731bc47bee5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_97d26731bc47bee5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_97d26731bc47bee5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_97d26731bc47bee5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_97d26731bc47bee5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_97d26731bc47bee5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_97d26731bc47bee5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_97d26731bc47bee5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_97d26731bc47bee5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_97d26731bc47bee5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_97d26731bc47bee5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_97d26731bc47bee5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_97d26731bc47bee5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_97d26731bc47bee5)]
    fn reference_97d26731bc47bee5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_97d26731bc47bee5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d79be40819f9777e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D79BE40819F9777E,
        GROUP_NAME,
        "count_rust_i_sha256sums_txt_d79be40819f9777e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d79be40819f9777e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d79be40819f9777e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d79be40819f9777e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d79be40819f9777e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d79be40819f9777e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d79be40819f9777e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d79be40819f9777e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d79be40819f9777e)]
    #[bench::space_run(args = (8usize), setup = setup_native_d79be40819f9777e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d79be40819f9777e)]
    #[bench::alternating(args = (10usize), setup = setup_native_d79be40819f9777e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d79be40819f9777e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d79be40819f9777e)]
    fn native_d79be40819f9777e(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d79be40819f9777e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d79be40819f9777e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D79BE40819F9777E,
        GROUP_NAME,
        "count_rust_i_sha256sums_txt_d79be40819f9777e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d79be40819f9777e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d79be40819f9777e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d79be40819f9777e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d79be40819f9777e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d79be40819f9777e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d79be40819f9777e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d79be40819f9777e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d79be40819f9777e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d79be40819f9777e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d79be40819f9777e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d79be40819f9777e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d79be40819f9777e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d79be40819f9777e)]
    fn reference_d79be40819f9777e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d79be40819f9777e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_76343442490f45ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_76343442490F45EF,
        GROUP_NAME,
        "count_rust_i_a_z0_9_76343442490f45ef"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_76343442490f45ef)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_76343442490f45ef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_76343442490f45ef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_76343442490f45ef)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_76343442490f45ef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_76343442490f45ef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_76343442490f45ef)]
    #[bench::zero_run(args = (7usize), setup = setup_native_76343442490f45ef)]
    #[bench::space_run(args = (8usize), setup = setup_native_76343442490f45ef)]
    #[bench::newline_run(args = (9usize), setup = setup_native_76343442490f45ef)]
    #[bench::alternating(args = (10usize), setup = setup_native_76343442490f45ef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_76343442490f45ef)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_76343442490f45ef)]
    fn native_76343442490f45ef(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_76343442490f45ef"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_76343442490f45ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_76343442490F45EF,
        GROUP_NAME,
        "count_rust_i_a_z0_9_76343442490f45ef"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_76343442490f45ef)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_76343442490f45ef)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_76343442490f45ef)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_76343442490f45ef)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_76343442490f45ef)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_76343442490f45ef)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_76343442490f45ef)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_76343442490f45ef)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_76343442490f45ef)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_76343442490f45ef)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_76343442490f45ef)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_76343442490f45ef)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_76343442490f45ef)]
    fn reference_76343442490f45ef(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_76343442490f45ef"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bf0f47381403dc00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BF0F47381403DC00,
        GROUP_NAME,
        "count_rust_i_p_0_3_bf0f47381403dc00"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bf0f47381403dc00)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bf0f47381403dc00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bf0f47381403dc00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bf0f47381403dc00)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bf0f47381403dc00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bf0f47381403dc00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bf0f47381403dc00)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bf0f47381403dc00)]
    #[bench::space_run(args = (8usize), setup = setup_native_bf0f47381403dc00)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bf0f47381403dc00)]
    #[bench::alternating(args = (10usize), setup = setup_native_bf0f47381403dc00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bf0f47381403dc00)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bf0f47381403dc00)]
    fn native_bf0f47381403dc00(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bf0f47381403dc00"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bf0f47381403dc00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BF0F47381403DC00,
        GROUP_NAME,
        "count_rust_i_p_0_3_bf0f47381403dc00"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bf0f47381403dc00)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bf0f47381403dc00)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bf0f47381403dc00)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bf0f47381403dc00)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bf0f47381403dc00)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bf0f47381403dc00)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bf0f47381403dc00)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bf0f47381403dc00)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bf0f47381403dc00)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bf0f47381403dc00)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bf0f47381403dc00)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bf0f47381403dc00)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bf0f47381403dc00)]
    fn reference_bf0f47381403dc00(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bf0f47381403dc00"
        );
        std::hint::black_box(result)
    }
    fn setup_native_50f0ebc532afd779(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_50F0EBC532AFD779,
        GROUP_NAME,
        "count_rust_c_p_bank_0x_50f0ebc532afd779"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_50f0ebc532afd779)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_50f0ebc532afd779)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_50f0ebc532afd779)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_50f0ebc532afd779)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_50f0ebc532afd779)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_50f0ebc532afd779)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_50f0ebc532afd779)]
    #[bench::zero_run(args = (7usize), setup = setup_native_50f0ebc532afd779)]
    #[bench::space_run(args = (8usize), setup = setup_native_50f0ebc532afd779)]
    #[bench::newline_run(args = (9usize), setup = setup_native_50f0ebc532afd779)]
    #[bench::alternating(args = (10usize), setup = setup_native_50f0ebc532afd779)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_50f0ebc532afd779)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_50f0ebc532afd779)]
    fn native_50f0ebc532afd779(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_50f0ebc532afd779"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_50f0ebc532afd779(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_50F0EBC532AFD779,
        GROUP_NAME,
        "count_rust_c_p_bank_0x_50f0ebc532afd779"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_50f0ebc532afd779)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_50f0ebc532afd779)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_50f0ebc532afd779)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_50f0ebc532afd779)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_50f0ebc532afd779)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_50f0ebc532afd779)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_50f0ebc532afd779)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_50f0ebc532afd779)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_50f0ebc532afd779)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_50f0ebc532afd779)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_50f0ebc532afd779)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_50f0ebc532afd779)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_50f0ebc532afd779)]
    fn reference_50f0ebc532afd779(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_50f0ebc532afd779"
        );
        std::hint::black_box(result)
    }
    fn setup_native_baf5309045df5059(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BAF5309045DF5059,
        GROUP_NAME,
        "count_rust_i_uuss_d_baf5309045df5059"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_baf5309045df5059)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_baf5309045df5059)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_baf5309045df5059)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_baf5309045df5059)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_baf5309045df5059)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_baf5309045df5059)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_baf5309045df5059)]
    #[bench::zero_run(args = (7usize), setup = setup_native_baf5309045df5059)]
    #[bench::space_run(args = (8usize), setup = setup_native_baf5309045df5059)]
    #[bench::newline_run(args = (9usize), setup = setup_native_baf5309045df5059)]
    #[bench::alternating(args = (10usize), setup = setup_native_baf5309045df5059)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_baf5309045df5059)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_baf5309045df5059)]
    fn native_baf5309045df5059(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_baf5309045df5059"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_baf5309045df5059(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BAF5309045DF5059,
        GROUP_NAME,
        "count_rust_i_uuss_d_baf5309045df5059"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_baf5309045df5059)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_baf5309045df5059)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_baf5309045df5059)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_baf5309045df5059)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_baf5309045df5059)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_baf5309045df5059)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_baf5309045df5059)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_baf5309045df5059)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_baf5309045df5059)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_baf5309045df5059)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_baf5309045df5059)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_baf5309045df5059)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_baf5309045df5059)]
    fn reference_baf5309045df5059(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_baf5309045df5059"
        );
        std::hint::black_box(result)
    }
    fn setup_native_65793fddf8da082b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_65793FDDF8DA082B, GROUP_NAME, "count_rust_d_65793fddf8da082b")]
    #[bench::empty(args = (0usize), setup = setup_native_65793fddf8da082b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_65793fddf8da082b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_65793fddf8da082b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_65793fddf8da082b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_65793fddf8da082b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_65793fddf8da082b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_65793fddf8da082b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_65793fddf8da082b)]
    #[bench::space_run(args = (8usize), setup = setup_native_65793fddf8da082b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_65793fddf8da082b)]
    #[bench::alternating(args = (10usize), setup = setup_native_65793fddf8da082b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_65793fddf8da082b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_65793fddf8da082b)]
    fn native_65793fddf8da082b(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_65793fddf8da082b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_65793fddf8da082b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_65793FDDF8DA082B,
        GROUP_NAME,
        "count_rust_d_65793fddf8da082b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_65793fddf8da082b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_65793fddf8da082b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_65793fddf8da082b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_65793fddf8da082b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_65793fddf8da082b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_65793fddf8da082b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_65793fddf8da082b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_65793fddf8da082b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_65793fddf8da082b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_65793fddf8da082b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_65793fddf8da082b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_65793fddf8da082b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_65793fddf8da082b)]
    fn reference_65793fddf8da082b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_65793fddf8da082b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_46192dd766e29de1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_46192DD766E29DE1,
        GROUP_NAME,
        "count_rust_nmap_scan_report_for_46192dd766e29de1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_46192dd766e29de1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_46192dd766e29de1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_46192dd766e29de1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_46192dd766e29de1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_46192dd766e29de1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_46192dd766e29de1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_46192dd766e29de1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_46192dd766e29de1)]
    #[bench::space_run(args = (8usize), setup = setup_native_46192dd766e29de1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_46192dd766e29de1)]
    #[bench::alternating(args = (10usize), setup = setup_native_46192dd766e29de1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_46192dd766e29de1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_46192dd766e29de1)]
    fn native_46192dd766e29de1(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_46192dd766e29de1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_46192dd766e29de1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_46192DD766E29DE1,
        GROUP_NAME,
        "count_rust_nmap_scan_report_for_46192dd766e29de1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_46192dd766e29de1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_46192dd766e29de1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_46192dd766e29de1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_46192dd766e29de1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_46192dd766e29de1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_46192dd766e29de1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_46192dd766e29de1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_46192dd766e29de1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_46192dd766e29de1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_46192dd766e29de1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_46192dd766e29de1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_46192dd766e29de1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_46192dd766e29de1)]
    fn reference_46192dd766e29de1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_46192dd766e29de1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e71500741c3188d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E71500741C3188D5,
        GROUP_NAME,
        "count_rust_diff_combined_e71500741c3188d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e71500741c3188d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e71500741c3188d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e71500741c3188d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e71500741c3188d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e71500741c3188d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e71500741c3188d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e71500741c3188d5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e71500741c3188d5)]
    #[bench::space_run(args = (8usize), setup = setup_native_e71500741c3188d5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e71500741c3188d5)]
    #[bench::alternating(args = (10usize), setup = setup_native_e71500741c3188d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e71500741c3188d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e71500741c3188d5)]
    fn native_e71500741c3188d5(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e71500741c3188d5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e71500741c3188d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E71500741C3188D5,
        GROUP_NAME,
        "count_rust_diff_combined_e71500741c3188d5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e71500741c3188d5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e71500741c3188d5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e71500741c3188d5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e71500741c3188d5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e71500741c3188d5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e71500741c3188d5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e71500741c3188d5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e71500741c3188d5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e71500741c3188d5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e71500741c3188d5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e71500741c3188d5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e71500741c3188d5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e71500741c3188d5)]
    fn reference_e71500741c3188d5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e71500741c3188d5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fa58ac741d24c114(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FA58AC741D24C114,
        GROUP_NAME,
        "count_rust_diff_cc_fa58ac741d24c114"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fa58ac741d24c114)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fa58ac741d24c114)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fa58ac741d24c114)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fa58ac741d24c114)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fa58ac741d24c114)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fa58ac741d24c114)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fa58ac741d24c114)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fa58ac741d24c114)]
    #[bench::space_run(args = (8usize), setup = setup_native_fa58ac741d24c114)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fa58ac741d24c114)]
    #[bench::alternating(args = (10usize), setup = setup_native_fa58ac741d24c114)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fa58ac741d24c114)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fa58ac741d24c114)]
    fn native_fa58ac741d24c114(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fa58ac741d24c114"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa58ac741d24c114(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA58AC741D24C114,
        GROUP_NAME,
        "count_rust_diff_cc_fa58ac741d24c114"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa58ac741d24c114)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa58ac741d24c114)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa58ac741d24c114)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa58ac741d24c114)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa58ac741d24c114)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa58ac741d24c114)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa58ac741d24c114)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa58ac741d24c114)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa58ac741d24c114)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa58ac741d24c114)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa58ac741d24c114)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa58ac741d24c114)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa58ac741d24c114)]
    fn reference_fa58ac741d24c114(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa58ac741d24c114"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5655564b9ff7a64f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_5655564B9FF7A64F, GROUP_NAME, "count_rust_w_s_5655564b9ff7a64f")]
    #[bench::empty(args = (0usize), setup = setup_native_5655564b9ff7a64f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5655564b9ff7a64f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5655564b9ff7a64f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5655564b9ff7a64f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5655564b9ff7a64f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5655564b9ff7a64f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5655564b9ff7a64f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5655564b9ff7a64f)]
    #[bench::space_run(args = (8usize), setup = setup_native_5655564b9ff7a64f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5655564b9ff7a64f)]
    #[bench::alternating(args = (10usize), setup = setup_native_5655564b9ff7a64f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5655564b9ff7a64f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5655564b9ff7a64f)]
    fn native_5655564b9ff7a64f(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5655564b9ff7a64f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5655564b9ff7a64f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5655564B9FF7A64F,
        GROUP_NAME,
        "count_rust_w_s_5655564b9ff7a64f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5655564b9ff7a64f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5655564b9ff7a64f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5655564b9ff7a64f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5655564b9ff7a64f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5655564b9ff7a64f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5655564b9ff7a64f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5655564b9ff7a64f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5655564b9ff7a64f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5655564b9ff7a64f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5655564b9ff7a64f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5655564b9ff7a64f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5655564b9ff7a64f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5655564b9ff7a64f)]
    fn reference_5655564b9ff7a64f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5655564b9ff7a64f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7f6af39b6c1385de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7F6AF39B6C1385DE,
        GROUP_NAME,
        "count_rust_temporary_file_path_size_7f6af39b6c1385de"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7f6af39b6c1385de)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7f6af39b6c1385de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7f6af39b6c1385de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7f6af39b6c1385de)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7f6af39b6c1385de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7f6af39b6c1385de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7f6af39b6c1385de)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7f6af39b6c1385de)]
    #[bench::space_run(args = (8usize), setup = setup_native_7f6af39b6c1385de)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7f6af39b6c1385de)]
    #[bench::alternating(args = (10usize), setup = setup_native_7f6af39b6c1385de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7f6af39b6c1385de)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7f6af39b6c1385de)]
    fn native_7f6af39b6c1385de(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7f6af39b6c1385de"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7f6af39b6c1385de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7F6AF39B6C1385DE,
        GROUP_NAME,
        "count_rust_temporary_file_path_size_7f6af39b6c1385de"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7f6af39b6c1385de)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7f6af39b6c1385de)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7f6af39b6c1385de)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7f6af39b6c1385de)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7f6af39b6c1385de)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7f6af39b6c1385de)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7f6af39b6c1385de)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7f6af39b6c1385de)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7f6af39b6c1385de)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7f6af39b6c1385de)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7f6af39b6c1385de)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7f6af39b6c1385de)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7f6af39b6c1385de)]
    fn reference_7f6af39b6c1385de(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7f6af39b6c1385de"
        );
        std::hint::black_box(result)
    }
    fn setup_native_52848e3c63eeccc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_52848E3C63EECCC1,
        GROUP_NAME,
        "count_rust_diff_git_a_b_52848e3c63eeccc1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_52848e3c63eeccc1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_52848e3c63eeccc1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_52848e3c63eeccc1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_52848e3c63eeccc1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_52848e3c63eeccc1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_52848e3c63eeccc1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_52848e3c63eeccc1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_52848e3c63eeccc1)]
    #[bench::space_run(args = (8usize), setup = setup_native_52848e3c63eeccc1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_52848e3c63eeccc1)]
    #[bench::alternating(args = (10usize), setup = setup_native_52848e3c63eeccc1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_52848e3c63eeccc1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_52848e3c63eeccc1)]
    fn native_52848e3c63eeccc1(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_52848e3c63eeccc1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_52848e3c63eeccc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_52848E3C63EECCC1,
        GROUP_NAME,
        "count_rust_diff_git_a_b_52848e3c63eeccc1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_52848e3c63eeccc1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_52848e3c63eeccc1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_52848e3c63eeccc1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_52848e3c63eeccc1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_52848e3c63eeccc1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_52848e3c63eeccc1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_52848e3c63eeccc1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_52848e3c63eeccc1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_52848e3c63eeccc1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_52848e3c63eeccc1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_52848e3c63eeccc1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_52848e3c63eeccc1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_52848e3c63eeccc1)]
    fn reference_52848e3c63eeccc1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_52848e3c63eeccc1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8549957b9d6c452c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8549957B9D6C452C,
        GROUP_NAME,
        "count_rust_macosx_p_major_d_8549957b9d6c452c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8549957b9d6c452c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8549957b9d6c452c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8549957b9d6c452c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8549957b9d6c452c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8549957b9d6c452c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8549957b9d6c452c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8549957b9d6c452c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8549957b9d6c452c)]
    #[bench::space_run(args = (8usize), setup = setup_native_8549957b9d6c452c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8549957b9d6c452c)]
    #[bench::alternating(args = (10usize), setup = setup_native_8549957b9d6c452c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8549957b9d6c452c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8549957b9d6c452c)]
    fn native_8549957b9d6c452c(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8549957b9d6c452c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8549957b9d6c452c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8549957B9D6C452C,
        GROUP_NAME,
        "count_rust_macosx_p_major_d_8549957b9d6c452c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8549957b9d6c452c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8549957b9d6c452c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8549957b9d6c452c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8549957b9d6c452c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8549957b9d6c452c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8549957b9d6c452c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8549957b9d6c452c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8549957b9d6c452c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8549957b9d6c452c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8549957b9d6c452c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8549957b9d6c452c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8549957b9d6c452c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8549957b9d6c452c)]
    fn reference_8549957b9d6c452c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8549957b9d6c452c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6e9969d7ea86a469(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_6E9969D7EA86A469, GROUP_NAME, "count_rust_d_6e9969d7ea86a469")]
    #[bench::empty(args = (0usize), setup = setup_native_6e9969d7ea86a469)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6e9969d7ea86a469)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6e9969d7ea86a469)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6e9969d7ea86a469)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6e9969d7ea86a469)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6e9969d7ea86a469)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6e9969d7ea86a469)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6e9969d7ea86a469)]
    #[bench::space_run(args = (8usize), setup = setup_native_6e9969d7ea86a469)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6e9969d7ea86a469)]
    #[bench::alternating(args = (10usize), setup = setup_native_6e9969d7ea86a469)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6e9969d7ea86a469)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6e9969d7ea86a469)]
    fn native_6e9969d7ea86a469(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6e9969d7ea86a469"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6e9969d7ea86a469(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6E9969D7EA86A469,
        GROUP_NAME,
        "count_rust_d_6e9969d7ea86a469"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6e9969d7ea86a469)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6e9969d7ea86a469)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6e9969d7ea86a469)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6e9969d7ea86a469)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6e9969d7ea86a469)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6e9969d7ea86a469)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6e9969d7ea86a469)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6e9969d7ea86a469)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6e9969d7ea86a469)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6e9969d7ea86a469)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6e9969d7ea86a469)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6e9969d7ea86a469)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6e9969d7ea86a469)]
    fn reference_6e9969d7ea86a469(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6e9969d7ea86a469"
        );
        std::hint::black_box(result)
    }
    fn setup_native_89dabcce14cc7d57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_89DABCCE14CC7D57,
        GROUP_NAME,
        "count_rust_img_sharp_w_89dabcce14cc7d57"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_89dabcce14cc7d57)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_89dabcce14cc7d57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_89dabcce14cc7d57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_89dabcce14cc7d57)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_89dabcce14cc7d57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_89dabcce14cc7d57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_89dabcce14cc7d57)]
    #[bench::zero_run(args = (7usize), setup = setup_native_89dabcce14cc7d57)]
    #[bench::space_run(args = (8usize), setup = setup_native_89dabcce14cc7d57)]
    #[bench::newline_run(args = (9usize), setup = setup_native_89dabcce14cc7d57)]
    #[bench::alternating(args = (10usize), setup = setup_native_89dabcce14cc7d57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_89dabcce14cc7d57)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_89dabcce14cc7d57)]
    fn native_89dabcce14cc7d57(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_89dabcce14cc7d57"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_89dabcce14cc7d57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_89DABCCE14CC7D57,
        GROUP_NAME,
        "count_rust_img_sharp_w_89dabcce14cc7d57"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_89dabcce14cc7d57)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_89dabcce14cc7d57)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_89dabcce14cc7d57)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_89dabcce14cc7d57)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_89dabcce14cc7d57)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_89dabcce14cc7d57)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_89dabcce14cc7d57)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_89dabcce14cc7d57)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_89dabcce14cc7d57)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_89dabcce14cc7d57)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_89dabcce14cc7d57)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_89dabcce14cc7d57)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_89dabcce14cc7d57)]
    fn reference_89dabcce14cc7d57(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_89dabcce14cc7d57"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dd1e25b5f86afdff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_DD1E25B5F86AFDFF, GROUP_NAME, "count_rust_d_dd1e25b5f86afdff")]
    #[bench::empty(args = (0usize), setup = setup_native_dd1e25b5f86afdff)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dd1e25b5f86afdff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dd1e25b5f86afdff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dd1e25b5f86afdff)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dd1e25b5f86afdff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dd1e25b5f86afdff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dd1e25b5f86afdff)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dd1e25b5f86afdff)]
    #[bench::space_run(args = (8usize), setup = setup_native_dd1e25b5f86afdff)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dd1e25b5f86afdff)]
    #[bench::alternating(args = (10usize), setup = setup_native_dd1e25b5f86afdff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dd1e25b5f86afdff)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dd1e25b5f86afdff)]
    fn native_dd1e25b5f86afdff(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dd1e25b5f86afdff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dd1e25b5f86afdff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DD1E25B5F86AFDFF,
        GROUP_NAME,
        "count_rust_d_dd1e25b5f86afdff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dd1e25b5f86afdff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dd1e25b5f86afdff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dd1e25b5f86afdff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dd1e25b5f86afdff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dd1e25b5f86afdff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dd1e25b5f86afdff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dd1e25b5f86afdff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dd1e25b5f86afdff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dd1e25b5f86afdff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dd1e25b5f86afdff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dd1e25b5f86afdff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dd1e25b5f86afdff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dd1e25b5f86afdff)]
    fn reference_dd1e25b5f86afdff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dd1e25b5f86afdff"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f2c27b02e6803d50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F2C27B02E6803D50,
        GROUP_NAME,
        "count_rust_record_d_f2c27b02e6803d50"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f2c27b02e6803d50)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f2c27b02e6803d50)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f2c27b02e6803d50)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f2c27b02e6803d50)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f2c27b02e6803d50)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f2c27b02e6803d50)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f2c27b02e6803d50)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f2c27b02e6803d50)]
    #[bench::space_run(args = (8usize), setup = setup_native_f2c27b02e6803d50)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f2c27b02e6803d50)]
    #[bench::alternating(args = (10usize), setup = setup_native_f2c27b02e6803d50)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f2c27b02e6803d50)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f2c27b02e6803d50)]
    fn native_f2c27b02e6803d50(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f2c27b02e6803d50"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f2c27b02e6803d50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F2C27B02E6803D50,
        GROUP_NAME,
        "count_rust_record_d_f2c27b02e6803d50"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f2c27b02e6803d50)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f2c27b02e6803d50)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f2c27b02e6803d50)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f2c27b02e6803d50)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f2c27b02e6803d50)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f2c27b02e6803d50)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f2c27b02e6803d50)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f2c27b02e6803d50)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f2c27b02e6803d50)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f2c27b02e6803d50)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f2c27b02e6803d50)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f2c27b02e6803d50)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f2c27b02e6803d50)]
    fn reference_f2c27b02e6803d50(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f2c27b02e6803d50"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0fdaf032c5483281(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0FDAF032C5483281,
        GROUP_NAME,
        "count_rust_pattern_0fdaf032c5483281"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0fdaf032c5483281)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0fdaf032c5483281)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0fdaf032c5483281)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0fdaf032c5483281)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0fdaf032c5483281)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0fdaf032c5483281)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0fdaf032c5483281)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0fdaf032c5483281)]
    #[bench::space_run(args = (8usize), setup = setup_native_0fdaf032c5483281)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0fdaf032c5483281)]
    #[bench::alternating(args = (10usize), setup = setup_native_0fdaf032c5483281)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0fdaf032c5483281)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0fdaf032c5483281)]
    fn native_0fdaf032c5483281(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0fdaf032c5483281"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0fdaf032c5483281(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0FDAF032C5483281,
        GROUP_NAME,
        "count_rust_pattern_0fdaf032c5483281"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0fdaf032c5483281)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0fdaf032c5483281)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0fdaf032c5483281)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0fdaf032c5483281)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0fdaf032c5483281)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0fdaf032c5483281)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0fdaf032c5483281)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0fdaf032c5483281)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0fdaf032c5483281)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0fdaf032c5483281)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0fdaf032c5483281)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0fdaf032c5483281)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0fdaf032c5483281)]
    fn reference_0fdaf032c5483281(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0fdaf032c5483281"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9ac442073d925e30(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9AC442073D925E30,
        GROUP_NAME,
        "count_rust_p_cc_s_p_9ac442073d925e30"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9ac442073d925e30)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9ac442073d925e30)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9ac442073d925e30)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9ac442073d925e30)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9ac442073d925e30)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9ac442073d925e30)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9ac442073d925e30)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9ac442073d925e30)]
    #[bench::space_run(args = (8usize), setup = setup_native_9ac442073d925e30)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9ac442073d925e30)]
    #[bench::alternating(args = (10usize), setup = setup_native_9ac442073d925e30)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9ac442073d925e30)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9ac442073d925e30)]
    fn native_9ac442073d925e30(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9ac442073d925e30"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9ac442073d925e30(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9AC442073D925E30,
        GROUP_NAME,
        "count_rust_p_cc_s_p_9ac442073d925e30"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9ac442073d925e30)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9ac442073d925e30)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9ac442073d925e30)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9ac442073d925e30)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9ac442073d925e30)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9ac442073d925e30)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9ac442073d925e30)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9ac442073d925e30)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9ac442073d925e30)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9ac442073d925e30)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9ac442073d925e30)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9ac442073d925e30)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9ac442073d925e30)]
    fn reference_9ac442073d925e30(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9ac442073d925e30"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3fa99f477a2b18d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3FA99F477A2B18D2,
        GROUP_NAME,
        "count_rust_program_invoke_3fa99f477a2b18d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3fa99f477a2b18d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3fa99f477a2b18d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3fa99f477a2b18d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3fa99f477a2b18d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3fa99f477a2b18d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3fa99f477a2b18d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3fa99f477a2b18d2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3fa99f477a2b18d2)]
    #[bench::space_run(args = (8usize), setup = setup_native_3fa99f477a2b18d2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3fa99f477a2b18d2)]
    #[bench::alternating(args = (10usize), setup = setup_native_3fa99f477a2b18d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3fa99f477a2b18d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3fa99f477a2b18d2)]
    fn native_3fa99f477a2b18d2(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3fa99f477a2b18d2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3fa99f477a2b18d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3FA99F477A2B18D2,
        GROUP_NAME,
        "count_rust_program_invoke_3fa99f477a2b18d2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3fa99f477a2b18d2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3fa99f477a2b18d2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3fa99f477a2b18d2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3fa99f477a2b18d2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3fa99f477a2b18d2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3fa99f477a2b18d2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3fa99f477a2b18d2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3fa99f477a2b18d2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3fa99f477a2b18d2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3fa99f477a2b18d2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3fa99f477a2b18d2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3fa99f477a2b18d2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3fa99f477a2b18d2)]
    fn reference_3fa99f477a2b18d2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3fa99f477a2b18d2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d2c616d0d0727013(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D2C616D0D0727013,
        GROUP_NAME,
        "count_rust_program_success_d2c616d0d0727013"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d2c616d0d0727013)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d2c616d0d0727013)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d2c616d0d0727013)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d2c616d0d0727013)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d2c616d0d0727013)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d2c616d0d0727013)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d2c616d0d0727013)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d2c616d0d0727013)]
    #[bench::space_run(args = (8usize), setup = setup_native_d2c616d0d0727013)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d2c616d0d0727013)]
    #[bench::alternating(args = (10usize), setup = setup_native_d2c616d0d0727013)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d2c616d0d0727013)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d2c616d0d0727013)]
    fn native_d2c616d0d0727013(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d2c616d0d0727013"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d2c616d0d0727013(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D2C616D0D0727013,
        GROUP_NAME,
        "count_rust_program_success_d2c616d0d0727013"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d2c616d0d0727013)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d2c616d0d0727013)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d2c616d0d0727013)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d2c616d0d0727013)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d2c616d0d0727013)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d2c616d0d0727013)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d2c616d0d0727013)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d2c616d0d0727013)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d2c616d0d0727013)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d2c616d0d0727013)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d2c616d0d0727013)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d2c616d0d0727013)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d2c616d0d0727013)]
    fn reference_d2c616d0d0727013(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d2c616d0d0727013"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dbbdaf0aef0089c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DBBDAF0AEF0089C4,
        GROUP_NAME,
        "count_rust_next_dist_compiled_mjs_dbbdaf0aef0089c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dbbdaf0aef0089c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dbbdaf0aef0089c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dbbdaf0aef0089c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dbbdaf0aef0089c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dbbdaf0aef0089c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dbbdaf0aef0089c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dbbdaf0aef0089c4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dbbdaf0aef0089c4)]
    #[bench::space_run(args = (8usize), setup = setup_native_dbbdaf0aef0089c4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dbbdaf0aef0089c4)]
    #[bench::alternating(args = (10usize), setup = setup_native_dbbdaf0aef0089c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dbbdaf0aef0089c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dbbdaf0aef0089c4)]
    fn native_dbbdaf0aef0089c4(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dbbdaf0aef0089c4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dbbdaf0aef0089c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DBBDAF0AEF0089C4,
        GROUP_NAME,
        "count_rust_next_dist_compiled_mjs_dbbdaf0aef0089c4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dbbdaf0aef0089c4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dbbdaf0aef0089c4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dbbdaf0aef0089c4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dbbdaf0aef0089c4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dbbdaf0aef0089c4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dbbdaf0aef0089c4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dbbdaf0aef0089c4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dbbdaf0aef0089c4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dbbdaf0aef0089c4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dbbdaf0aef0089c4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dbbdaf0aef0089c4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dbbdaf0aef0089c4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dbbdaf0aef0089c4)]
    fn reference_dbbdaf0aef0089c4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dbbdaf0aef0089c4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e35aeef199abe913(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E35AEEF199ABE913,
        GROUP_NAME,
        "count_rust_next_dist_compiled_c_e35aeef199abe913"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e35aeef199abe913)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e35aeef199abe913)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e35aeef199abe913)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e35aeef199abe913)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e35aeef199abe913)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e35aeef199abe913)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e35aeef199abe913)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e35aeef199abe913)]
    #[bench::space_run(args = (8usize), setup = setup_native_e35aeef199abe913)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e35aeef199abe913)]
    #[bench::alternating(args = (10usize), setup = setup_native_e35aeef199abe913)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e35aeef199abe913)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e35aeef199abe913)]
    fn native_e35aeef199abe913(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e35aeef199abe913"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e35aeef199abe913(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E35AEEF199ABE913,
        GROUP_NAME,
        "count_rust_next_dist_compiled_c_e35aeef199abe913"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e35aeef199abe913)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e35aeef199abe913)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e35aeef199abe913)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e35aeef199abe913)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e35aeef199abe913)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e35aeef199abe913)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e35aeef199abe913)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e35aeef199abe913)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e35aeef199abe913)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e35aeef199abe913)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e35aeef199abe913)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e35aeef199abe913)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e35aeef199abe913)]
    fn reference_e35aeef199abe913(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e35aeef199abe913"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2cb2f67b18d8866c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2CB2F67B18D8866C,
        GROUP_NAME,
        "count_rust_total_output_lines_d_2cb2f67b18d8866c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2cb2f67b18d8866c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2cb2f67b18d8866c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2cb2f67b18d8866c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2cb2f67b18d8866c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2cb2f67b18d8866c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2cb2f67b18d8866c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2cb2f67b18d8866c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2cb2f67b18d8866c)]
    #[bench::space_run(args = (8usize), setup = setup_native_2cb2f67b18d8866c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2cb2f67b18d8866c)]
    #[bench::alternating(args = (10usize), setup = setup_native_2cb2f67b18d8866c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2cb2f67b18d8866c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2cb2f67b18d8866c)]
    fn native_2cb2f67b18d8866c(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2cb2f67b18d8866c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2cb2f67b18d8866c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2CB2F67B18D8866C,
        GROUP_NAME,
        "count_rust_total_output_lines_d_2cb2f67b18d8866c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2cb2f67b18d8866c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2cb2f67b18d8866c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2cb2f67b18d8866c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2cb2f67b18d8866c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2cb2f67b18d8866c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2cb2f67b18d8866c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2cb2f67b18d8866c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2cb2f67b18d8866c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2cb2f67b18d8866c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2cb2f67b18d8866c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2cb2f67b18d8866c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2cb2f67b18d8866c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2cb2f67b18d8866c)]
    fn reference_2cb2f67b18d8866c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2cb2f67b18d8866c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3c8b50fd2c296267(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3C8B50FD2C296267,
        GROUP_NAME,
        "count_rust_libpython3_d_m_u_3c8b50fd2c296267"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3c8b50fd2c296267)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3c8b50fd2c296267)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3c8b50fd2c296267)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3c8b50fd2c296267)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3c8b50fd2c296267)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3c8b50fd2c296267)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3c8b50fd2c296267)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3c8b50fd2c296267)]
    #[bench::space_run(args = (8usize), setup = setup_native_3c8b50fd2c296267)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3c8b50fd2c296267)]
    #[bench::alternating(args = (10usize), setup = setup_native_3c8b50fd2c296267)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3c8b50fd2c296267)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3c8b50fd2c296267)]
    fn native_3c8b50fd2c296267(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3c8b50fd2c296267"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3c8b50fd2c296267(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3C8B50FD2C296267,
        GROUP_NAME,
        "count_rust_libpython3_d_m_u_3c8b50fd2c296267"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3c8b50fd2c296267)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3c8b50fd2c296267)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3c8b50fd2c296267)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3c8b50fd2c296267)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3c8b50fd2c296267)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3c8b50fd2c296267)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3c8b50fd2c296267)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3c8b50fd2c296267)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3c8b50fd2c296267)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3c8b50fd2c296267)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3c8b50fd2c296267)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3c8b50fd2c296267)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3c8b50fd2c296267)]
    fn reference_3c8b50fd2c296267(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3c8b50fd2c296267"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6cc99c12ddf4a9ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6CC99C12DDF4A9CA,
        GROUP_NAME,
        "count_rust_android_d_p_arch_6cc99c12ddf4a9ca"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6cc99c12ddf4a9ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6cc99c12ddf4a9ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6cc99c12ddf4a9ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6cc99c12ddf4a9ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6cc99c12ddf4a9ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6cc99c12ddf4a9ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6cc99c12ddf4a9ca)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6cc99c12ddf4a9ca)]
    #[bench::space_run(args = (8usize), setup = setup_native_6cc99c12ddf4a9ca)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6cc99c12ddf4a9ca)]
    #[bench::alternating(args = (10usize), setup = setup_native_6cc99c12ddf4a9ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6cc99c12ddf4a9ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6cc99c12ddf4a9ca)]
    fn native_6cc99c12ddf4a9ca(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6cc99c12ddf4a9ca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6cc99c12ddf4a9ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6CC99C12DDF4A9CA,
        GROUP_NAME,
        "count_rust_android_d_p_arch_6cc99c12ddf4a9ca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6cc99c12ddf4a9ca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6cc99c12ddf4a9ca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6cc99c12ddf4a9ca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6cc99c12ddf4a9ca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6cc99c12ddf4a9ca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6cc99c12ddf4a9ca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6cc99c12ddf4a9ca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6cc99c12ddf4a9ca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6cc99c12ddf4a9ca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6cc99c12ddf4a9ca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6cc99c12ddf4a9ca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6cc99c12ddf4a9ca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6cc99c12ddf4a9ca)]
    fn reference_6cc99c12ddf4a9ca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6cc99c12ddf4a9ca"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f9050366828b9be2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F9050366828B9BE2,
        GROUP_NAME,
        "count_rust_sw_d_d_f9050366828b9be2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f9050366828b9be2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f9050366828b9be2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f9050366828b9be2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f9050366828b9be2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f9050366828b9be2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f9050366828b9be2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f9050366828b9be2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f9050366828b9be2)]
    #[bench::space_run(args = (8usize), setup = setup_native_f9050366828b9be2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f9050366828b9be2)]
    #[bench::alternating(args = (10usize), setup = setup_native_f9050366828b9be2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f9050366828b9be2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f9050366828b9be2)]
    fn native_f9050366828b9be2(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f9050366828b9be2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f9050366828b9be2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F9050366828B9BE2,
        GROUP_NAME,
        "count_rust_sw_d_d_f9050366828b9be2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f9050366828b9be2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f9050366828b9be2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f9050366828b9be2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f9050366828b9be2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f9050366828b9be2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f9050366828b9be2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f9050366828b9be2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f9050366828b9be2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f9050366828b9be2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f9050366828b9be2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f9050366828b9be2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f9050366828b9be2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f9050366828b9be2)]
    fn reference_f9050366828b9be2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f9050366828b9be2"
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
                criterion::BenchmarkId::new(NATIVE_2E6861405BE20D5A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2e6861405be20d5a(regime);
                    bencher.iter(|| native_2e6861405be20d5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2E6861405BE20D5A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2e6861405be20d5a(regime);
                    bencher.iter(|| reference_2e6861405be20d5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E9D66B2868EFA53B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e9d66b2868efa53b(regime);
                    bencher.iter(|| native_e9d66b2868efa53b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9D66B2868EFA53B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9d66b2868efa53b(regime);
                    bencher.iter(|| reference_e9d66b2868efa53b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_18D52F3E612033E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_18d52f3e612033e9(regime);
                    bencher.iter(|| native_18d52f3e612033e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_18D52F3E612033E9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_18d52f3e612033e9(regime);
                    bencher.iter(|| reference_18d52f3e612033e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BDE0D2EB70DF9C9E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bde0d2eb70df9c9e(regime);
                    bencher.iter(|| native_bde0d2eb70df9c9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BDE0D2EB70DF9C9E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bde0d2eb70df9c9e(regime);
                    bencher.iter(|| reference_bde0d2eb70df9c9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_97D26731BC47BEE5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_97d26731bc47bee5(regime);
                    bencher.iter(|| native_97d26731bc47bee5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_97D26731BC47BEE5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_97d26731bc47bee5(regime);
                    bencher.iter(|| reference_97d26731bc47bee5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D79BE40819F9777E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d79be40819f9777e(regime);
                    bencher.iter(|| native_d79be40819f9777e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D79BE40819F9777E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d79be40819f9777e(regime);
                    bencher.iter(|| reference_d79be40819f9777e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_76343442490F45EF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_76343442490f45ef(regime);
                    bencher.iter(|| native_76343442490f45ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_76343442490F45EF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_76343442490f45ef(regime);
                    bencher.iter(|| reference_76343442490f45ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BF0F47381403DC00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bf0f47381403dc00(regime);
                    bencher.iter(|| native_bf0f47381403dc00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BF0F47381403DC00.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bf0f47381403dc00(regime);
                    bencher.iter(|| reference_bf0f47381403dc00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_50F0EBC532AFD779.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_50f0ebc532afd779(regime);
                    bencher.iter(|| native_50f0ebc532afd779(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_50F0EBC532AFD779.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_50f0ebc532afd779(regime);
                    bencher.iter(|| reference_50f0ebc532afd779(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BAF5309045DF5059.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_baf5309045df5059(regime);
                    bencher.iter(|| native_baf5309045df5059(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BAF5309045DF5059.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_baf5309045df5059(regime);
                    bencher.iter(|| reference_baf5309045df5059(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_65793FDDF8DA082B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_65793fddf8da082b(regime);
                    bencher.iter(|| native_65793fddf8da082b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_65793FDDF8DA082B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_65793fddf8da082b(regime);
                    bencher.iter(|| reference_65793fddf8da082b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_46192DD766E29DE1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_46192dd766e29de1(regime);
                    bencher.iter(|| native_46192dd766e29de1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_46192DD766E29DE1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_46192dd766e29de1(regime);
                    bencher.iter(|| reference_46192dd766e29de1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E71500741C3188D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e71500741c3188d5(regime);
                    bencher.iter(|| native_e71500741c3188d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E71500741C3188D5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e71500741c3188d5(regime);
                    bencher.iter(|| reference_e71500741c3188d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FA58AC741D24C114.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fa58ac741d24c114(regime);
                    bencher.iter(|| native_fa58ac741d24c114(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA58AC741D24C114.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa58ac741d24c114(regime);
                    bencher.iter(|| reference_fa58ac741d24c114(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5655564B9FF7A64F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5655564b9ff7a64f(regime);
                    bencher.iter(|| native_5655564b9ff7a64f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5655564B9FF7A64F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5655564b9ff7a64f(regime);
                    bencher.iter(|| reference_5655564b9ff7a64f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7F6AF39B6C1385DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7f6af39b6c1385de(regime);
                    bencher.iter(|| native_7f6af39b6c1385de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7F6AF39B6C1385DE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7f6af39b6c1385de(regime);
                    bencher.iter(|| reference_7f6af39b6c1385de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_52848E3C63EECCC1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_52848e3c63eeccc1(regime);
                    bencher.iter(|| native_52848e3c63eeccc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_52848E3C63EECCC1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_52848e3c63eeccc1(regime);
                    bencher.iter(|| reference_52848e3c63eeccc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8549957B9D6C452C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8549957b9d6c452c(regime);
                    bencher.iter(|| native_8549957b9d6c452c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8549957B9D6C452C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8549957b9d6c452c(regime);
                    bencher.iter(|| reference_8549957b9d6c452c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6E9969D7EA86A469.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6e9969d7ea86a469(regime);
                    bencher.iter(|| native_6e9969d7ea86a469(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6E9969D7EA86A469.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6e9969d7ea86a469(regime);
                    bencher.iter(|| reference_6e9969d7ea86a469(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_89DABCCE14CC7D57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_89dabcce14cc7d57(regime);
                    bencher.iter(|| native_89dabcce14cc7d57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_89DABCCE14CC7D57.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_89dabcce14cc7d57(regime);
                    bencher.iter(|| reference_89dabcce14cc7d57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DD1E25B5F86AFDFF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dd1e25b5f86afdff(regime);
                    bencher.iter(|| native_dd1e25b5f86afdff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DD1E25B5F86AFDFF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dd1e25b5f86afdff(regime);
                    bencher.iter(|| reference_dd1e25b5f86afdff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F2C27B02E6803D50.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f2c27b02e6803d50(regime);
                    bencher.iter(|| native_f2c27b02e6803d50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F2C27B02E6803D50.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f2c27b02e6803d50(regime);
                    bencher.iter(|| reference_f2c27b02e6803d50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0FDAF032C5483281.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0fdaf032c5483281(regime);
                    bencher.iter(|| native_0fdaf032c5483281(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0FDAF032C5483281.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0fdaf032c5483281(regime);
                    bencher.iter(|| reference_0fdaf032c5483281(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9AC442073D925E30.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9ac442073d925e30(regime);
                    bencher.iter(|| native_9ac442073d925e30(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9AC442073D925E30.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9ac442073d925e30(regime);
                    bencher.iter(|| reference_9ac442073d925e30(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3FA99F477A2B18D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3fa99f477a2b18d2(regime);
                    bencher.iter(|| native_3fa99f477a2b18d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3FA99F477A2B18D2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3fa99f477a2b18d2(regime);
                    bencher.iter(|| reference_3fa99f477a2b18d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D2C616D0D0727013.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d2c616d0d0727013(regime);
                    bencher.iter(|| native_d2c616d0d0727013(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D2C616D0D0727013.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d2c616d0d0727013(regime);
                    bencher.iter(|| reference_d2c616d0d0727013(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DBBDAF0AEF0089C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dbbdaf0aef0089c4(regime);
                    bencher.iter(|| native_dbbdaf0aef0089c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DBBDAF0AEF0089C4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dbbdaf0aef0089c4(regime);
                    bencher.iter(|| reference_dbbdaf0aef0089c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E35AEEF199ABE913.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e35aeef199abe913(regime);
                    bencher.iter(|| native_e35aeef199abe913(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E35AEEF199ABE913.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e35aeef199abe913(regime);
                    bencher.iter(|| reference_e35aeef199abe913(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2CB2F67B18D8866C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2cb2f67b18d8866c(regime);
                    bencher.iter(|| native_2cb2f67b18d8866c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2CB2F67B18D8866C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2cb2f67b18d8866c(regime);
                    bencher.iter(|| reference_2cb2f67b18d8866c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3C8B50FD2C296267.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3c8b50fd2c296267(regime);
                    bencher.iter(|| native_3c8b50fd2c296267(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3C8B50FD2C296267.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3c8b50fd2c296267(regime);
                    bencher.iter(|| reference_3c8b50fd2c296267(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6CC99C12DDF4A9CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6cc99c12ddf4a9ca(regime);
                    bencher.iter(|| native_6cc99c12ddf4a9ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6CC99C12DDF4A9CA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6cc99c12ddf4a9ca(regime);
                    bencher.iter(|| reference_6cc99c12ddf4a9ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F9050366828B9BE2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f9050366828b9be2(regime);
                    bencher.iter(|| native_f9050366828b9be2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F9050366828B9BE2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f9050366828b9be2(regime);
                    bencher.iter(|| reference_f9050366828b9be2(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_2E6861405BE20D5A , REFERENCE_2E6861405BE20D5A , NATIVE_E9D66B2868EFA53B , REFERENCE_E9D66B2868EFA53B , NATIVE_18D52F3E612033E9 , REFERENCE_18D52F3E612033E9 , NATIVE_BDE0D2EB70DF9C9E , REFERENCE_BDE0D2EB70DF9C9E , NATIVE_97D26731BC47BEE5 , REFERENCE_97D26731BC47BEE5 , NATIVE_D79BE40819F9777E , REFERENCE_D79BE40819F9777E , NATIVE_76343442490F45EF , REFERENCE_76343442490F45EF , NATIVE_BF0F47381403DC00 , REFERENCE_BF0F47381403DC00 , NATIVE_50F0EBC532AFD779 , REFERENCE_50F0EBC532AFD779 , NATIVE_BAF5309045DF5059 , REFERENCE_BAF5309045DF5059 , NATIVE_65793FDDF8DA082B , REFERENCE_65793FDDF8DA082B , NATIVE_46192DD766E29DE1 , REFERENCE_46192DD766E29DE1 , NATIVE_E71500741C3188D5 , REFERENCE_E71500741C3188D5 , NATIVE_FA58AC741D24C114 , REFERENCE_FA58AC741D24C114 , NATIVE_5655564B9FF7A64F , REFERENCE_5655564B9FF7A64F , NATIVE_7F6AF39B6C1385DE , REFERENCE_7F6AF39B6C1385DE , NATIVE_52848E3C63EECCC1 , REFERENCE_52848E3C63EECCC1 , NATIVE_8549957B9D6C452C , REFERENCE_8549957B9D6C452C , NATIVE_6E9969D7EA86A469 , REFERENCE_6E9969D7EA86A469 , NATIVE_89DABCCE14CC7D57 , REFERENCE_89DABCCE14CC7D57 , NATIVE_DD1E25B5F86AFDFF , REFERENCE_DD1E25B5F86AFDFF , NATIVE_F2C27B02E6803D50 , REFERENCE_F2C27B02E6803D50 , NATIVE_0FDAF032C5483281 , REFERENCE_0FDAF032C5483281 , NATIVE_9AC442073D925E30 , REFERENCE_9AC442073D925E30 , NATIVE_3FA99F477A2B18D2 , REFERENCE_3FA99F477A2B18D2 , NATIVE_D2C616D0D0727013 , REFERENCE_D2C616D0D0727013 , NATIVE_DBBDAF0AEF0089C4 , REFERENCE_DBBDAF0AEF0089C4 , NATIVE_E35AEEF199ABE913 , REFERENCE_E35AEEF199ABE913 , NATIVE_2CB2F67B18D8866C , REFERENCE_2CB2F67B18D8866C , NATIVE_3C8B50FD2C296267 , REFERENCE_3C8B50FD2C296267 , NATIVE_6CC99C12DDF4A9CA , REFERENCE_6CC99C12DDF4A9CA , NATIVE_F9050366828B9BE2 , REFERENCE_F9050366828B9BE2] , } , } ,);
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
