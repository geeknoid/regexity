//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_repeat_unicode_004";
regexity::regex!(
    Native0,
    "Workspace Crates \\((\\d+) Active Crates\\)",
    dialect = Rust
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native1, "\\$(\\d+)\\$", dialect = Rust);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native2, "-\\*-(.+)-\\*-", dialect = Rust);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "\"type\":\"([^\"]+)\"", dialect = Rust);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "\\\\s\\[(\\d+)\\]", dialect = Rust);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "\"yandex_release_path\":\"([^\"]+)\"",
    dialect = Rust
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "\"Version\":\"([\\da-zA-Z\\-\\.]+)\"",
    dialect = Rust
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "\\[success\\] Total time: (\\d+) s",
    dialect = Rust
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "Killed (\\S+) due to memory pressure for ",
    dialect = Rust
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "\\$\\{ENV:([^}]+)\\}", dialect = Rust);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Native10, "\\$\\{([\\w\\d_]+)\\}", dialect = Rust);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Native11, "selecttab\\(([^()]+)\\)", dialect = Rust);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "(?m)version: \"(?P<version>[^\"]+)\"",
    dialect = Rust
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "scroll\\(([^()]+)\\)", dialect = Rust);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "Failed to remove contents in a temporary directory '([^']+)'",
    dialect = Rust
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Native15, "\\$\\{([^{}]+)\\}", dialect = Rust);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Native16,
    "\\[info\\] Compiling (\\d+) Scala source",
    dialect = Rust
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Native17,
    "Workspace Inventory \\((\\d+) Crates\\)",
    dialect = Rust
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Native18, "\", line (\\d+), in", dialect = Rust);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Native19, "\"thumbnail\":\"([^\"]+)\"", dialect = Rust);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Native20,
    "ModuleNotFoundError: No module named '([^']+)'",
    dialect = Rust
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Native21, "\"id\":\"(\\d+)\"", dialect = Rust);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Native22, ":(\\d+)-(?:\\d+)", dialect = Rust);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "\"([^\"]+)\"\\s+\"([^\"]+)\"\\s*\\(\\s*",
    dialect = Rust
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Native24, "- \\[([^\\]]+)\\]\\(#[^)]+\\)", dialect = Rust);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Native25, "\\[`([^`\\]]+)`\\]:\\s*(\\S+)", dialect = Rust);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Native26, "\\((\\d+), ?(\\d+)\\)", dialect = Rust);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Native27, "\\[(\\d+), ?(\\d+)]", dialect = Rust);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Native28, "Run completed in (\\d+) seconds?", dialect = Rust);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Native29, "```([\\s\\S]*?)```", dialect = Rust);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Native30, "\\{\\{(.*?)\\}\\}", dialect = Rust);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Native31, "<Reel>([\\s\\S]*?)</Reel>", dialect = Rust);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 14849usize,
        id: "1c2b58e4df3ed3db",
        pattern: "Workspace Crates \\((\\d+) Active Crates\\)",
        engine: "Rust regex",
        url: "https://github.com/tfufuz1/memfuse/blob/92f5eedf115701cde2816eb2d4636010fa815e17/xtask/src/main.rs#L758",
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
        index: 14487usize,
        id: "28333b9605209b6f",
        pattern: "\\$(\\d+)\\$",
        engine: "Rust regex",
        url: "https://github.com/cube-js/cube/blob/f00645aabe4a605a218b0e67250567b531dae026/rust/cubesql/cubesql/src/compile/engine/df/wrapper.rs#L193",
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
        index: 3373usize,
        id: "2e26dae9feb1334f",
        pattern: "-\\*-(.+)-\\*-",
        engine: "Rust regex",
        url: "https://github.com/Wilfred/difftastic/blob/ae8c26ba16c1cd42899c4ebec0cd9cdbc8b5a5eb/src/parse/guess_language.rs#L526",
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
        index: 14638usize,
        id: "31cda7257c4fee3b",
        pattern: "\"type\":\"([^\"]+)\"",
        engine: "Rust regex",
        url: "https://github.com/twofolp/tucus-playes/blob/4229fa7b53a7f648418adc5487c7344326345de6/src-tauri/src/lib.rs#L3266",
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
        index: 14860usize,
        id: "41e66d58ae3597fa",
        pattern: "\\\\s\\[(\\d+)\\]",
        engine: "Rust regex",
        url: "https://github.com/giveptr/anylang/blob/400229154dda3ceb11a9aa34814d811b0e8722c2/src-tauri/src/engine/wolf_rpg/script.rs#L57",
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
        index: 14642usize,
        id: "4ae838cfa5865300",
        pattern: "\"yandex_release_path\":\"([^\"]+)\"",
        engine: "Rust regex",
        url: "https://github.com/twofolp/tucus-playes/blob/4229fa7b53a7f648418adc5487c7344326345de6/src-tauri/src/lib.rs#L3271",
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
        index: 14216usize,
        id: "4f8906bf1c1e7d70",
        pattern: "\"Version\":\"([\\da-zA-Z\\-\\.]+)\"",
        engine: "Rust regex",
        url: "https://github.com/tauri-apps/tauri/blob/dd6befda925845fc74ca595d6d42de6c49580dd8/crates/tauri-cli/src/helpers/npm.rs#L240",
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
        index: 14209usize,
        id: "53bc353dbaf0058a",
        pattern: "\\[success\\] Total time: (\\d+) s",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/scala/sbt_cmd.rs#L40",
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
        index: 4921usize,
        id: "7bd3b97e3fe3d787",
        pattern: "Killed (\\S+) due to memory pressure for ",
        engine: "Rust regex",
        url: "https://github.com/facebook/buck2/blob/6200659522f23add84a9cd842e6689ba7556caca/app/buck2_client_ctx/src/subscribers/oom.rs#L34",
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
        index: 14325usize,
        id: "827238e20e09c609",
        pattern: "\\$\\{ENV:([^}]+)\\}",
        engine: "Rust regex",
        url: "https://github.com/slothflowlabs/duckle/blob/2394e00faec1de791ba159abb25a35e3cba8e6b6/crates/duckle-runner/src/main.rs#L665",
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
        index: 6308usize,
        id: "8e9a46bb7d261123",
        pattern: "\\$\\{([\\w\\d_]+)\\}",
        engine: "Rust regex",
        url: "https://github.com/sharkdp/bat/blob/b671e53c2cd0177beb357cf6cb997ee4215c7155/build/syntax_mapping.rs#L108",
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
        index: 13726usize,
        id: "906f9cb9085337c2",
        pattern: "selecttab\\(([^()]+)\\)",
        engine: "Rust regex",
        url: "https://github.com/raphamorim/rio/blob/9f03e682abac2bd17504bed0973dd1801310d3c4/frontends/rioterm/src/bindings/mod.rs#L281",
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
        index: 1700usize,
        id: "94b42a6cc047e929",
        pattern: "(?m)version: \"(?P<version>[^\"]+)\"",
        engine: "Rust regex",
        url: "https://github.com/starship/starship/blob/0b48f454da65c147b360c3d7357d16412d00df4c/src/modules/package.rs#L219",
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
        index: 13722usize,
        id: "99160b4994300d2a",
        pattern: "scroll\\(([^()]+)\\)",
        engine: "Rust regex",
        url: "https://github.com/raphamorim/rio/blob/9f03e682abac2bd17504bed0973dd1801310d3c4/frontends/rioterm/src/bindings/mod.rs#L314",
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
        index: 4838usize,
        id: "ad13f35ad716d2be",
        pattern: "Failed to remove contents in a temporary directory '([^']+)'",
        engine: "Rust regex",
        url: "https://github.com/PyO3/maturin/blob/479658ad9bce22c6e4955b2e47182111c166e37c/src/develop/mod.rs#L281",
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
        index: 14212usize,
        id: "bb22395d5c5ea863",
        pattern: "\\$\\{([^{}]+)\\}",
        engine: "Rust regex",
        url: "https://github.com/openai/codex/blob/6478a751fde8884b2fdc76486fe23175a8e795d4/codex-rs/hooks/src/engine/mcp_runner.rs#L124",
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
        index: 14208usize,
        id: "c162468cddf77384",
        pattern: "\\[info\\] Compiling (\\d+) Scala source",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/scala/sbt_cmd.rs#L36",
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
        index: 14848usize,
        id: "c38453150a32290d",
        pattern: "Workspace Inventory \\((\\d+) Crates\\)",
        engine: "Rust regex",
        url: "https://github.com/tfufuz1/memfuse/blob/92f5eedf115701cde2816eb2d4636010fa815e17/xtask/src/main.rs#L733",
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
        index: 14185usize,
        id: "c452c566b8a9563c",
        pattern: "\", line (\\d+), in",
        engine: "Rust regex",
        url: "https://github.com/warpdotdev/warp/blob/066ec71b736fc3755e29f58f733deadbdac3d1af/crates/warp_util/src/path.rs#L60",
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
        index: 14640usize,
        id: "cab2e0b5579411e9",
        pattern: "\"thumbnail\":\"([^\"]+)\"",
        engine: "Rust regex",
        url: "https://github.com/twofolp/tucus-playes/blob/4229fa7b53a7f648418adc5487c7344326345de6/src-tauri/src/lib.rs#L3268",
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
        index: 14839usize,
        id: "dcd39f1768d333e9",
        pattern: "ModuleNotFoundError: No module named '([^']+)'",
        engine: "Rust regex",
        url: "https://github.com/knap-ai/knapsack_desktop/blob/56ce54e45ab0011dfa45474876abdcd1b61b0b90/src/src-tauri/src/clawd/browser.rs#L4311",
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
        index: 14637usize,
        id: "ecf62cc025028948",
        pattern: "\"id\":\"(\\d+)\"",
        engine: "Rust regex",
        url: "https://github.com/twofolp/tucus-playes/blob/4229fa7b53a7f648418adc5487c7344326345de6/src-tauri/src/lib.rs#L3265",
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
        index: 14182usize,
        id: "f73efee483d70b7f",
        pattern: ":(\\d+)-(?:\\d+)",
        engine: "Rust regex",
        url: "https://github.com/warpdotdev/warp/blob/066ec71b736fc3755e29f58f733deadbdac3d1af/crates/warp_util/src/path.rs#L56",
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
        index: 14367usize,
        id: "e198757cf146faeb",
        pattern: "\"([^\"]+)\"\\s+\"([^\"]+)\"\\s*\\(\\s*",
        engine: "Rust regex",
        url: "https://github.com/deanyou/virtuoso-cli/blob/d259fbfc3296210e4b94111269149eb420e720f8/src/spectre/parsers.rs#L806",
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
        index: 3291usize,
        id: "d032df4809316137",
        pattern: "- \\[([^\\]]+)\\]\\(#[^)]+\\)",
        engine: "Rust regex",
        url: "https://github.com/medialab/xan/blob/60a89e5e2644400dec0f227f0d75ef3962ef92ed/src/cmd/help.rs#L604",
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
        index: 14607usize,
        id: "b1dce37f2a7b8056",
        pattern: "\\[`([^`\\]]+)`\\]:\\s*(\\S+)",
        engine: "Rust regex",
        url: "https://github.com/microsoft/ox-tools/blob/95089c509ae50e028cb16406b07809f084150a42/crates/cargo-aprz-lib/src/facts/docs/calc_metrics.rs#L28",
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
        index: 14186usize,
        id: "05146d53b1adc577",
        pattern: "\\((\\d+), ?(\\d+)\\)",
        engine: "Rust regex",
        url: "https://github.com/warpdotdev/warp/blob/066ec71b736fc3755e29f58f733deadbdac3d1af/crates/warp_util/src/path.rs#L61",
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
        index: 14183usize,
        id: "55e0c4b7b89db692",
        pattern: "\\[(\\d+), ?(\\d+)]",
        engine: "Rust regex",
        url: "https://github.com/warpdotdev/warp/blob/066ec71b736fc3755e29f58f733deadbdac3d1af/crates/warp_util/src/path.rs#L58",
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
        index: 14207usize,
        id: "9dc4114347800ab0",
        pattern: "Run completed in (\\d+) seconds?",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/scala/sbt_cmd.rs#L32",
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
        index: 13039usize,
        id: "2898de6eac7608c7",
        pattern: "```([\\s\\S]*?)```",
        engine: "Rust regex",
        url: "https://github.com/facebook/buck2/blob/6200659522f23add84a9cd842e6689ba7556caca/starlark-rust/starlark/src/docs/markdown.rs#L388",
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
        index: 8501usize,
        id: "2e809f6fc7093137",
        pattern: "\\{\\{(.*?)\\}\\}",
        engine: "Rust regex",
        url: "https://github.com/raphamorim/rio/blob/9f03e682abac2bd17504bed0973dd1801310d3c4/frontends/rioterm/src/context/title.rs#L93",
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
        index: 14659usize,
        id: "4e9e139bd1569f56",
        pattern: "<Reel>([\\s\\S]*?)</Reel>",
        engine: "Rust regex",
        url: "https://github.com/PostPerfection/dcpdoctor/blob/175b71cc99861b9da45b38454734f4316d66a93e/rust/crates/dcpdoctor-core/src/validators.rs#L374",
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
    fn setup_native_1c2b58e4df3ed3db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1C2B58E4DF3ED3DB,
        GROUP_NAME,
        "count_rust_workspace_crates_d_active_1c2b58e4df3ed3db"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1c2b58e4df3ed3db)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1c2b58e4df3ed3db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1c2b58e4df3ed3db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1c2b58e4df3ed3db)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1c2b58e4df3ed3db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1c2b58e4df3ed3db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1c2b58e4df3ed3db)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1c2b58e4df3ed3db)]
    #[bench::space_run(args = (8usize), setup = setup_native_1c2b58e4df3ed3db)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1c2b58e4df3ed3db)]
    #[bench::alternating(args = (10usize), setup = setup_native_1c2b58e4df3ed3db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1c2b58e4df3ed3db)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1c2b58e4df3ed3db)]
    fn native_1c2b58e4df3ed3db(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1c2b58e4df3ed3db"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1c2b58e4df3ed3db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1C2B58E4DF3ED3DB,
        GROUP_NAME,
        "count_rust_workspace_crates_d_active_1c2b58e4df3ed3db"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1c2b58e4df3ed3db)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1c2b58e4df3ed3db)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1c2b58e4df3ed3db)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1c2b58e4df3ed3db)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1c2b58e4df3ed3db)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1c2b58e4df3ed3db)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1c2b58e4df3ed3db)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1c2b58e4df3ed3db)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1c2b58e4df3ed3db)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1c2b58e4df3ed3db)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1c2b58e4df3ed3db)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1c2b58e4df3ed3db)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1c2b58e4df3ed3db)]
    fn reference_1c2b58e4df3ed3db(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1c2b58e4df3ed3db"
        );
        std::hint::black_box(result)
    }
    fn setup_native_28333b9605209b6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_28333B9605209B6F, GROUP_NAME, "count_rust_d_28333b9605209b6f")]
    #[bench::empty(args = (0usize), setup = setup_native_28333b9605209b6f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_28333b9605209b6f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_28333b9605209b6f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_28333b9605209b6f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_28333b9605209b6f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_28333b9605209b6f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_28333b9605209b6f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_28333b9605209b6f)]
    #[bench::space_run(args = (8usize), setup = setup_native_28333b9605209b6f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_28333b9605209b6f)]
    #[bench::alternating(args = (10usize), setup = setup_native_28333b9605209b6f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_28333b9605209b6f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_28333b9605209b6f)]
    fn native_28333b9605209b6f(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_28333b9605209b6f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_28333b9605209b6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_28333B9605209B6F,
        GROUP_NAME,
        "count_rust_d_28333b9605209b6f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_28333b9605209b6f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_28333b9605209b6f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_28333b9605209b6f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_28333b9605209b6f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_28333b9605209b6f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_28333b9605209b6f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_28333b9605209b6f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_28333b9605209b6f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_28333b9605209b6f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_28333b9605209b6f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_28333b9605209b6f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_28333b9605209b6f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_28333b9605209b6f)]
    fn reference_28333b9605209b6f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_28333b9605209b6f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2e26dae9feb1334f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2E26DAE9FEB1334F,
        GROUP_NAME,
        "count_rust_pattern_2e26dae9feb1334f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2e26dae9feb1334f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2e26dae9feb1334f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2e26dae9feb1334f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2e26dae9feb1334f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2e26dae9feb1334f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2e26dae9feb1334f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2e26dae9feb1334f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2e26dae9feb1334f)]
    #[bench::space_run(args = (8usize), setup = setup_native_2e26dae9feb1334f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2e26dae9feb1334f)]
    #[bench::alternating(args = (10usize), setup = setup_native_2e26dae9feb1334f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2e26dae9feb1334f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2e26dae9feb1334f)]
    fn native_2e26dae9feb1334f(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2e26dae9feb1334f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2e26dae9feb1334f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2E26DAE9FEB1334F,
        GROUP_NAME,
        "count_rust_pattern_2e26dae9feb1334f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2e26dae9feb1334f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2e26dae9feb1334f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2e26dae9feb1334f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2e26dae9feb1334f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2e26dae9feb1334f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2e26dae9feb1334f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2e26dae9feb1334f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2e26dae9feb1334f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2e26dae9feb1334f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2e26dae9feb1334f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2e26dae9feb1334f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2e26dae9feb1334f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2e26dae9feb1334f)]
    fn reference_2e26dae9feb1334f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2e26dae9feb1334f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_31cda7257c4fee3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_31CDA7257C4FEE3B,
        GROUP_NAME,
        "count_rust_type_31cda7257c4fee3b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_31cda7257c4fee3b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_31cda7257c4fee3b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_31cda7257c4fee3b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_31cda7257c4fee3b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_31cda7257c4fee3b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_31cda7257c4fee3b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_31cda7257c4fee3b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_31cda7257c4fee3b)]
    #[bench::space_run(args = (8usize), setup = setup_native_31cda7257c4fee3b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_31cda7257c4fee3b)]
    #[bench::alternating(args = (10usize), setup = setup_native_31cda7257c4fee3b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_31cda7257c4fee3b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_31cda7257c4fee3b)]
    fn native_31cda7257c4fee3b(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_31cda7257c4fee3b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_31cda7257c4fee3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_31CDA7257C4FEE3B,
        GROUP_NAME,
        "count_rust_type_31cda7257c4fee3b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_31cda7257c4fee3b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_31cda7257c4fee3b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_31cda7257c4fee3b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_31cda7257c4fee3b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_31cda7257c4fee3b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_31cda7257c4fee3b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_31cda7257c4fee3b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_31cda7257c4fee3b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_31cda7257c4fee3b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_31cda7257c4fee3b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_31cda7257c4fee3b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_31cda7257c4fee3b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_31cda7257c4fee3b)]
    fn reference_31cda7257c4fee3b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_31cda7257c4fee3b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_41e66d58ae3597fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_41E66D58AE3597FA, GROUP_NAME, "count_rust_s_d_41e66d58ae3597fa")]
    #[bench::empty(args = (0usize), setup = setup_native_41e66d58ae3597fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_41e66d58ae3597fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_41e66d58ae3597fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_41e66d58ae3597fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_41e66d58ae3597fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_41e66d58ae3597fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_41e66d58ae3597fa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_41e66d58ae3597fa)]
    #[bench::space_run(args = (8usize), setup = setup_native_41e66d58ae3597fa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_41e66d58ae3597fa)]
    #[bench::alternating(args = (10usize), setup = setup_native_41e66d58ae3597fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_41e66d58ae3597fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_41e66d58ae3597fa)]
    fn native_41e66d58ae3597fa(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_41e66d58ae3597fa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_41e66d58ae3597fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_41E66D58AE3597FA,
        GROUP_NAME,
        "count_rust_s_d_41e66d58ae3597fa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_41e66d58ae3597fa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_41e66d58ae3597fa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_41e66d58ae3597fa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_41e66d58ae3597fa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_41e66d58ae3597fa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_41e66d58ae3597fa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_41e66d58ae3597fa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_41e66d58ae3597fa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_41e66d58ae3597fa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_41e66d58ae3597fa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_41e66d58ae3597fa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_41e66d58ae3597fa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_41e66d58ae3597fa)]
    fn reference_41e66d58ae3597fa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_41e66d58ae3597fa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4ae838cfa5865300(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4AE838CFA5865300,
        GROUP_NAME,
        "count_rust_yandex_release_path_4ae838cfa5865300"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4ae838cfa5865300)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4ae838cfa5865300)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4ae838cfa5865300)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4ae838cfa5865300)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4ae838cfa5865300)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4ae838cfa5865300)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4ae838cfa5865300)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4ae838cfa5865300)]
    #[bench::space_run(args = (8usize), setup = setup_native_4ae838cfa5865300)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4ae838cfa5865300)]
    #[bench::alternating(args = (10usize), setup = setup_native_4ae838cfa5865300)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4ae838cfa5865300)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4ae838cfa5865300)]
    fn native_4ae838cfa5865300(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4ae838cfa5865300"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4ae838cfa5865300(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4AE838CFA5865300,
        GROUP_NAME,
        "count_rust_yandex_release_path_4ae838cfa5865300"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4ae838cfa5865300)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4ae838cfa5865300)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4ae838cfa5865300)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4ae838cfa5865300)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4ae838cfa5865300)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4ae838cfa5865300)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4ae838cfa5865300)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4ae838cfa5865300)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4ae838cfa5865300)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4ae838cfa5865300)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4ae838cfa5865300)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4ae838cfa5865300)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4ae838cfa5865300)]
    fn reference_4ae838cfa5865300(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4ae838cfa5865300"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4f8906bf1c1e7d70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4F8906BF1C1E7D70,
        GROUP_NAME,
        "count_rust_version_da_za_z_4f8906bf1c1e7d70"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4f8906bf1c1e7d70)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4f8906bf1c1e7d70)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4f8906bf1c1e7d70)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4f8906bf1c1e7d70)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4f8906bf1c1e7d70)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4f8906bf1c1e7d70)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4f8906bf1c1e7d70)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4f8906bf1c1e7d70)]
    #[bench::space_run(args = (8usize), setup = setup_native_4f8906bf1c1e7d70)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4f8906bf1c1e7d70)]
    #[bench::alternating(args = (10usize), setup = setup_native_4f8906bf1c1e7d70)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4f8906bf1c1e7d70)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4f8906bf1c1e7d70)]
    fn native_4f8906bf1c1e7d70(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4f8906bf1c1e7d70"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4f8906bf1c1e7d70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4F8906BF1C1E7D70,
        GROUP_NAME,
        "count_rust_version_da_za_z_4f8906bf1c1e7d70"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4f8906bf1c1e7d70)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4f8906bf1c1e7d70)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4f8906bf1c1e7d70)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4f8906bf1c1e7d70)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4f8906bf1c1e7d70)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4f8906bf1c1e7d70)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4f8906bf1c1e7d70)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4f8906bf1c1e7d70)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4f8906bf1c1e7d70)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4f8906bf1c1e7d70)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4f8906bf1c1e7d70)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4f8906bf1c1e7d70)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4f8906bf1c1e7d70)]
    fn reference_4f8906bf1c1e7d70(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4f8906bf1c1e7d70"
        );
        std::hint::black_box(result)
    }
    fn setup_native_53bc353dbaf0058a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_53BC353DBAF0058A,
        GROUP_NAME,
        "count_rust_success_total_time_d_53bc353dbaf0058a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_53bc353dbaf0058a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_53bc353dbaf0058a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_53bc353dbaf0058a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_53bc353dbaf0058a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_53bc353dbaf0058a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_53bc353dbaf0058a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_53bc353dbaf0058a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_53bc353dbaf0058a)]
    #[bench::space_run(args = (8usize), setup = setup_native_53bc353dbaf0058a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_53bc353dbaf0058a)]
    #[bench::alternating(args = (10usize), setup = setup_native_53bc353dbaf0058a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_53bc353dbaf0058a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_53bc353dbaf0058a)]
    fn native_53bc353dbaf0058a(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_53bc353dbaf0058a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_53bc353dbaf0058a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_53BC353DBAF0058A,
        GROUP_NAME,
        "count_rust_success_total_time_d_53bc353dbaf0058a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_53bc353dbaf0058a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_53bc353dbaf0058a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_53bc353dbaf0058a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_53bc353dbaf0058a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_53bc353dbaf0058a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_53bc353dbaf0058a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_53bc353dbaf0058a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_53bc353dbaf0058a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_53bc353dbaf0058a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_53bc353dbaf0058a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_53bc353dbaf0058a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_53bc353dbaf0058a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_53bc353dbaf0058a)]
    fn reference_53bc353dbaf0058a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_53bc353dbaf0058a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7bd3b97e3fe3d787(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7BD3B97E3FE3D787,
        GROUP_NAME,
        "count_rust_killed_s_due_to_7bd3b97e3fe3d787"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7bd3b97e3fe3d787)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7bd3b97e3fe3d787)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7bd3b97e3fe3d787)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7bd3b97e3fe3d787)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7bd3b97e3fe3d787)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7bd3b97e3fe3d787)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7bd3b97e3fe3d787)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7bd3b97e3fe3d787)]
    #[bench::space_run(args = (8usize), setup = setup_native_7bd3b97e3fe3d787)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7bd3b97e3fe3d787)]
    #[bench::alternating(args = (10usize), setup = setup_native_7bd3b97e3fe3d787)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7bd3b97e3fe3d787)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7bd3b97e3fe3d787)]
    fn native_7bd3b97e3fe3d787(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7bd3b97e3fe3d787"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7bd3b97e3fe3d787(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7BD3B97E3FE3D787,
        GROUP_NAME,
        "count_rust_killed_s_due_to_7bd3b97e3fe3d787"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7bd3b97e3fe3d787)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7bd3b97e3fe3d787)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7bd3b97e3fe3d787)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7bd3b97e3fe3d787)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7bd3b97e3fe3d787)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7bd3b97e3fe3d787)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7bd3b97e3fe3d787)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7bd3b97e3fe3d787)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7bd3b97e3fe3d787)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7bd3b97e3fe3d787)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7bd3b97e3fe3d787)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7bd3b97e3fe3d787)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7bd3b97e3fe3d787)]
    fn reference_7bd3b97e3fe3d787(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7bd3b97e3fe3d787"
        );
        std::hint::black_box(result)
    }
    fn setup_native_827238e20e09c609(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_827238E20E09C609, GROUP_NAME, "count_rust_env_827238e20e09c609")]
    #[bench::empty(args = (0usize), setup = setup_native_827238e20e09c609)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_827238e20e09c609)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_827238e20e09c609)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_827238e20e09c609)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_827238e20e09c609)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_827238e20e09c609)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_827238e20e09c609)]
    #[bench::zero_run(args = (7usize), setup = setup_native_827238e20e09c609)]
    #[bench::space_run(args = (8usize), setup = setup_native_827238e20e09c609)]
    #[bench::newline_run(args = (9usize), setup = setup_native_827238e20e09c609)]
    #[bench::alternating(args = (10usize), setup = setup_native_827238e20e09c609)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_827238e20e09c609)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_827238e20e09c609)]
    fn native_827238e20e09c609(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_827238e20e09c609"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_827238e20e09c609(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_827238E20E09C609,
        GROUP_NAME,
        "count_rust_env_827238e20e09c609"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_827238e20e09c609)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_827238e20e09c609)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_827238e20e09c609)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_827238e20e09c609)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_827238e20e09c609)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_827238e20e09c609)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_827238e20e09c609)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_827238e20e09c609)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_827238e20e09c609)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_827238e20e09c609)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_827238e20e09c609)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_827238e20e09c609)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_827238e20e09c609)]
    fn reference_827238e20e09c609(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_827238e20e09c609"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8e9a46bb7d261123(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_8E9A46BB7D261123, GROUP_NAME, "count_rust_w_d_8e9a46bb7d261123")]
    #[bench::empty(args = (0usize), setup = setup_native_8e9a46bb7d261123)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8e9a46bb7d261123)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8e9a46bb7d261123)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8e9a46bb7d261123)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8e9a46bb7d261123)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8e9a46bb7d261123)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8e9a46bb7d261123)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8e9a46bb7d261123)]
    #[bench::space_run(args = (8usize), setup = setup_native_8e9a46bb7d261123)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8e9a46bb7d261123)]
    #[bench::alternating(args = (10usize), setup = setup_native_8e9a46bb7d261123)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8e9a46bb7d261123)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8e9a46bb7d261123)]
    fn native_8e9a46bb7d261123(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8e9a46bb7d261123"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8e9a46bb7d261123(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8E9A46BB7D261123,
        GROUP_NAME,
        "count_rust_w_d_8e9a46bb7d261123"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8e9a46bb7d261123)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8e9a46bb7d261123)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8e9a46bb7d261123)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8e9a46bb7d261123)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8e9a46bb7d261123)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8e9a46bb7d261123)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8e9a46bb7d261123)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8e9a46bb7d261123)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8e9a46bb7d261123)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8e9a46bb7d261123)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8e9a46bb7d261123)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8e9a46bb7d261123)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8e9a46bb7d261123)]
    fn reference_8e9a46bb7d261123(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8e9a46bb7d261123"
        );
        std::hint::black_box(result)
    }
    fn setup_native_906f9cb9085337c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_906F9CB9085337C2,
        GROUP_NAME,
        "count_rust_selecttab_906f9cb9085337c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_906f9cb9085337c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_906f9cb9085337c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_906f9cb9085337c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_906f9cb9085337c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_906f9cb9085337c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_906f9cb9085337c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_906f9cb9085337c2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_906f9cb9085337c2)]
    #[bench::space_run(args = (8usize), setup = setup_native_906f9cb9085337c2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_906f9cb9085337c2)]
    #[bench::alternating(args = (10usize), setup = setup_native_906f9cb9085337c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_906f9cb9085337c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_906f9cb9085337c2)]
    fn native_906f9cb9085337c2(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_906f9cb9085337c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_906f9cb9085337c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_906F9CB9085337C2,
        GROUP_NAME,
        "count_rust_selecttab_906f9cb9085337c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_906f9cb9085337c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_906f9cb9085337c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_906f9cb9085337c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_906f9cb9085337c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_906f9cb9085337c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_906f9cb9085337c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_906f9cb9085337c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_906f9cb9085337c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_906f9cb9085337c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_906f9cb9085337c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_906f9cb9085337c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_906f9cb9085337c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_906f9cb9085337c2)]
    fn reference_906f9cb9085337c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_906f9cb9085337c2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_94b42a6cc047e929(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_94B42A6CC047E929,
        GROUP_NAME,
        "count_rust_m_version_p_version_94b42a6cc047e929"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_94b42a6cc047e929)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_94b42a6cc047e929)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_94b42a6cc047e929)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_94b42a6cc047e929)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_94b42a6cc047e929)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_94b42a6cc047e929)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_94b42a6cc047e929)]
    #[bench::zero_run(args = (7usize), setup = setup_native_94b42a6cc047e929)]
    #[bench::space_run(args = (8usize), setup = setup_native_94b42a6cc047e929)]
    #[bench::newline_run(args = (9usize), setup = setup_native_94b42a6cc047e929)]
    #[bench::alternating(args = (10usize), setup = setup_native_94b42a6cc047e929)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_94b42a6cc047e929)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_94b42a6cc047e929)]
    fn native_94b42a6cc047e929(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_94b42a6cc047e929"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_94b42a6cc047e929(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_94B42A6CC047E929,
        GROUP_NAME,
        "count_rust_m_version_p_version_94b42a6cc047e929"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_94b42a6cc047e929)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_94b42a6cc047e929)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_94b42a6cc047e929)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_94b42a6cc047e929)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_94b42a6cc047e929)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_94b42a6cc047e929)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_94b42a6cc047e929)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_94b42a6cc047e929)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_94b42a6cc047e929)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_94b42a6cc047e929)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_94b42a6cc047e929)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_94b42a6cc047e929)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_94b42a6cc047e929)]
    fn reference_94b42a6cc047e929(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_94b42a6cc047e929"
        );
        std::hint::black_box(result)
    }
    fn setup_native_99160b4994300d2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_99160B4994300D2A,
        GROUP_NAME,
        "count_rust_scroll_99160b4994300d2a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_99160b4994300d2a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_99160b4994300d2a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_99160b4994300d2a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_99160b4994300d2a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_99160b4994300d2a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_99160b4994300d2a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_99160b4994300d2a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_99160b4994300d2a)]
    #[bench::space_run(args = (8usize), setup = setup_native_99160b4994300d2a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_99160b4994300d2a)]
    #[bench::alternating(args = (10usize), setup = setup_native_99160b4994300d2a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_99160b4994300d2a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_99160b4994300d2a)]
    fn native_99160b4994300d2a(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_99160b4994300d2a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_99160b4994300d2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_99160B4994300D2A,
        GROUP_NAME,
        "count_rust_scroll_99160b4994300d2a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_99160b4994300d2a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_99160b4994300d2a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_99160b4994300d2a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_99160b4994300d2a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_99160b4994300d2a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_99160b4994300d2a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_99160b4994300d2a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_99160b4994300d2a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_99160b4994300d2a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_99160b4994300d2a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_99160b4994300d2a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_99160b4994300d2a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_99160b4994300d2a)]
    fn reference_99160b4994300d2a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_99160b4994300d2a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ad13f35ad716d2be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AD13F35AD716D2BE,
        GROUP_NAME,
        "count_rust_failed_to_remove_contents_ad13f35ad716d2be"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ad13f35ad716d2be)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ad13f35ad716d2be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ad13f35ad716d2be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ad13f35ad716d2be)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ad13f35ad716d2be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ad13f35ad716d2be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ad13f35ad716d2be)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ad13f35ad716d2be)]
    #[bench::space_run(args = (8usize), setup = setup_native_ad13f35ad716d2be)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ad13f35ad716d2be)]
    #[bench::alternating(args = (10usize), setup = setup_native_ad13f35ad716d2be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ad13f35ad716d2be)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ad13f35ad716d2be)]
    fn native_ad13f35ad716d2be(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ad13f35ad716d2be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad13f35ad716d2be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD13F35AD716D2BE,
        GROUP_NAME,
        "count_rust_failed_to_remove_contents_ad13f35ad716d2be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad13f35ad716d2be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad13f35ad716d2be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad13f35ad716d2be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad13f35ad716d2be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad13f35ad716d2be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad13f35ad716d2be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad13f35ad716d2be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad13f35ad716d2be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad13f35ad716d2be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad13f35ad716d2be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad13f35ad716d2be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad13f35ad716d2be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad13f35ad716d2be)]
    fn reference_ad13f35ad716d2be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad13f35ad716d2be"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bb22395d5c5ea863(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BB22395D5C5EA863,
        GROUP_NAME,
        "count_rust_pattern_bb22395d5c5ea863"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bb22395d5c5ea863)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bb22395d5c5ea863)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bb22395d5c5ea863)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bb22395d5c5ea863)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bb22395d5c5ea863)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bb22395d5c5ea863)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bb22395d5c5ea863)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bb22395d5c5ea863)]
    #[bench::space_run(args = (8usize), setup = setup_native_bb22395d5c5ea863)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bb22395d5c5ea863)]
    #[bench::alternating(args = (10usize), setup = setup_native_bb22395d5c5ea863)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bb22395d5c5ea863)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bb22395d5c5ea863)]
    fn native_bb22395d5c5ea863(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bb22395d5c5ea863"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bb22395d5c5ea863(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BB22395D5C5EA863,
        GROUP_NAME,
        "count_rust_pattern_bb22395d5c5ea863"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bb22395d5c5ea863)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bb22395d5c5ea863)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bb22395d5c5ea863)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bb22395d5c5ea863)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bb22395d5c5ea863)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bb22395d5c5ea863)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bb22395d5c5ea863)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bb22395d5c5ea863)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bb22395d5c5ea863)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bb22395d5c5ea863)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bb22395d5c5ea863)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bb22395d5c5ea863)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bb22395d5c5ea863)]
    fn reference_bb22395d5c5ea863(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bb22395d5c5ea863"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c162468cddf77384(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C162468CDDF77384,
        GROUP_NAME,
        "count_rust_info_compiling_d_scala_c162468cddf77384"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c162468cddf77384)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c162468cddf77384)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c162468cddf77384)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c162468cddf77384)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c162468cddf77384)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c162468cddf77384)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c162468cddf77384)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c162468cddf77384)]
    #[bench::space_run(args = (8usize), setup = setup_native_c162468cddf77384)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c162468cddf77384)]
    #[bench::alternating(args = (10usize), setup = setup_native_c162468cddf77384)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c162468cddf77384)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c162468cddf77384)]
    fn native_c162468cddf77384(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c162468cddf77384"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c162468cddf77384(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C162468CDDF77384,
        GROUP_NAME,
        "count_rust_info_compiling_d_scala_c162468cddf77384"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c162468cddf77384)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c162468cddf77384)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c162468cddf77384)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c162468cddf77384)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c162468cddf77384)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c162468cddf77384)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c162468cddf77384)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c162468cddf77384)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c162468cddf77384)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c162468cddf77384)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c162468cddf77384)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c162468cddf77384)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c162468cddf77384)]
    fn reference_c162468cddf77384(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c162468cddf77384"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c38453150a32290d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C38453150A32290D,
        GROUP_NAME,
        "count_rust_workspace_inventory_d_crates_c38453150a32290d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c38453150a32290d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c38453150a32290d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c38453150a32290d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c38453150a32290d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c38453150a32290d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c38453150a32290d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c38453150a32290d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c38453150a32290d)]
    #[bench::space_run(args = (8usize), setup = setup_native_c38453150a32290d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c38453150a32290d)]
    #[bench::alternating(args = (10usize), setup = setup_native_c38453150a32290d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c38453150a32290d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c38453150a32290d)]
    fn native_c38453150a32290d(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c38453150a32290d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c38453150a32290d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C38453150A32290D,
        GROUP_NAME,
        "count_rust_workspace_inventory_d_crates_c38453150a32290d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c38453150a32290d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c38453150a32290d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c38453150a32290d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c38453150a32290d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c38453150a32290d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c38453150a32290d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c38453150a32290d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c38453150a32290d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c38453150a32290d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c38453150a32290d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c38453150a32290d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c38453150a32290d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c38453150a32290d)]
    fn reference_c38453150a32290d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c38453150a32290d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c452c566b8a9563c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C452C566B8A9563C,
        GROUP_NAME,
        "count_rust_line_d_in_c452c566b8a9563c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c452c566b8a9563c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c452c566b8a9563c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c452c566b8a9563c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c452c566b8a9563c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c452c566b8a9563c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c452c566b8a9563c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c452c566b8a9563c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c452c566b8a9563c)]
    #[bench::space_run(args = (8usize), setup = setup_native_c452c566b8a9563c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c452c566b8a9563c)]
    #[bench::alternating(args = (10usize), setup = setup_native_c452c566b8a9563c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c452c566b8a9563c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c452c566b8a9563c)]
    fn native_c452c566b8a9563c(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c452c566b8a9563c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c452c566b8a9563c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C452C566B8A9563C,
        GROUP_NAME,
        "count_rust_line_d_in_c452c566b8a9563c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c452c566b8a9563c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c452c566b8a9563c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c452c566b8a9563c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c452c566b8a9563c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c452c566b8a9563c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c452c566b8a9563c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c452c566b8a9563c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c452c566b8a9563c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c452c566b8a9563c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c452c566b8a9563c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c452c566b8a9563c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c452c566b8a9563c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c452c566b8a9563c)]
    fn reference_c452c566b8a9563c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c452c566b8a9563c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cab2e0b5579411e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CAB2E0B5579411E9,
        GROUP_NAME,
        "count_rust_thumbnail_cab2e0b5579411e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cab2e0b5579411e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cab2e0b5579411e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cab2e0b5579411e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cab2e0b5579411e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cab2e0b5579411e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cab2e0b5579411e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cab2e0b5579411e9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cab2e0b5579411e9)]
    #[bench::space_run(args = (8usize), setup = setup_native_cab2e0b5579411e9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cab2e0b5579411e9)]
    #[bench::alternating(args = (10usize), setup = setup_native_cab2e0b5579411e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cab2e0b5579411e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cab2e0b5579411e9)]
    fn native_cab2e0b5579411e9(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cab2e0b5579411e9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cab2e0b5579411e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CAB2E0B5579411E9,
        GROUP_NAME,
        "count_rust_thumbnail_cab2e0b5579411e9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cab2e0b5579411e9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cab2e0b5579411e9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cab2e0b5579411e9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cab2e0b5579411e9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cab2e0b5579411e9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cab2e0b5579411e9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cab2e0b5579411e9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cab2e0b5579411e9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cab2e0b5579411e9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cab2e0b5579411e9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cab2e0b5579411e9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cab2e0b5579411e9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cab2e0b5579411e9)]
    fn reference_cab2e0b5579411e9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cab2e0b5579411e9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dcd39f1768d333e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DCD39F1768D333E9,
        GROUP_NAME,
        "count_rust_modulenotfounderror_no_modul_dcd39f1768d333e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dcd39f1768d333e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dcd39f1768d333e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dcd39f1768d333e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dcd39f1768d333e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dcd39f1768d333e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dcd39f1768d333e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dcd39f1768d333e9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dcd39f1768d333e9)]
    #[bench::space_run(args = (8usize), setup = setup_native_dcd39f1768d333e9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dcd39f1768d333e9)]
    #[bench::alternating(args = (10usize), setup = setup_native_dcd39f1768d333e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dcd39f1768d333e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dcd39f1768d333e9)]
    fn native_dcd39f1768d333e9(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dcd39f1768d333e9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dcd39f1768d333e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DCD39F1768D333E9,
        GROUP_NAME,
        "count_rust_modulenotfounderror_no_modul_dcd39f1768d333e9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dcd39f1768d333e9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dcd39f1768d333e9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dcd39f1768d333e9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dcd39f1768d333e9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dcd39f1768d333e9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dcd39f1768d333e9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dcd39f1768d333e9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dcd39f1768d333e9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dcd39f1768d333e9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dcd39f1768d333e9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dcd39f1768d333e9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dcd39f1768d333e9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dcd39f1768d333e9)]
    fn reference_dcd39f1768d333e9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dcd39f1768d333e9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ecf62cc025028948(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ECF62CC025028948,
        GROUP_NAME,
        "count_rust_id_d_ecf62cc025028948"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ecf62cc025028948)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ecf62cc025028948)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ecf62cc025028948)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ecf62cc025028948)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ecf62cc025028948)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ecf62cc025028948)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ecf62cc025028948)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ecf62cc025028948)]
    #[bench::space_run(args = (8usize), setup = setup_native_ecf62cc025028948)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ecf62cc025028948)]
    #[bench::alternating(args = (10usize), setup = setup_native_ecf62cc025028948)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ecf62cc025028948)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ecf62cc025028948)]
    fn native_ecf62cc025028948(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ecf62cc025028948"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ecf62cc025028948(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ECF62CC025028948,
        GROUP_NAME,
        "count_rust_id_d_ecf62cc025028948"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ecf62cc025028948)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ecf62cc025028948)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ecf62cc025028948)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ecf62cc025028948)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ecf62cc025028948)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ecf62cc025028948)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ecf62cc025028948)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ecf62cc025028948)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ecf62cc025028948)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ecf62cc025028948)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ecf62cc025028948)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ecf62cc025028948)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ecf62cc025028948)]
    fn reference_ecf62cc025028948(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ecf62cc025028948"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f73efee483d70b7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_F73EFEE483D70B7F, GROUP_NAME, "count_rust_d_d_f73efee483d70b7f")]
    #[bench::empty(args = (0usize), setup = setup_native_f73efee483d70b7f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f73efee483d70b7f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f73efee483d70b7f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f73efee483d70b7f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f73efee483d70b7f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f73efee483d70b7f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f73efee483d70b7f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f73efee483d70b7f)]
    #[bench::space_run(args = (8usize), setup = setup_native_f73efee483d70b7f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f73efee483d70b7f)]
    #[bench::alternating(args = (10usize), setup = setup_native_f73efee483d70b7f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f73efee483d70b7f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f73efee483d70b7f)]
    fn native_f73efee483d70b7f(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f73efee483d70b7f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f73efee483d70b7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F73EFEE483D70B7F,
        GROUP_NAME,
        "count_rust_d_d_f73efee483d70b7f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f73efee483d70b7f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f73efee483d70b7f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f73efee483d70b7f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f73efee483d70b7f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f73efee483d70b7f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f73efee483d70b7f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f73efee483d70b7f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f73efee483d70b7f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f73efee483d70b7f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f73efee483d70b7f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f73efee483d70b7f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f73efee483d70b7f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f73efee483d70b7f)]
    fn reference_f73efee483d70b7f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f73efee483d70b7f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e198757cf146faeb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E198757CF146FAEB,
        GROUP_NAME,
        "count_rust_s_s_s_e198757cf146faeb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e198757cf146faeb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e198757cf146faeb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e198757cf146faeb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e198757cf146faeb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e198757cf146faeb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e198757cf146faeb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e198757cf146faeb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e198757cf146faeb)]
    #[bench::space_run(args = (8usize), setup = setup_native_e198757cf146faeb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e198757cf146faeb)]
    #[bench::alternating(args = (10usize), setup = setup_native_e198757cf146faeb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e198757cf146faeb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e198757cf146faeb)]
    fn native_e198757cf146faeb(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e198757cf146faeb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e198757cf146faeb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E198757CF146FAEB,
        GROUP_NAME,
        "count_rust_s_s_s_e198757cf146faeb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e198757cf146faeb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e198757cf146faeb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e198757cf146faeb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e198757cf146faeb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e198757cf146faeb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e198757cf146faeb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e198757cf146faeb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e198757cf146faeb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e198757cf146faeb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e198757cf146faeb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e198757cf146faeb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e198757cf146faeb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e198757cf146faeb)]
    fn reference_e198757cf146faeb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e198757cf146faeb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d032df4809316137(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D032DF4809316137,
        GROUP_NAME,
        "count_rust_pattern_d032df4809316137"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d032df4809316137)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d032df4809316137)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d032df4809316137)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d032df4809316137)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d032df4809316137)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d032df4809316137)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d032df4809316137)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d032df4809316137)]
    #[bench::space_run(args = (8usize), setup = setup_native_d032df4809316137)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d032df4809316137)]
    #[bench::alternating(args = (10usize), setup = setup_native_d032df4809316137)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d032df4809316137)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d032df4809316137)]
    fn native_d032df4809316137(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d032df4809316137"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d032df4809316137(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D032DF4809316137,
        GROUP_NAME,
        "count_rust_pattern_d032df4809316137"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d032df4809316137)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d032df4809316137)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d032df4809316137)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d032df4809316137)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d032df4809316137)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d032df4809316137)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d032df4809316137)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d032df4809316137)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d032df4809316137)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d032df4809316137)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d032df4809316137)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d032df4809316137)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d032df4809316137)]
    fn reference_d032df4809316137(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d032df4809316137"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b1dce37f2a7b8056(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_B1DCE37F2A7B8056, GROUP_NAME, "count_rust_s_s_b1dce37f2a7b8056")]
    #[bench::empty(args = (0usize), setup = setup_native_b1dce37f2a7b8056)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b1dce37f2a7b8056)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b1dce37f2a7b8056)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b1dce37f2a7b8056)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b1dce37f2a7b8056)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b1dce37f2a7b8056)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b1dce37f2a7b8056)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b1dce37f2a7b8056)]
    #[bench::space_run(args = (8usize), setup = setup_native_b1dce37f2a7b8056)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b1dce37f2a7b8056)]
    #[bench::alternating(args = (10usize), setup = setup_native_b1dce37f2a7b8056)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b1dce37f2a7b8056)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b1dce37f2a7b8056)]
    fn native_b1dce37f2a7b8056(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b1dce37f2a7b8056"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b1dce37f2a7b8056(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B1DCE37F2A7B8056,
        GROUP_NAME,
        "count_rust_s_s_b1dce37f2a7b8056"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b1dce37f2a7b8056)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b1dce37f2a7b8056)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b1dce37f2a7b8056)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b1dce37f2a7b8056)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b1dce37f2a7b8056)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b1dce37f2a7b8056)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b1dce37f2a7b8056)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b1dce37f2a7b8056)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b1dce37f2a7b8056)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b1dce37f2a7b8056)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b1dce37f2a7b8056)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b1dce37f2a7b8056)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b1dce37f2a7b8056)]
    fn reference_b1dce37f2a7b8056(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b1dce37f2a7b8056"
        );
        std::hint::black_box(result)
    }
    fn setup_native_05146d53b1adc577(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_05146D53B1ADC577, GROUP_NAME, "count_rust_d_d_05146d53b1adc577")]
    #[bench::empty(args = (0usize), setup = setup_native_05146d53b1adc577)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_05146d53b1adc577)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_05146d53b1adc577)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_05146d53b1adc577)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_05146d53b1adc577)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_05146d53b1adc577)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_05146d53b1adc577)]
    #[bench::zero_run(args = (7usize), setup = setup_native_05146d53b1adc577)]
    #[bench::space_run(args = (8usize), setup = setup_native_05146d53b1adc577)]
    #[bench::newline_run(args = (9usize), setup = setup_native_05146d53b1adc577)]
    #[bench::alternating(args = (10usize), setup = setup_native_05146d53b1adc577)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_05146d53b1adc577)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_05146d53b1adc577)]
    fn native_05146d53b1adc577(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_05146d53b1adc577"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_05146d53b1adc577(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_05146D53B1ADC577,
        GROUP_NAME,
        "count_rust_d_d_05146d53b1adc577"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_05146d53b1adc577)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_05146d53b1adc577)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_05146d53b1adc577)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_05146d53b1adc577)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_05146d53b1adc577)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_05146d53b1adc577)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_05146d53b1adc577)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_05146d53b1adc577)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_05146d53b1adc577)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_05146d53b1adc577)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_05146d53b1adc577)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_05146d53b1adc577)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_05146d53b1adc577)]
    fn reference_05146d53b1adc577(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_05146d53b1adc577"
        );
        std::hint::black_box(result)
    }
    fn setup_native_55e0c4b7b89db692(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_55E0C4B7B89DB692, GROUP_NAME, "count_rust_d_d_55e0c4b7b89db692")]
    #[bench::empty(args = (0usize), setup = setup_native_55e0c4b7b89db692)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_55e0c4b7b89db692)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_55e0c4b7b89db692)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_55e0c4b7b89db692)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_55e0c4b7b89db692)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_55e0c4b7b89db692)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_55e0c4b7b89db692)]
    #[bench::zero_run(args = (7usize), setup = setup_native_55e0c4b7b89db692)]
    #[bench::space_run(args = (8usize), setup = setup_native_55e0c4b7b89db692)]
    #[bench::newline_run(args = (9usize), setup = setup_native_55e0c4b7b89db692)]
    #[bench::alternating(args = (10usize), setup = setup_native_55e0c4b7b89db692)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_55e0c4b7b89db692)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_55e0c4b7b89db692)]
    fn native_55e0c4b7b89db692(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_55e0c4b7b89db692"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_55e0c4b7b89db692(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_55E0C4B7B89DB692,
        GROUP_NAME,
        "count_rust_d_d_55e0c4b7b89db692"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_55e0c4b7b89db692)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_55e0c4b7b89db692)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_55e0c4b7b89db692)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_55e0c4b7b89db692)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_55e0c4b7b89db692)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_55e0c4b7b89db692)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_55e0c4b7b89db692)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_55e0c4b7b89db692)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_55e0c4b7b89db692)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_55e0c4b7b89db692)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_55e0c4b7b89db692)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_55e0c4b7b89db692)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_55e0c4b7b89db692)]
    fn reference_55e0c4b7b89db692(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_55e0c4b7b89db692"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9dc4114347800ab0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9DC4114347800AB0,
        GROUP_NAME,
        "count_rust_run_completed_in_d_9dc4114347800ab0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9dc4114347800ab0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9dc4114347800ab0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9dc4114347800ab0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9dc4114347800ab0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9dc4114347800ab0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9dc4114347800ab0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9dc4114347800ab0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9dc4114347800ab0)]
    #[bench::space_run(args = (8usize), setup = setup_native_9dc4114347800ab0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9dc4114347800ab0)]
    #[bench::alternating(args = (10usize), setup = setup_native_9dc4114347800ab0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9dc4114347800ab0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9dc4114347800ab0)]
    fn native_9dc4114347800ab0(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9dc4114347800ab0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9dc4114347800ab0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9DC4114347800AB0,
        GROUP_NAME,
        "count_rust_run_completed_in_d_9dc4114347800ab0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9dc4114347800ab0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9dc4114347800ab0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9dc4114347800ab0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9dc4114347800ab0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9dc4114347800ab0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9dc4114347800ab0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9dc4114347800ab0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9dc4114347800ab0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9dc4114347800ab0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9dc4114347800ab0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9dc4114347800ab0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9dc4114347800ab0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9dc4114347800ab0)]
    fn reference_9dc4114347800ab0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9dc4114347800ab0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2898de6eac7608c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_2898DE6EAC7608C7, GROUP_NAME, "count_rust_s_s_2898de6eac7608c7")]
    #[bench::empty(args = (0usize), setup = setup_native_2898de6eac7608c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2898de6eac7608c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2898de6eac7608c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2898de6eac7608c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2898de6eac7608c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2898de6eac7608c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2898de6eac7608c7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2898de6eac7608c7)]
    #[bench::space_run(args = (8usize), setup = setup_native_2898de6eac7608c7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2898de6eac7608c7)]
    #[bench::alternating(args = (10usize), setup = setup_native_2898de6eac7608c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2898de6eac7608c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2898de6eac7608c7)]
    fn native_2898de6eac7608c7(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2898de6eac7608c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2898de6eac7608c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2898DE6EAC7608C7,
        GROUP_NAME,
        "count_rust_s_s_2898de6eac7608c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2898de6eac7608c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2898de6eac7608c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2898de6eac7608c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2898de6eac7608c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2898de6eac7608c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2898de6eac7608c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2898de6eac7608c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2898de6eac7608c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2898de6eac7608c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2898de6eac7608c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2898de6eac7608c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2898de6eac7608c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2898de6eac7608c7)]
    fn reference_2898de6eac7608c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2898de6eac7608c7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2e809f6fc7093137(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2E809F6FC7093137,
        GROUP_NAME,
        "count_rust_pattern_2e809f6fc7093137"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2e809f6fc7093137)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2e809f6fc7093137)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2e809f6fc7093137)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2e809f6fc7093137)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2e809f6fc7093137)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2e809f6fc7093137)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2e809f6fc7093137)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2e809f6fc7093137)]
    #[bench::space_run(args = (8usize), setup = setup_native_2e809f6fc7093137)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2e809f6fc7093137)]
    #[bench::alternating(args = (10usize), setup = setup_native_2e809f6fc7093137)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2e809f6fc7093137)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2e809f6fc7093137)]
    fn native_2e809f6fc7093137(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2e809f6fc7093137"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2e809f6fc7093137(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2E809F6FC7093137,
        GROUP_NAME,
        "count_rust_pattern_2e809f6fc7093137"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2e809f6fc7093137)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2e809f6fc7093137)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2e809f6fc7093137)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2e809f6fc7093137)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2e809f6fc7093137)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2e809f6fc7093137)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2e809f6fc7093137)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2e809f6fc7093137)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2e809f6fc7093137)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2e809f6fc7093137)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2e809f6fc7093137)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2e809f6fc7093137)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2e809f6fc7093137)]
    fn reference_2e809f6fc7093137(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2e809f6fc7093137"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4e9e139bd1569f56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4E9E139BD1569F56,
        GROUP_NAME,
        "count_rust_reel_s_s_reel_4e9e139bd1569f56"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4e9e139bd1569f56)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4e9e139bd1569f56)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4e9e139bd1569f56)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4e9e139bd1569f56)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4e9e139bd1569f56)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4e9e139bd1569f56)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4e9e139bd1569f56)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4e9e139bd1569f56)]
    #[bench::space_run(args = (8usize), setup = setup_native_4e9e139bd1569f56)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4e9e139bd1569f56)]
    #[bench::alternating(args = (10usize), setup = setup_native_4e9e139bd1569f56)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4e9e139bd1569f56)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4e9e139bd1569f56)]
    fn native_4e9e139bd1569f56(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4e9e139bd1569f56"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4e9e139bd1569f56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4E9E139BD1569F56,
        GROUP_NAME,
        "count_rust_reel_s_s_reel_4e9e139bd1569f56"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4e9e139bd1569f56)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4e9e139bd1569f56)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4e9e139bd1569f56)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4e9e139bd1569f56)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4e9e139bd1569f56)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4e9e139bd1569f56)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4e9e139bd1569f56)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4e9e139bd1569f56)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4e9e139bd1569f56)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4e9e139bd1569f56)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4e9e139bd1569f56)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4e9e139bd1569f56)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4e9e139bd1569f56)]
    fn reference_4e9e139bd1569f56(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4e9e139bd1569f56"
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
                criterion::BenchmarkId::new(NATIVE_1C2B58E4DF3ED3DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1c2b58e4df3ed3db(regime);
                    bencher.iter(|| native_1c2b58e4df3ed3db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1C2B58E4DF3ED3DB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1c2b58e4df3ed3db(regime);
                    bencher.iter(|| reference_1c2b58e4df3ed3db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_28333B9605209B6F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_28333b9605209b6f(regime);
                    bencher.iter(|| native_28333b9605209b6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_28333B9605209B6F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_28333b9605209b6f(regime);
                    bencher.iter(|| reference_28333b9605209b6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2E26DAE9FEB1334F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2e26dae9feb1334f(regime);
                    bencher.iter(|| native_2e26dae9feb1334f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2E26DAE9FEB1334F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2e26dae9feb1334f(regime);
                    bencher.iter(|| reference_2e26dae9feb1334f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_31CDA7257C4FEE3B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_31cda7257c4fee3b(regime);
                    bencher.iter(|| native_31cda7257c4fee3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_31CDA7257C4FEE3B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_31cda7257c4fee3b(regime);
                    bencher.iter(|| reference_31cda7257c4fee3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_41E66D58AE3597FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_41e66d58ae3597fa(regime);
                    bencher.iter(|| native_41e66d58ae3597fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_41E66D58AE3597FA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_41e66d58ae3597fa(regime);
                    bencher.iter(|| reference_41e66d58ae3597fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4AE838CFA5865300.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4ae838cfa5865300(regime);
                    bencher.iter(|| native_4ae838cfa5865300(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4AE838CFA5865300.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4ae838cfa5865300(regime);
                    bencher.iter(|| reference_4ae838cfa5865300(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4F8906BF1C1E7D70.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4f8906bf1c1e7d70(regime);
                    bencher.iter(|| native_4f8906bf1c1e7d70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4F8906BF1C1E7D70.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4f8906bf1c1e7d70(regime);
                    bencher.iter(|| reference_4f8906bf1c1e7d70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_53BC353DBAF0058A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_53bc353dbaf0058a(regime);
                    bencher.iter(|| native_53bc353dbaf0058a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_53BC353DBAF0058A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_53bc353dbaf0058a(regime);
                    bencher.iter(|| reference_53bc353dbaf0058a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7BD3B97E3FE3D787.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7bd3b97e3fe3d787(regime);
                    bencher.iter(|| native_7bd3b97e3fe3d787(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7BD3B97E3FE3D787.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7bd3b97e3fe3d787(regime);
                    bencher.iter(|| reference_7bd3b97e3fe3d787(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_827238E20E09C609.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_827238e20e09c609(regime);
                    bencher.iter(|| native_827238e20e09c609(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_827238E20E09C609.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_827238e20e09c609(regime);
                    bencher.iter(|| reference_827238e20e09c609(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8E9A46BB7D261123.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8e9a46bb7d261123(regime);
                    bencher.iter(|| native_8e9a46bb7d261123(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8E9A46BB7D261123.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8e9a46bb7d261123(regime);
                    bencher.iter(|| reference_8e9a46bb7d261123(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_906F9CB9085337C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_906f9cb9085337c2(regime);
                    bencher.iter(|| native_906f9cb9085337c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_906F9CB9085337C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_906f9cb9085337c2(regime);
                    bencher.iter(|| reference_906f9cb9085337c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_94B42A6CC047E929.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_94b42a6cc047e929(regime);
                    bencher.iter(|| native_94b42a6cc047e929(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_94B42A6CC047E929.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_94b42a6cc047e929(regime);
                    bencher.iter(|| reference_94b42a6cc047e929(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_99160B4994300D2A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_99160b4994300d2a(regime);
                    bencher.iter(|| native_99160b4994300d2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_99160B4994300D2A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_99160b4994300d2a(regime);
                    bencher.iter(|| reference_99160b4994300d2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AD13F35AD716D2BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ad13f35ad716d2be(regime);
                    bencher.iter(|| native_ad13f35ad716d2be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD13F35AD716D2BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad13f35ad716d2be(regime);
                    bencher.iter(|| reference_ad13f35ad716d2be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BB22395D5C5EA863.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bb22395d5c5ea863(regime);
                    bencher.iter(|| native_bb22395d5c5ea863(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BB22395D5C5EA863.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bb22395d5c5ea863(regime);
                    bencher.iter(|| reference_bb22395d5c5ea863(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C162468CDDF77384.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c162468cddf77384(regime);
                    bencher.iter(|| native_c162468cddf77384(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C162468CDDF77384.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c162468cddf77384(regime);
                    bencher.iter(|| reference_c162468cddf77384(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C38453150A32290D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c38453150a32290d(regime);
                    bencher.iter(|| native_c38453150a32290d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C38453150A32290D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c38453150a32290d(regime);
                    bencher.iter(|| reference_c38453150a32290d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C452C566B8A9563C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c452c566b8a9563c(regime);
                    bencher.iter(|| native_c452c566b8a9563c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C452C566B8A9563C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c452c566b8a9563c(regime);
                    bencher.iter(|| reference_c452c566b8a9563c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CAB2E0B5579411E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cab2e0b5579411e9(regime);
                    bencher.iter(|| native_cab2e0b5579411e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CAB2E0B5579411E9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cab2e0b5579411e9(regime);
                    bencher.iter(|| reference_cab2e0b5579411e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DCD39F1768D333E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dcd39f1768d333e9(regime);
                    bencher.iter(|| native_dcd39f1768d333e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DCD39F1768D333E9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dcd39f1768d333e9(regime);
                    bencher.iter(|| reference_dcd39f1768d333e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ECF62CC025028948.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ecf62cc025028948(regime);
                    bencher.iter(|| native_ecf62cc025028948(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ECF62CC025028948.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ecf62cc025028948(regime);
                    bencher.iter(|| reference_ecf62cc025028948(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F73EFEE483D70B7F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f73efee483d70b7f(regime);
                    bencher.iter(|| native_f73efee483d70b7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F73EFEE483D70B7F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f73efee483d70b7f(regime);
                    bencher.iter(|| reference_f73efee483d70b7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E198757CF146FAEB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e198757cf146faeb(regime);
                    bencher.iter(|| native_e198757cf146faeb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E198757CF146FAEB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e198757cf146faeb(regime);
                    bencher.iter(|| reference_e198757cf146faeb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D032DF4809316137.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d032df4809316137(regime);
                    bencher.iter(|| native_d032df4809316137(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D032DF4809316137.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d032df4809316137(regime);
                    bencher.iter(|| reference_d032df4809316137(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B1DCE37F2A7B8056.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b1dce37f2a7b8056(regime);
                    bencher.iter(|| native_b1dce37f2a7b8056(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B1DCE37F2A7B8056.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b1dce37f2a7b8056(regime);
                    bencher.iter(|| reference_b1dce37f2a7b8056(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_05146D53B1ADC577.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_05146d53b1adc577(regime);
                    bencher.iter(|| native_05146d53b1adc577(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_05146D53B1ADC577.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_05146d53b1adc577(regime);
                    bencher.iter(|| reference_05146d53b1adc577(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_55E0C4B7B89DB692.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_55e0c4b7b89db692(regime);
                    bencher.iter(|| native_55e0c4b7b89db692(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_55E0C4B7B89DB692.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_55e0c4b7b89db692(regime);
                    bencher.iter(|| reference_55e0c4b7b89db692(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9DC4114347800AB0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9dc4114347800ab0(regime);
                    bencher.iter(|| native_9dc4114347800ab0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9DC4114347800AB0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9dc4114347800ab0(regime);
                    bencher.iter(|| reference_9dc4114347800ab0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2898DE6EAC7608C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2898de6eac7608c7(regime);
                    bencher.iter(|| native_2898de6eac7608c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2898DE6EAC7608C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2898de6eac7608c7(regime);
                    bencher.iter(|| reference_2898de6eac7608c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2E809F6FC7093137.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2e809f6fc7093137(regime);
                    bencher.iter(|| native_2e809f6fc7093137(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2E809F6FC7093137.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2e809f6fc7093137(regime);
                    bencher.iter(|| reference_2e809f6fc7093137(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4E9E139BD1569F56.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4e9e139bd1569f56(regime);
                    bencher.iter(|| native_4e9e139bd1569f56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4E9E139BD1569F56.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4e9e139bd1569f56(regime);
                    bencher.iter(|| reference_4e9e139bd1569f56(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_1C2B58E4DF3ED3DB , REFERENCE_1C2B58E4DF3ED3DB , NATIVE_28333B9605209B6F , REFERENCE_28333B9605209B6F , NATIVE_2E26DAE9FEB1334F , REFERENCE_2E26DAE9FEB1334F , NATIVE_31CDA7257C4FEE3B , REFERENCE_31CDA7257C4FEE3B , NATIVE_41E66D58AE3597FA , REFERENCE_41E66D58AE3597FA , NATIVE_4AE838CFA5865300 , REFERENCE_4AE838CFA5865300 , NATIVE_4F8906BF1C1E7D70 , REFERENCE_4F8906BF1C1E7D70 , NATIVE_53BC353DBAF0058A , REFERENCE_53BC353DBAF0058A , NATIVE_7BD3B97E3FE3D787 , REFERENCE_7BD3B97E3FE3D787 , NATIVE_827238E20E09C609 , REFERENCE_827238E20E09C609 , NATIVE_8E9A46BB7D261123 , REFERENCE_8E9A46BB7D261123 , NATIVE_906F9CB9085337C2 , REFERENCE_906F9CB9085337C2 , NATIVE_94B42A6CC047E929 , REFERENCE_94B42A6CC047E929 , NATIVE_99160B4994300D2A , REFERENCE_99160B4994300D2A , NATIVE_AD13F35AD716D2BE , REFERENCE_AD13F35AD716D2BE , NATIVE_BB22395D5C5EA863 , REFERENCE_BB22395D5C5EA863 , NATIVE_C162468CDDF77384 , REFERENCE_C162468CDDF77384 , NATIVE_C38453150A32290D , REFERENCE_C38453150A32290D , NATIVE_C452C566B8A9563C , REFERENCE_C452C566B8A9563C , NATIVE_CAB2E0B5579411E9 , REFERENCE_CAB2E0B5579411E9 , NATIVE_DCD39F1768D333E9 , REFERENCE_DCD39F1768D333E9 , NATIVE_ECF62CC025028948 , REFERENCE_ECF62CC025028948 , NATIVE_F73EFEE483D70B7F , REFERENCE_F73EFEE483D70B7F , NATIVE_E198757CF146FAEB , REFERENCE_E198757CF146FAEB , NATIVE_D032DF4809316137 , REFERENCE_D032DF4809316137 , NATIVE_B1DCE37F2A7B8056 , REFERENCE_B1DCE37F2A7B8056 , NATIVE_05146D53B1ADC577 , REFERENCE_05146D53B1ADC577 , NATIVE_55E0C4B7B89DB692 , REFERENCE_55E0C4B7B89DB692 , NATIVE_9DC4114347800AB0 , REFERENCE_9DC4114347800AB0 , NATIVE_2898DE6EAC7608C7 , REFERENCE_2898DE6EAC7608C7 , NATIVE_2E809F6FC7093137 , REFERENCE_2E809F6FC7093137 , NATIVE_4E9E139BD1569F56 , REFERENCE_4E9E139BD1569F56] , } , } ,);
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
