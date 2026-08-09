//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_nested_repeat_unicode_000";
regexity::regex!(
    Native0,
    "((\\d{1,3}\\.){3}\\d{1,3}(:\\d+)?|(\\[[0-9a-fA-F:]+\\])(:\\d+)?)",
    dialect = Rust
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "(?i)(https?://)([^:@/\\s]+:)?([^@/\\s]{20,})@",
    dialect = Rust
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native2, "(\\d+(?:\\.\\d+)?)\\s*(s|ms)", dialect = Rust);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "(?ixs)(?<opening><script(?:\\s+(?:[^>\"']*|\"[^\"]*\"|'[^']*')*)?>)\\r?\\n?(?<script>(?U:.*))</script>",
    dialect = Rust
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "(?ixs)(?<opening><script(?:\\s+(?:[^>\"']*|\"[^\"]*\"|'[^']*')*)?>)\\r?\\n(?<script>(?U:.*))</script>",
    dialect = Rust
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "(?i)[\"'`](?P<url>(?:(?:https?:)?//|/|\\.{1,2}/)?[^\"'`\\s]+?\\.json(?:\\?[^\"'`\\s]*)?)[\"'`]",
    dialect = Rust
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "(?i)[\"'`](?P<src>(?:(?:https?:)?//|/|\\.{1,2}/)?[^\"'`\\s]*?(?:js/)?app\\.[A-Za-z0-9_-]+\\.js(?:\\?[^\"'`\\s]*)?)[\"'`]",
    dialect = Rust
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "(?i)(?:exit(?:\\s+|-)?code\\s*[:=]?\\s*|exited with code\\s+)(\\d+)",
    dialect = Rust
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "(?i)try again in\\s*(\\d+(?:\\.\\d+)?)\\s*(s|ms|seconds?)",
    dialect = Rust
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "(?i)resets?\\s+in\\s+(?:(\\d+)\\s*h(?:ou)?r[s]?)?\\s*,?\\s*(?:(\\d+)\\s*min(?:ute)?[s]?)?",
    dialect = Rust
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "(?i)pts_time:([0-9]+(?:\\.[0-9]+)?)",
    dialect = Rust
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Native11, "\\d+(?:\\.\\d+)+", dialect = Rust);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "\\d+(\\.\\d+){1,2}", dialect = Rust);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "(?i)\\w+([.-]\\w+)*", dialect = Rust);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "[\\w\\\\/-]+\\.(rs)?(toml)?:\\d+(:\\d+)?",
    dialect = Rust
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Native15, "\\d+(?:\\.\\d+)?s|\\d+ms", dialect = Rust);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Native16,
    "(.* )?(\\d+\\.\\d+)(\\S+)?(android\\d+)(.*)",
    dialect = Rust
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Native17,
    "(?:.* )?(\\d+\\.\\d+)(?:\\S+)?(android\\d+)",
    dialect = Rust
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Native18,
    "(?m)(?:\\[(?P<label>[^]]+)])?\\{\\s*@link(?P<modifier>code|plain)?\\s+(?P<value>[^}]+)}",
    dialect = Rust
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Native19, "(?i)-?\\d(\\.\\d+)?(e[+-]?\\d+)", dialect = Rust);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Native20,
    "(?:\\./)?target/(?:[\\w.-]+/)*(?:debug|release)/([\\w-]+)",
    dialect = Rust
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Native21,
    "(?i)Stream\\s+#\\d+:\\d+(?:\\[[^\\]]*\\])?(?:\\([^)]*\\))?:\\s+Audio:",
    dialect = Rust
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Native22,
    "(?i)Stream\\s+#\\d+:\\d+(?:\\[[^\\]]*\\])?(?:\\([^)]*\\))?:\\s+Video:\\s+(\\w+)",
    dialect = Rust
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "(?i)Stream\\s+#\\d+:\\d+(?:\\[[^\\]]*\\])?(?:\\([^)]*\\))?:\\s+Audio:\\s+(\\w+).*?(\\d+)\\s*Hz",
    dialect = Rust
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Native24,
    "(?i)[a-z][a-z\\d.-]*://(([\\w.-]+(:[\\w.-]+)?@)?([\\w-]+((\\.[\\w-]+)+)|(\\[[:\\da-f]+\\]))(:\\d{1,5})?)?([\\w.,@?^=%&:/~+#-]*[\\w@?^=%&/~+#-])?",
    dialect = Rust
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Native25, "\\{\\{(\\w+(?:\\.\\w+)?)}}", dialect = Rust);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Native26, "gs://([^/\\s'\"]+)(/[^\\s'\"]*)?", dialect = Rust);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Native27, "s3://([^/\\s'\"]+)(/[^\\s'\"]*)?", dialect = Rust);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Native28,
    "\\[\\[([^\\]|]+)(?:\\|[^\\]]+)?\\]\\]",
    dialect = Rust
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Native29,
    "backtrace no\\. (\\d+)\\n(?:  .*\\n)*  .*",
    dialect = Rust
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Native30,
    "<([A-Z][a-zA-Z0-9]+|[a-z][a-z0-9]*(?:-[a-z0-9]+)+)[\\s/>]",
    dialect = Rust
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Native31,
    "\\{@(linkcode|linkplain|link|see)\\s*([^}| #\\.]+)(?:[^}]+)?\\}",
    dialect = Rust
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 597usize,
        id: "847a488bea270944",
        pattern: "((\\d{1,3}\\.){3}\\d{1,3}(:\\d+)?|(\\[[0-9a-fA-F:]+\\])(:\\d+)?)",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/pipeline/src/etl/processor/digest.rs#L85",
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
        index: 14855usize,
        id: "84e9ed3d0d131a79",
        pattern: "(?i)(https?://)([^:@/\\s]+:)?([^@/\\s]{20,})@",
        engine: "Rust regex",
        url: "https://github.com/substrate-platform/superscalar/blob/eb60d38945e84f005978889e8e33b2510edf75ae/asp/crates/asp-worker-shell-exec/src/customization_runner.rs#L67",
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
        index: 14151usize,
        id: "46d0f8771192eda6",
        pattern: "(\\d+(?:\\.\\d+)?)\\s*(s|ms)",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/js/next_cmd.rs#L172",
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
        index: 1639usize,
        id: "870bd9c07398cacb",
        pattern: "(?ixs)(?<opening><script(?:\\s+(?:[^>\"']*|\"[^\"]*\"|'[^']*')*)?>)\\r?\\n?(?<script>(?U:.*))</script>",
        engine: "Rust regex",
        url: "https://github.com/biomejs/biome/blob/e2fc03669886732ac9c768aa00f3ffae46241848/crates/biome_service/src/file_handlers/svelte.rs#L32",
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
        index: 1638usize,
        id: "4a9674a457d06ecc",
        pattern: "(?ixs)(?<opening><script(?:\\s+(?:[^>\"']*|\"[^\"]*\"|'[^']*')*)?>)\\r?\\n(?<script>(?U:.*))</script>",
        engine: "Rust regex",
        url: "https://github.com/biomejs/biome/blob/e2fc03669886732ac9c768aa00f3ffae46241848/crates/biome_service/src/file_handlers/vue.rs#L32",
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
        index: 14564usize,
        id: "46a7bf8998bc55c8",
        pattern: "(?i)[\"'`](?P<url>(?:(?:https?:)?//|/|\\.{1,2}/)?[^\"'`\\s]+?\\.json(?:\\?[^\"'`\\s]*)?)[\"'`]",
        engine: "Rust regex",
        url: "https://github.com/alexncode/CYOA-Manager/blob/627ec29e5ebed41723adcc87cc986ed61a4205c9/src-tauri/src/commands.rs#L1877",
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
        index: 14565usize,
        id: "4df601e784776c50",
        pattern: "(?i)[\"'`](?P<src>(?:(?:https?:)?//|/|\\.{1,2}/)?[^\"'`\\s]*?(?:js/)?app\\.[A-Za-z0-9_-]+\\.js(?:\\?[^\"'`\\s]*)?)[\"'`]",
        engine: "Rust regex",
        url: "https://github.com/alexncode/CYOA-Manager/blob/627ec29e5ebed41723adcc87cc986ed61a4205c9/src-tauri/src/commands.rs#L2054",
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
        index: 14742usize,
        id: "0e274b374417b053",
        pattern: "(?i)(?:exit(?:\\s+|-)?code\\s*[:=]?\\s*|exited with code\\s+)(\\d+)",
        engine: "Rust regex",
        url: "https://github.com/wuisabel-gif/MemWhale/blob/e2d6dc921664751ebe5d56bef24571e072b8b6cb/crates/mw-cli/src/agent_hook.rs#L390",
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
        index: 14275usize,
        id: "011b00e4c41596b8",
        pattern: "(?i)try again in\\s*(\\d+(?:\\.\\d+)?)\\s*(s|ms|seconds?)",
        engine: "Rust regex",
        url: "https://github.com/openinterpreter/openinterpreter/blob/5b07159c477920c159d8892d112b480e7307f257/codex-rs/codex-api/src/sse/responses.rs#L715",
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
        index: 14570usize,
        id: "f4834c62205e47ad",
        pattern: "(?i)resets?\\s+in\\s+(?:(\\d+)\\s*h(?:ou)?r[s]?)?\\s*,?\\s*(?:(\\d+)\\s*min(?:ute)?[s]?)?",
        engine: "Rust regex",
        url: "https://github.com/Extra-Chill/homeboy/blob/4560bcaaf3acd281522756edefc253a79bd99661/crates/homeboy-agents/src/agent_task_provider/usage_cap.rs#L112",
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
        index: 14654usize,
        id: "4ab644eb7f1b5793",
        pattern: "(?i)pts_time:([0-9]+(?:\\.[0-9]+)?)",
        engine: "Rust regex",
        url: "https://github.com/a-kowalenko/AeroTandemStudio-v2/blob/fdfa0028bb0dfe73742d6244b949984969bed9c9/src-tauri/src/video/concat.rs#L44",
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
        index: 8013usize,
        id: "a8e0c4c5d0952282",
        pattern: "\\d+(?:\\.\\d+)+",
        engine: "Rust regex",
        url: "https://github.com/jdx/mise/blob/1b78447a2850cd245dcf1636ebd699fc09cdc989/src/system/deps.rs#L487",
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
        index: 14840usize,
        id: "291ba92e88e3cd2d",
        pattern: "\\d+(\\.\\d+){1,2}",
        engine: "Rust regex",
        url: "https://github.com/Gh0s777tt/E-OS/blob/03aa86a93df07c97b4b4331d0620d874eac608c7/src/recipe.rs#L583",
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
        index: 14137usize,
        id: "3db1d18337cf13a4",
        pattern: "(?i)\\w+([.-]\\w+)*",
        engine: "Rust regex",
        url: "https://github.com/warpdotdev/warp/blob/066ec71b736fc3755e29f58f733deadbdac3d1af/crates/warp_core/src/semantic_selection/mod.rs#L93",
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
        index: 5800usize,
        id: "7730d9dbb1cadd56",
        pattern: "[\\w\\\\/-]+\\.(rs)?(toml)?:\\d+(:\\d+)?",
        engine: "Rust regex",
        url: "https://github.com/lapce/lapce/blob/c9e4c33948033f10f003991a037d949a708eedf8/lapce-app/src/terminal/view.rs#L129",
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
        index: 8015usize,
        id: "7b03b562d0e0813e",
        pattern: "\\d+(?:\\.\\d+)?s|\\d+ms",
        engine: "Rust regex",
        url: "https://github.com/oxc-project/oxc/blob/d5d3c76cf6ba69c197c3030aa7a18d5bf9f4066c/apps/oxlint/src/tester.rs#L125",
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
        index: 14415usize,
        id: "1b7b259c1b3cfbc4",
        pattern: "(.* )?(\\d+\\.\\d+)(\\S+)?(android\\d+)(.*)",
        engine: "Rust regex",
        url: "https://github.com/rksuorg/KernelSU/blob/b36b952f834bb76d76a0c96a08eb28d8b5921804/userspace/ksud/src/boot_patch.rs#L60",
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
        index: 14416usize,
        id: "21b11518f1347eb3",
        pattern: "(?:.* )?(\\d+\\.\\d+)(?:\\S+)?(android\\d+)",
        engine: "Rust regex",
        url: "https://github.com/rksuorg/KernelSU/blob/b36b952f834bb76d76a0c96a08eb28d8b5921804/userspace/ksud/src/boot_patch.rs#L304",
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
        index: 1643usize,
        id: "8f047389feafe58c",
        pattern: "(?m)(?:\\[(?P<label>[^]]+)])?\\{\\s*@link(?P<modifier>code|plain)?\\s+(?P<value>[^}]+)}",
        engine: "Rust regex",
        url: "https://github.com/denoland/deno_doc/blob/3f60f02414ba3e4087fd4d36e110c6fa1ee5bf41/src/html/jsdoc.rs#L13",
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
        index: 14135usize,
        id: "8c7009ef2464e44f",
        pattern: "(?i)-?\\d(\\.\\d+)?(e[+-]?\\d+)",
        engine: "Rust regex",
        url: "https://github.com/warpdotdev/warp/blob/066ec71b736fc3755e29f58f733deadbdac3d1af/crates/warp_core/src/semantic_selection/mod.rs#L68",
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
        index: 14887usize,
        id: "8d6528e5b8ee47b8",
        pattern: "(?:\\./)?target/(?:[\\w.-]+/)*(?:debug|release)/([\\w-]+)",
        engine: "Rust regex",
        url: "https://github.com/jonathanong/no-mistakes/blob/e691b8cfed84cae682b0713e9299157201cc0557/crates/no-mistakes/src/codebase/ci_workflows/cargo.rs#L21",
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
        index: 14651usize,
        id: "850a4560a09cb04e",
        pattern: "(?i)Stream\\s+#\\d+:\\d+(?:\\[[^\\]]*\\])?(?:\\([^)]*\\))?:\\s+Audio:",
        engine: "Rust regex",
        url: "https://github.com/a-kowalenko/AeroTandemStudio-v2/blob/fdfa0028bb0dfe73742d6244b949984969bed9c9/src-tauri/src/video/concat.rs#L31",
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
        index: 14650usize,
        id: "f90ca337cbb5276a",
        pattern: "(?i)Stream\\s+#\\d+:\\d+(?:\\[[^\\]]*\\])?(?:\\([^)]*\\))?:\\s+Video:\\s+(\\w+)",
        engine: "Rust regex",
        url: "https://github.com/a-kowalenko/AeroTandemStudio-v2/blob/fdfa0028bb0dfe73742d6244b949984969bed9c9/src-tauri/src/video/concat.rs#L28",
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
        index: 14652usize,
        id: "ecb44ea80c657325",
        pattern: "(?i)Stream\\s+#\\d+:\\d+(?:\\[[^\\]]*\\])?(?:\\([^)]*\\))?:\\s+Audio:\\s+(\\w+).*?(\\d+)\\s*Hz",
        engine: "Rust regex",
        url: "https://github.com/a-kowalenko/AeroTandemStudio-v2/blob/fdfa0028bb0dfe73742d6244b949984969bed9c9/src-tauri/src/video/concat.rs#L34",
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
        index: 14133usize,
        id: "d2fd36a341ffe889",
        pattern: "(?i)[a-z][a-z\\d.-]*://(([\\w.-]+(:[\\w.-]+)?@)?([\\w-]+((\\.[\\w-]+)+)|(\\[[:\\da-f]+\\]))(:\\d{1,5})?)?([\\w.,@?^=%&:/~+#-]*[\\w@?^=%&/~+#-])?",
        engine: "Rust regex",
        url: "https://github.com/warpdotdev/warp/blob/066ec71b736fc3755e29f58f733deadbdac3d1af/crates/warp_core/src/semantic_selection/mod.rs#L45",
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
        index: 14431usize,
        id: "52d1b5c3b5f35749",
        pattern: "\\{\\{(\\w+(?:\\.\\w+)?)}}",
        engine: "Rust regex",
        url: "https://github.com/amsl-app/hikari/blob/473af4157403961973a49442b5d2f5ab6e540323/crates/hikari-llm/src/builder/steps.rs#L50",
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
        index: 14159usize,
        id: "0007aac84f708381",
        pattern: "gs://([^/\\s'\"]+)(/[^\\s'\"]*)?",
        engine: "Rust regex",
        url: "https://github.com/aaif-goose/goose/blob/8ae4e4ba02836529790f47109b8785e8b42843a7/crates/goose/src/security/egress_inspector.rs#L91",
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
        index: 14158usize,
        id: "d2c5a47e92b0b03d",
        pattern: "s3://([^/\\s'\"]+)(/[^\\s'\"]*)?",
        engine: "Rust regex",
        url: "https://github.com/aaif-goose/goose/blob/8ae4e4ba02836529790f47109b8785e8b42843a7/crates/goose/src/security/egress_inspector.rs#L79",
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
        index: 14423usize,
        id: "0ad3563a288af95d",
        pattern: "\\[\\[([^\\]|]+)(?:\\|[^\\]]+)?\\]\\]",
        engine: "Rust regex",
        url: "https://github.com/polite0803/AxAgent/blob/992947dfc3b72155d8cc64b83b474bd908381290/src-tauri/crates/agent/src/lint_checker.rs#L454",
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
        index: 14718usize,
        id: "447c3a806a581db2",
        pattern: "backtrace no\\. (\\d+)\\n(?:  .*\\n)*  .*",
        engine: "Rust regex",
        url: "https://github.com/hashintel/hash/blob/56c4651777a82d1949a2b664b06af3797e41bc4d/libs/error-stack/src/report.rs#L170",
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
        index: 14348usize,
        id: "a1a095f217524fac",
        pattern: "<([A-Z][a-zA-Z0-9]+|[a-z][a-z0-9]*(?:-[a-z0-9]+)+)[\\s/>]",
        engine: "Rust regex",
        url: "https://github.com/pinoox/neuromesh/blob/0748fe05c36ffcd75d1c1490f68ee815f5f6d915/crates/neuromesh-parser/src/vue.rs#L107",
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
        index: 8480usize,
        id: "075d01866225164a",
        pattern: "\\{@(linkcode|linkplain|link|see)\\s*([^}| #\\.]+)(?:[^}]+)?\\}",
        engine: "Rust regex",
        url: "https://github.com/biomejs/biome/blob/e2fc03669886732ac9c768aa00f3ffae46241848/crates/biome_js_analyze/src/lint/correctness/no_unused_imports.rs#L561",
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
    fn setup_native_847a488bea270944(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_847A488BEA270944,
        GROUP_NAME,
        "count_rust_d_1_3_3_847a488bea270944"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_847a488bea270944)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_847a488bea270944)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_847a488bea270944)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_847a488bea270944)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_847a488bea270944)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_847a488bea270944)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_847a488bea270944)]
    #[bench::zero_run(args = (7usize), setup = setup_native_847a488bea270944)]
    #[bench::space_run(args = (8usize), setup = setup_native_847a488bea270944)]
    #[bench::newline_run(args = (9usize), setup = setup_native_847a488bea270944)]
    #[bench::alternating(args = (10usize), setup = setup_native_847a488bea270944)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_847a488bea270944)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_847a488bea270944)]
    fn native_847a488bea270944(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_847a488bea270944"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_847a488bea270944(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_847A488BEA270944,
        GROUP_NAME,
        "count_rust_d_1_3_3_847a488bea270944"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_847a488bea270944)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_847a488bea270944)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_847a488bea270944)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_847a488bea270944)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_847a488bea270944)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_847a488bea270944)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_847a488bea270944)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_847a488bea270944)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_847a488bea270944)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_847a488bea270944)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_847a488bea270944)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_847a488bea270944)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_847a488bea270944)]
    fn reference_847a488bea270944(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_847a488bea270944"
        );
        std::hint::black_box(result)
    }
    fn setup_native_84e9ed3d0d131a79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_84E9ED3D0D131A79,
        GROUP_NAME,
        "count_rust_i_https_s_s_84e9ed3d0d131a79"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_84e9ed3d0d131a79)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_84e9ed3d0d131a79)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_84e9ed3d0d131a79)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_84e9ed3d0d131a79)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_84e9ed3d0d131a79)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_84e9ed3d0d131a79)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_84e9ed3d0d131a79)]
    #[bench::zero_run(args = (7usize), setup = setup_native_84e9ed3d0d131a79)]
    #[bench::space_run(args = (8usize), setup = setup_native_84e9ed3d0d131a79)]
    #[bench::newline_run(args = (9usize), setup = setup_native_84e9ed3d0d131a79)]
    #[bench::alternating(args = (10usize), setup = setup_native_84e9ed3d0d131a79)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_84e9ed3d0d131a79)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_84e9ed3d0d131a79)]
    fn native_84e9ed3d0d131a79(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_84e9ed3d0d131a79"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_84e9ed3d0d131a79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_84E9ED3D0D131A79,
        GROUP_NAME,
        "count_rust_i_https_s_s_84e9ed3d0d131a79"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_84e9ed3d0d131a79)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_84e9ed3d0d131a79)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_84e9ed3d0d131a79)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_84e9ed3d0d131a79)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_84e9ed3d0d131a79)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_84e9ed3d0d131a79)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_84e9ed3d0d131a79)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_84e9ed3d0d131a79)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_84e9ed3d0d131a79)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_84e9ed3d0d131a79)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_84e9ed3d0d131a79)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_84e9ed3d0d131a79)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_84e9ed3d0d131a79)]
    fn reference_84e9ed3d0d131a79(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_84e9ed3d0d131a79"
        );
        std::hint::black_box(result)
    }
    fn setup_native_46d0f8771192eda6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_46D0F8771192EDA6,
        GROUP_NAME,
        "count_rust_d_d_s_s_46d0f8771192eda6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_46d0f8771192eda6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_46d0f8771192eda6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_46d0f8771192eda6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_46d0f8771192eda6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_46d0f8771192eda6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_46d0f8771192eda6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_46d0f8771192eda6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_46d0f8771192eda6)]
    #[bench::space_run(args = (8usize), setup = setup_native_46d0f8771192eda6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_46d0f8771192eda6)]
    #[bench::alternating(args = (10usize), setup = setup_native_46d0f8771192eda6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_46d0f8771192eda6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_46d0f8771192eda6)]
    fn native_46d0f8771192eda6(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_46d0f8771192eda6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_46d0f8771192eda6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_46D0F8771192EDA6,
        GROUP_NAME,
        "count_rust_d_d_s_s_46d0f8771192eda6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_46d0f8771192eda6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_46d0f8771192eda6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_46d0f8771192eda6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_46d0f8771192eda6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_46d0f8771192eda6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_46d0f8771192eda6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_46d0f8771192eda6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_46d0f8771192eda6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_46d0f8771192eda6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_46d0f8771192eda6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_46d0f8771192eda6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_46d0f8771192eda6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_46d0f8771192eda6)]
    fn reference_46d0f8771192eda6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_46d0f8771192eda6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_870bd9c07398cacb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_870BD9C07398CACB,
        GROUP_NAME,
        "count_rust_ixs_opening_script_s_870bd9c07398cacb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_870bd9c07398cacb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_870bd9c07398cacb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_870bd9c07398cacb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_870bd9c07398cacb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_870bd9c07398cacb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_870bd9c07398cacb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_870bd9c07398cacb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_870bd9c07398cacb)]
    #[bench::space_run(args = (8usize), setup = setup_native_870bd9c07398cacb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_870bd9c07398cacb)]
    #[bench::alternating(args = (10usize), setup = setup_native_870bd9c07398cacb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_870bd9c07398cacb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_870bd9c07398cacb)]
    fn native_870bd9c07398cacb(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_870bd9c07398cacb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_870bd9c07398cacb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_870BD9C07398CACB,
        GROUP_NAME,
        "count_rust_ixs_opening_script_s_870bd9c07398cacb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_870bd9c07398cacb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_870bd9c07398cacb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_870bd9c07398cacb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_870bd9c07398cacb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_870bd9c07398cacb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_870bd9c07398cacb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_870bd9c07398cacb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_870bd9c07398cacb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_870bd9c07398cacb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_870bd9c07398cacb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_870bd9c07398cacb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_870bd9c07398cacb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_870bd9c07398cacb)]
    fn reference_870bd9c07398cacb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_870bd9c07398cacb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4a9674a457d06ecc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4A9674A457D06ECC,
        GROUP_NAME,
        "count_rust_ixs_opening_script_s_4a9674a457d06ecc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4a9674a457d06ecc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4a9674a457d06ecc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4a9674a457d06ecc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4a9674a457d06ecc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4a9674a457d06ecc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4a9674a457d06ecc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4a9674a457d06ecc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4a9674a457d06ecc)]
    #[bench::space_run(args = (8usize), setup = setup_native_4a9674a457d06ecc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4a9674a457d06ecc)]
    #[bench::alternating(args = (10usize), setup = setup_native_4a9674a457d06ecc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4a9674a457d06ecc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4a9674a457d06ecc)]
    fn native_4a9674a457d06ecc(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4a9674a457d06ecc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4a9674a457d06ecc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4A9674A457D06ECC,
        GROUP_NAME,
        "count_rust_ixs_opening_script_s_4a9674a457d06ecc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4a9674a457d06ecc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4a9674a457d06ecc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4a9674a457d06ecc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4a9674a457d06ecc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4a9674a457d06ecc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4a9674a457d06ecc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4a9674a457d06ecc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4a9674a457d06ecc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4a9674a457d06ecc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4a9674a457d06ecc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4a9674a457d06ecc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4a9674a457d06ecc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4a9674a457d06ecc)]
    fn reference_4a9674a457d06ecc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4a9674a457d06ecc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_46a7bf8998bc55c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_46A7BF8998BC55C8,
        GROUP_NAME,
        "count_rust_i_p_url_https_46a7bf8998bc55c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_46a7bf8998bc55c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_46a7bf8998bc55c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_46a7bf8998bc55c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_46a7bf8998bc55c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_46a7bf8998bc55c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_46a7bf8998bc55c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_46a7bf8998bc55c8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_46a7bf8998bc55c8)]
    #[bench::space_run(args = (8usize), setup = setup_native_46a7bf8998bc55c8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_46a7bf8998bc55c8)]
    #[bench::alternating(args = (10usize), setup = setup_native_46a7bf8998bc55c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_46a7bf8998bc55c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_46a7bf8998bc55c8)]
    fn native_46a7bf8998bc55c8(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_46a7bf8998bc55c8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_46a7bf8998bc55c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_46A7BF8998BC55C8,
        GROUP_NAME,
        "count_rust_i_p_url_https_46a7bf8998bc55c8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_46a7bf8998bc55c8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_46a7bf8998bc55c8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_46a7bf8998bc55c8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_46a7bf8998bc55c8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_46a7bf8998bc55c8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_46a7bf8998bc55c8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_46a7bf8998bc55c8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_46a7bf8998bc55c8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_46a7bf8998bc55c8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_46a7bf8998bc55c8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_46a7bf8998bc55c8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_46a7bf8998bc55c8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_46a7bf8998bc55c8)]
    fn reference_46a7bf8998bc55c8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_46a7bf8998bc55c8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4df601e784776c50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4DF601E784776C50,
        GROUP_NAME,
        "count_rust_i_p_src_https_4df601e784776c50"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4df601e784776c50)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4df601e784776c50)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4df601e784776c50)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4df601e784776c50)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4df601e784776c50)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4df601e784776c50)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4df601e784776c50)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4df601e784776c50)]
    #[bench::space_run(args = (8usize), setup = setup_native_4df601e784776c50)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4df601e784776c50)]
    #[bench::alternating(args = (10usize), setup = setup_native_4df601e784776c50)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4df601e784776c50)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4df601e784776c50)]
    fn native_4df601e784776c50(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4df601e784776c50"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4df601e784776c50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4DF601E784776C50,
        GROUP_NAME,
        "count_rust_i_p_src_https_4df601e784776c50"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4df601e784776c50)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4df601e784776c50)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4df601e784776c50)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4df601e784776c50)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4df601e784776c50)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4df601e784776c50)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4df601e784776c50)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4df601e784776c50)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4df601e784776c50)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4df601e784776c50)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4df601e784776c50)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4df601e784776c50)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4df601e784776c50)]
    fn reference_4df601e784776c50(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4df601e784776c50"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0e274b374417b053(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0E274B374417B053,
        GROUP_NAME,
        "count_rust_i_exit_s_code_0e274b374417b053"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0e274b374417b053)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0e274b374417b053)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0e274b374417b053)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0e274b374417b053)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0e274b374417b053)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0e274b374417b053)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0e274b374417b053)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0e274b374417b053)]
    #[bench::space_run(args = (8usize), setup = setup_native_0e274b374417b053)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0e274b374417b053)]
    #[bench::alternating(args = (10usize), setup = setup_native_0e274b374417b053)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0e274b374417b053)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0e274b374417b053)]
    fn native_0e274b374417b053(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0e274b374417b053"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0e274b374417b053(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0E274B374417B053,
        GROUP_NAME,
        "count_rust_i_exit_s_code_0e274b374417b053"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0e274b374417b053)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0e274b374417b053)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0e274b374417b053)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0e274b374417b053)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0e274b374417b053)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0e274b374417b053)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0e274b374417b053)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0e274b374417b053)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0e274b374417b053)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0e274b374417b053)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0e274b374417b053)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0e274b374417b053)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0e274b374417b053)]
    fn reference_0e274b374417b053(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0e274b374417b053"
        );
        std::hint::black_box(result)
    }
    fn setup_native_011b00e4c41596b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_011B00E4C41596B8,
        GROUP_NAME,
        "count_rust_i_try_again_in_011b00e4c41596b8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_011b00e4c41596b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_011b00e4c41596b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_011b00e4c41596b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_011b00e4c41596b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_011b00e4c41596b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_011b00e4c41596b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_011b00e4c41596b8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_011b00e4c41596b8)]
    #[bench::space_run(args = (8usize), setup = setup_native_011b00e4c41596b8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_011b00e4c41596b8)]
    #[bench::alternating(args = (10usize), setup = setup_native_011b00e4c41596b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_011b00e4c41596b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_011b00e4c41596b8)]
    fn native_011b00e4c41596b8(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_011b00e4c41596b8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_011b00e4c41596b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_011B00E4C41596B8,
        GROUP_NAME,
        "count_rust_i_try_again_in_011b00e4c41596b8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_011b00e4c41596b8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_011b00e4c41596b8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_011b00e4c41596b8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_011b00e4c41596b8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_011b00e4c41596b8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_011b00e4c41596b8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_011b00e4c41596b8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_011b00e4c41596b8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_011b00e4c41596b8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_011b00e4c41596b8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_011b00e4c41596b8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_011b00e4c41596b8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_011b00e4c41596b8)]
    fn reference_011b00e4c41596b8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_011b00e4c41596b8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f4834c62205e47ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F4834C62205E47AD,
        GROUP_NAME,
        "count_rust_i_resets_s_in_f4834c62205e47ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f4834c62205e47ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f4834c62205e47ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f4834c62205e47ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f4834c62205e47ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f4834c62205e47ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f4834c62205e47ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f4834c62205e47ad)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f4834c62205e47ad)]
    #[bench::space_run(args = (8usize), setup = setup_native_f4834c62205e47ad)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f4834c62205e47ad)]
    #[bench::alternating(args = (10usize), setup = setup_native_f4834c62205e47ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f4834c62205e47ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f4834c62205e47ad)]
    fn native_f4834c62205e47ad(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f4834c62205e47ad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f4834c62205e47ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F4834C62205E47AD,
        GROUP_NAME,
        "count_rust_i_resets_s_in_f4834c62205e47ad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f4834c62205e47ad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f4834c62205e47ad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f4834c62205e47ad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f4834c62205e47ad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f4834c62205e47ad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f4834c62205e47ad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f4834c62205e47ad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f4834c62205e47ad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f4834c62205e47ad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f4834c62205e47ad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f4834c62205e47ad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f4834c62205e47ad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f4834c62205e47ad)]
    fn reference_f4834c62205e47ad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f4834c62205e47ad"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4ab644eb7f1b5793(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4AB644EB7F1B5793,
        GROUP_NAME,
        "count_rust_i_pts_time_0_4ab644eb7f1b5793"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4ab644eb7f1b5793)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4ab644eb7f1b5793)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4ab644eb7f1b5793)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4ab644eb7f1b5793)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4ab644eb7f1b5793)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4ab644eb7f1b5793)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4ab644eb7f1b5793)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4ab644eb7f1b5793)]
    #[bench::space_run(args = (8usize), setup = setup_native_4ab644eb7f1b5793)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4ab644eb7f1b5793)]
    #[bench::alternating(args = (10usize), setup = setup_native_4ab644eb7f1b5793)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4ab644eb7f1b5793)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4ab644eb7f1b5793)]
    fn native_4ab644eb7f1b5793(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4ab644eb7f1b5793"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4ab644eb7f1b5793(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4AB644EB7F1B5793,
        GROUP_NAME,
        "count_rust_i_pts_time_0_4ab644eb7f1b5793"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4ab644eb7f1b5793)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4ab644eb7f1b5793)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4ab644eb7f1b5793)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4ab644eb7f1b5793)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4ab644eb7f1b5793)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4ab644eb7f1b5793)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4ab644eb7f1b5793)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4ab644eb7f1b5793)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4ab644eb7f1b5793)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4ab644eb7f1b5793)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4ab644eb7f1b5793)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4ab644eb7f1b5793)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4ab644eb7f1b5793)]
    fn reference_4ab644eb7f1b5793(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4ab644eb7f1b5793"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a8e0c4c5d0952282(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_A8E0C4C5D0952282, GROUP_NAME, "count_rust_d_d_a8e0c4c5d0952282")]
    #[bench::empty(args = (0usize), setup = setup_native_a8e0c4c5d0952282)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a8e0c4c5d0952282)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a8e0c4c5d0952282)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a8e0c4c5d0952282)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a8e0c4c5d0952282)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a8e0c4c5d0952282)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a8e0c4c5d0952282)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a8e0c4c5d0952282)]
    #[bench::space_run(args = (8usize), setup = setup_native_a8e0c4c5d0952282)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a8e0c4c5d0952282)]
    #[bench::alternating(args = (10usize), setup = setup_native_a8e0c4c5d0952282)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a8e0c4c5d0952282)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a8e0c4c5d0952282)]
    fn native_a8e0c4c5d0952282(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a8e0c4c5d0952282"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a8e0c4c5d0952282(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A8E0C4C5D0952282,
        GROUP_NAME,
        "count_rust_d_d_a8e0c4c5d0952282"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a8e0c4c5d0952282)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a8e0c4c5d0952282)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a8e0c4c5d0952282)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a8e0c4c5d0952282)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a8e0c4c5d0952282)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a8e0c4c5d0952282)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a8e0c4c5d0952282)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a8e0c4c5d0952282)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a8e0c4c5d0952282)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a8e0c4c5d0952282)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a8e0c4c5d0952282)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a8e0c4c5d0952282)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a8e0c4c5d0952282)]
    fn reference_a8e0c4c5d0952282(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a8e0c4c5d0952282"
        );
        std::hint::black_box(result)
    }
    fn setup_native_291ba92e88e3cd2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_291BA92E88E3CD2D,
        GROUP_NAME,
        "count_rust_d_d_1_2_291ba92e88e3cd2d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_291ba92e88e3cd2d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_291ba92e88e3cd2d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_291ba92e88e3cd2d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_291ba92e88e3cd2d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_291ba92e88e3cd2d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_291ba92e88e3cd2d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_291ba92e88e3cd2d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_291ba92e88e3cd2d)]
    #[bench::space_run(args = (8usize), setup = setup_native_291ba92e88e3cd2d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_291ba92e88e3cd2d)]
    #[bench::alternating(args = (10usize), setup = setup_native_291ba92e88e3cd2d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_291ba92e88e3cd2d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_291ba92e88e3cd2d)]
    fn native_291ba92e88e3cd2d(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_291ba92e88e3cd2d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_291ba92e88e3cd2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_291BA92E88E3CD2D,
        GROUP_NAME,
        "count_rust_d_d_1_2_291ba92e88e3cd2d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_291ba92e88e3cd2d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_291ba92e88e3cd2d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_291ba92e88e3cd2d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_291ba92e88e3cd2d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_291ba92e88e3cd2d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_291ba92e88e3cd2d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_291ba92e88e3cd2d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_291ba92e88e3cd2d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_291ba92e88e3cd2d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_291ba92e88e3cd2d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_291ba92e88e3cd2d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_291ba92e88e3cd2d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_291ba92e88e3cd2d)]
    fn reference_291ba92e88e3cd2d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_291ba92e88e3cd2d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3db1d18337cf13a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3DB1D18337CF13A4,
        GROUP_NAME,
        "count_rust_i_w_w_3db1d18337cf13a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3db1d18337cf13a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3db1d18337cf13a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3db1d18337cf13a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3db1d18337cf13a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3db1d18337cf13a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3db1d18337cf13a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3db1d18337cf13a4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3db1d18337cf13a4)]
    #[bench::space_run(args = (8usize), setup = setup_native_3db1d18337cf13a4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3db1d18337cf13a4)]
    #[bench::alternating(args = (10usize), setup = setup_native_3db1d18337cf13a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3db1d18337cf13a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3db1d18337cf13a4)]
    fn native_3db1d18337cf13a4(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3db1d18337cf13a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3db1d18337cf13a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3DB1D18337CF13A4,
        GROUP_NAME,
        "count_rust_i_w_w_3db1d18337cf13a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3db1d18337cf13a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3db1d18337cf13a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3db1d18337cf13a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3db1d18337cf13a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3db1d18337cf13a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3db1d18337cf13a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3db1d18337cf13a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3db1d18337cf13a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3db1d18337cf13a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3db1d18337cf13a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3db1d18337cf13a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3db1d18337cf13a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3db1d18337cf13a4)]
    fn reference_3db1d18337cf13a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3db1d18337cf13a4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7730d9dbb1cadd56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7730D9DBB1CADD56,
        GROUP_NAME,
        "count_rust_w_rs_toml_d_7730d9dbb1cadd56"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7730d9dbb1cadd56)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7730d9dbb1cadd56)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7730d9dbb1cadd56)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7730d9dbb1cadd56)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7730d9dbb1cadd56)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7730d9dbb1cadd56)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7730d9dbb1cadd56)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7730d9dbb1cadd56)]
    #[bench::space_run(args = (8usize), setup = setup_native_7730d9dbb1cadd56)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7730d9dbb1cadd56)]
    #[bench::alternating(args = (10usize), setup = setup_native_7730d9dbb1cadd56)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7730d9dbb1cadd56)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7730d9dbb1cadd56)]
    fn native_7730d9dbb1cadd56(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7730d9dbb1cadd56"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7730d9dbb1cadd56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7730D9DBB1CADD56,
        GROUP_NAME,
        "count_rust_w_rs_toml_d_7730d9dbb1cadd56"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7730d9dbb1cadd56)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7730d9dbb1cadd56)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7730d9dbb1cadd56)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7730d9dbb1cadd56)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7730d9dbb1cadd56)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7730d9dbb1cadd56)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7730d9dbb1cadd56)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7730d9dbb1cadd56)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7730d9dbb1cadd56)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7730d9dbb1cadd56)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7730d9dbb1cadd56)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7730d9dbb1cadd56)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7730d9dbb1cadd56)]
    fn reference_7730d9dbb1cadd56(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7730d9dbb1cadd56"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7b03b562d0e0813e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7B03B562D0E0813E,
        GROUP_NAME,
        "count_rust_d_d_s_d_7b03b562d0e0813e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7b03b562d0e0813e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7b03b562d0e0813e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7b03b562d0e0813e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7b03b562d0e0813e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7b03b562d0e0813e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7b03b562d0e0813e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7b03b562d0e0813e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7b03b562d0e0813e)]
    #[bench::space_run(args = (8usize), setup = setup_native_7b03b562d0e0813e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7b03b562d0e0813e)]
    #[bench::alternating(args = (10usize), setup = setup_native_7b03b562d0e0813e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7b03b562d0e0813e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7b03b562d0e0813e)]
    fn native_7b03b562d0e0813e(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7b03b562d0e0813e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b03b562d0e0813e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B03B562D0E0813E,
        GROUP_NAME,
        "count_rust_d_d_s_d_7b03b562d0e0813e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b03b562d0e0813e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b03b562d0e0813e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b03b562d0e0813e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b03b562d0e0813e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b03b562d0e0813e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b03b562d0e0813e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b03b562d0e0813e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b03b562d0e0813e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b03b562d0e0813e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b03b562d0e0813e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b03b562d0e0813e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b03b562d0e0813e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b03b562d0e0813e)]
    fn reference_7b03b562d0e0813e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b03b562d0e0813e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1b7b259c1b3cfbc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1B7B259C1B3CFBC4,
        GROUP_NAME,
        "count_rust_d_d_s_android_1b7b259c1b3cfbc4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1b7b259c1b3cfbc4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1b7b259c1b3cfbc4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1b7b259c1b3cfbc4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1b7b259c1b3cfbc4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1b7b259c1b3cfbc4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1b7b259c1b3cfbc4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1b7b259c1b3cfbc4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1b7b259c1b3cfbc4)]
    #[bench::space_run(args = (8usize), setup = setup_native_1b7b259c1b3cfbc4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1b7b259c1b3cfbc4)]
    #[bench::alternating(args = (10usize), setup = setup_native_1b7b259c1b3cfbc4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1b7b259c1b3cfbc4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1b7b259c1b3cfbc4)]
    fn native_1b7b259c1b3cfbc4(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1b7b259c1b3cfbc4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b7b259c1b3cfbc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B7B259C1B3CFBC4,
        GROUP_NAME,
        "count_rust_d_d_s_android_1b7b259c1b3cfbc4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b7b259c1b3cfbc4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b7b259c1b3cfbc4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b7b259c1b3cfbc4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b7b259c1b3cfbc4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b7b259c1b3cfbc4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b7b259c1b3cfbc4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b7b259c1b3cfbc4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b7b259c1b3cfbc4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b7b259c1b3cfbc4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b7b259c1b3cfbc4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b7b259c1b3cfbc4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b7b259c1b3cfbc4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b7b259c1b3cfbc4)]
    fn reference_1b7b259c1b3cfbc4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b7b259c1b3cfbc4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_21b11518f1347eb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_21B11518F1347EB3,
        GROUP_NAME,
        "count_rust_d_d_s_android_21b11518f1347eb3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_21b11518f1347eb3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_21b11518f1347eb3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_21b11518f1347eb3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_21b11518f1347eb3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_21b11518f1347eb3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_21b11518f1347eb3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_21b11518f1347eb3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_21b11518f1347eb3)]
    #[bench::space_run(args = (8usize), setup = setup_native_21b11518f1347eb3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_21b11518f1347eb3)]
    #[bench::alternating(args = (10usize), setup = setup_native_21b11518f1347eb3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_21b11518f1347eb3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_21b11518f1347eb3)]
    fn native_21b11518f1347eb3(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_21b11518f1347eb3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_21b11518f1347eb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_21B11518F1347EB3,
        GROUP_NAME,
        "count_rust_d_d_s_android_21b11518f1347eb3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_21b11518f1347eb3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_21b11518f1347eb3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_21b11518f1347eb3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_21b11518f1347eb3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_21b11518f1347eb3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_21b11518f1347eb3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_21b11518f1347eb3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_21b11518f1347eb3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_21b11518f1347eb3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_21b11518f1347eb3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_21b11518f1347eb3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_21b11518f1347eb3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_21b11518f1347eb3)]
    fn reference_21b11518f1347eb3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_21b11518f1347eb3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8f047389feafe58c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8F047389FEAFE58C,
        GROUP_NAME,
        "count_rust_m_p_label_s_8f047389feafe58c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8f047389feafe58c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8f047389feafe58c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8f047389feafe58c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8f047389feafe58c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8f047389feafe58c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8f047389feafe58c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8f047389feafe58c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8f047389feafe58c)]
    #[bench::space_run(args = (8usize), setup = setup_native_8f047389feafe58c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8f047389feafe58c)]
    #[bench::alternating(args = (10usize), setup = setup_native_8f047389feafe58c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8f047389feafe58c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8f047389feafe58c)]
    fn native_8f047389feafe58c(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8f047389feafe58c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8f047389feafe58c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8F047389FEAFE58C,
        GROUP_NAME,
        "count_rust_m_p_label_s_8f047389feafe58c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8f047389feafe58c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8f047389feafe58c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8f047389feafe58c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8f047389feafe58c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8f047389feafe58c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8f047389feafe58c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8f047389feafe58c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8f047389feafe58c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8f047389feafe58c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8f047389feafe58c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8f047389feafe58c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8f047389feafe58c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8f047389feafe58c)]
    fn reference_8f047389feafe58c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8f047389feafe58c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8c7009ef2464e44f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8C7009EF2464E44F,
        GROUP_NAME,
        "count_rust_i_d_d_e_8c7009ef2464e44f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8c7009ef2464e44f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8c7009ef2464e44f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8c7009ef2464e44f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8c7009ef2464e44f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8c7009ef2464e44f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8c7009ef2464e44f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8c7009ef2464e44f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8c7009ef2464e44f)]
    #[bench::space_run(args = (8usize), setup = setup_native_8c7009ef2464e44f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8c7009ef2464e44f)]
    #[bench::alternating(args = (10usize), setup = setup_native_8c7009ef2464e44f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8c7009ef2464e44f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8c7009ef2464e44f)]
    fn native_8c7009ef2464e44f(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8c7009ef2464e44f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8c7009ef2464e44f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8C7009EF2464E44F,
        GROUP_NAME,
        "count_rust_i_d_d_e_8c7009ef2464e44f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8c7009ef2464e44f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8c7009ef2464e44f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8c7009ef2464e44f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8c7009ef2464e44f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8c7009ef2464e44f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8c7009ef2464e44f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8c7009ef2464e44f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8c7009ef2464e44f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8c7009ef2464e44f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8c7009ef2464e44f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8c7009ef2464e44f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8c7009ef2464e44f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8c7009ef2464e44f)]
    fn reference_8c7009ef2464e44f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8c7009ef2464e44f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8d6528e5b8ee47b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8D6528E5B8EE47B8,
        GROUP_NAME,
        "count_rust_target_w_debug_release_8d6528e5b8ee47b8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8d6528e5b8ee47b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8d6528e5b8ee47b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8d6528e5b8ee47b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8d6528e5b8ee47b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8d6528e5b8ee47b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8d6528e5b8ee47b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8d6528e5b8ee47b8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8d6528e5b8ee47b8)]
    #[bench::space_run(args = (8usize), setup = setup_native_8d6528e5b8ee47b8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8d6528e5b8ee47b8)]
    #[bench::alternating(args = (10usize), setup = setup_native_8d6528e5b8ee47b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8d6528e5b8ee47b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8d6528e5b8ee47b8)]
    fn native_8d6528e5b8ee47b8(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8d6528e5b8ee47b8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8d6528e5b8ee47b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8D6528E5B8EE47B8,
        GROUP_NAME,
        "count_rust_target_w_debug_release_8d6528e5b8ee47b8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8d6528e5b8ee47b8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8d6528e5b8ee47b8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8d6528e5b8ee47b8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8d6528e5b8ee47b8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8d6528e5b8ee47b8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8d6528e5b8ee47b8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8d6528e5b8ee47b8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8d6528e5b8ee47b8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8d6528e5b8ee47b8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8d6528e5b8ee47b8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8d6528e5b8ee47b8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8d6528e5b8ee47b8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8d6528e5b8ee47b8)]
    fn reference_8d6528e5b8ee47b8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8d6528e5b8ee47b8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_850a4560a09cb04e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_850A4560A09CB04E,
        GROUP_NAME,
        "count_rust_i_stream_s_d_850a4560a09cb04e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_850a4560a09cb04e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_850a4560a09cb04e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_850a4560a09cb04e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_850a4560a09cb04e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_850a4560a09cb04e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_850a4560a09cb04e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_850a4560a09cb04e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_850a4560a09cb04e)]
    #[bench::space_run(args = (8usize), setup = setup_native_850a4560a09cb04e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_850a4560a09cb04e)]
    #[bench::alternating(args = (10usize), setup = setup_native_850a4560a09cb04e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_850a4560a09cb04e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_850a4560a09cb04e)]
    fn native_850a4560a09cb04e(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_850a4560a09cb04e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_850a4560a09cb04e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_850A4560A09CB04E,
        GROUP_NAME,
        "count_rust_i_stream_s_d_850a4560a09cb04e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_850a4560a09cb04e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_850a4560a09cb04e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_850a4560a09cb04e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_850a4560a09cb04e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_850a4560a09cb04e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_850a4560a09cb04e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_850a4560a09cb04e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_850a4560a09cb04e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_850a4560a09cb04e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_850a4560a09cb04e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_850a4560a09cb04e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_850a4560a09cb04e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_850a4560a09cb04e)]
    fn reference_850a4560a09cb04e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_850a4560a09cb04e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f90ca337cbb5276a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F90CA337CBB5276A,
        GROUP_NAME,
        "count_rust_i_stream_s_d_f90ca337cbb5276a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f90ca337cbb5276a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f90ca337cbb5276a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f90ca337cbb5276a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f90ca337cbb5276a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f90ca337cbb5276a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f90ca337cbb5276a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f90ca337cbb5276a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f90ca337cbb5276a)]
    #[bench::space_run(args = (8usize), setup = setup_native_f90ca337cbb5276a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f90ca337cbb5276a)]
    #[bench::alternating(args = (10usize), setup = setup_native_f90ca337cbb5276a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f90ca337cbb5276a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f90ca337cbb5276a)]
    fn native_f90ca337cbb5276a(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f90ca337cbb5276a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f90ca337cbb5276a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F90CA337CBB5276A,
        GROUP_NAME,
        "count_rust_i_stream_s_d_f90ca337cbb5276a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f90ca337cbb5276a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f90ca337cbb5276a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f90ca337cbb5276a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f90ca337cbb5276a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f90ca337cbb5276a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f90ca337cbb5276a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f90ca337cbb5276a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f90ca337cbb5276a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f90ca337cbb5276a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f90ca337cbb5276a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f90ca337cbb5276a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f90ca337cbb5276a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f90ca337cbb5276a)]
    fn reference_f90ca337cbb5276a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f90ca337cbb5276a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ecb44ea80c657325(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ECB44EA80C657325,
        GROUP_NAME,
        "count_rust_i_stream_s_d_ecb44ea80c657325"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ecb44ea80c657325)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ecb44ea80c657325)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ecb44ea80c657325)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ecb44ea80c657325)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ecb44ea80c657325)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ecb44ea80c657325)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ecb44ea80c657325)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ecb44ea80c657325)]
    #[bench::space_run(args = (8usize), setup = setup_native_ecb44ea80c657325)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ecb44ea80c657325)]
    #[bench::alternating(args = (10usize), setup = setup_native_ecb44ea80c657325)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ecb44ea80c657325)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ecb44ea80c657325)]
    fn native_ecb44ea80c657325(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ecb44ea80c657325"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ecb44ea80c657325(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ECB44EA80C657325,
        GROUP_NAME,
        "count_rust_i_stream_s_d_ecb44ea80c657325"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ecb44ea80c657325)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ecb44ea80c657325)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ecb44ea80c657325)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ecb44ea80c657325)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ecb44ea80c657325)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ecb44ea80c657325)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ecb44ea80c657325)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ecb44ea80c657325)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ecb44ea80c657325)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ecb44ea80c657325)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ecb44ea80c657325)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ecb44ea80c657325)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ecb44ea80c657325)]
    fn reference_ecb44ea80c657325(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ecb44ea80c657325"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d2fd36a341ffe889(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D2FD36A341FFE889,
        GROUP_NAME,
        "count_rust_i_a_z_a_d2fd36a341ffe889"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d2fd36a341ffe889)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d2fd36a341ffe889)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d2fd36a341ffe889)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d2fd36a341ffe889)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d2fd36a341ffe889)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d2fd36a341ffe889)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d2fd36a341ffe889)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d2fd36a341ffe889)]
    #[bench::space_run(args = (8usize), setup = setup_native_d2fd36a341ffe889)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d2fd36a341ffe889)]
    #[bench::alternating(args = (10usize), setup = setup_native_d2fd36a341ffe889)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d2fd36a341ffe889)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d2fd36a341ffe889)]
    fn native_d2fd36a341ffe889(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d2fd36a341ffe889"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d2fd36a341ffe889(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D2FD36A341FFE889,
        GROUP_NAME,
        "count_rust_i_a_z_a_d2fd36a341ffe889"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d2fd36a341ffe889)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d2fd36a341ffe889)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d2fd36a341ffe889)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d2fd36a341ffe889)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d2fd36a341ffe889)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d2fd36a341ffe889)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d2fd36a341ffe889)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d2fd36a341ffe889)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d2fd36a341ffe889)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d2fd36a341ffe889)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d2fd36a341ffe889)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d2fd36a341ffe889)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d2fd36a341ffe889)]
    fn reference_d2fd36a341ffe889(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d2fd36a341ffe889"
        );
        std::hint::black_box(result)
    }
    fn setup_native_52d1b5c3b5f35749(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_52D1B5C3B5F35749, GROUP_NAME, "count_rust_w_w_52d1b5c3b5f35749")]
    #[bench::empty(args = (0usize), setup = setup_native_52d1b5c3b5f35749)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_52d1b5c3b5f35749)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_52d1b5c3b5f35749)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_52d1b5c3b5f35749)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_52d1b5c3b5f35749)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_52d1b5c3b5f35749)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_52d1b5c3b5f35749)]
    #[bench::zero_run(args = (7usize), setup = setup_native_52d1b5c3b5f35749)]
    #[bench::space_run(args = (8usize), setup = setup_native_52d1b5c3b5f35749)]
    #[bench::newline_run(args = (9usize), setup = setup_native_52d1b5c3b5f35749)]
    #[bench::alternating(args = (10usize), setup = setup_native_52d1b5c3b5f35749)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_52d1b5c3b5f35749)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_52d1b5c3b5f35749)]
    fn native_52d1b5c3b5f35749(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_52d1b5c3b5f35749"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_52d1b5c3b5f35749(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_52D1B5C3B5F35749,
        GROUP_NAME,
        "count_rust_w_w_52d1b5c3b5f35749"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_52d1b5c3b5f35749)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_52d1b5c3b5f35749)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_52d1b5c3b5f35749)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_52d1b5c3b5f35749)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_52d1b5c3b5f35749)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_52d1b5c3b5f35749)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_52d1b5c3b5f35749)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_52d1b5c3b5f35749)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_52d1b5c3b5f35749)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_52d1b5c3b5f35749)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_52d1b5c3b5f35749)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_52d1b5c3b5f35749)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_52d1b5c3b5f35749)]
    fn reference_52d1b5c3b5f35749(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_52d1b5c3b5f35749"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0007aac84f708381(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0007AAC84F708381,
        GROUP_NAME,
        "count_rust_gs_s_s_0007aac84f708381"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0007aac84f708381)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0007aac84f708381)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0007aac84f708381)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0007aac84f708381)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0007aac84f708381)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0007aac84f708381)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0007aac84f708381)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0007aac84f708381)]
    #[bench::space_run(args = (8usize), setup = setup_native_0007aac84f708381)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0007aac84f708381)]
    #[bench::alternating(args = (10usize), setup = setup_native_0007aac84f708381)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0007aac84f708381)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0007aac84f708381)]
    fn native_0007aac84f708381(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0007aac84f708381"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0007aac84f708381(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0007AAC84F708381,
        GROUP_NAME,
        "count_rust_gs_s_s_0007aac84f708381"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0007aac84f708381)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0007aac84f708381)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0007aac84f708381)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0007aac84f708381)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0007aac84f708381)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0007aac84f708381)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0007aac84f708381)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0007aac84f708381)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0007aac84f708381)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0007aac84f708381)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0007aac84f708381)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0007aac84f708381)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0007aac84f708381)]
    fn reference_0007aac84f708381(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0007aac84f708381"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d2c5a47e92b0b03d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D2C5A47E92B0B03D,
        GROUP_NAME,
        "count_rust_s3_s_s_d2c5a47e92b0b03d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d2c5a47e92b0b03d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d2c5a47e92b0b03d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d2c5a47e92b0b03d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d2c5a47e92b0b03d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d2c5a47e92b0b03d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d2c5a47e92b0b03d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d2c5a47e92b0b03d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d2c5a47e92b0b03d)]
    #[bench::space_run(args = (8usize), setup = setup_native_d2c5a47e92b0b03d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d2c5a47e92b0b03d)]
    #[bench::alternating(args = (10usize), setup = setup_native_d2c5a47e92b0b03d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d2c5a47e92b0b03d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d2c5a47e92b0b03d)]
    fn native_d2c5a47e92b0b03d(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d2c5a47e92b0b03d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d2c5a47e92b0b03d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D2C5A47E92B0B03D,
        GROUP_NAME,
        "count_rust_s3_s_s_d2c5a47e92b0b03d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d2c5a47e92b0b03d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d2c5a47e92b0b03d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d2c5a47e92b0b03d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d2c5a47e92b0b03d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d2c5a47e92b0b03d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d2c5a47e92b0b03d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d2c5a47e92b0b03d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d2c5a47e92b0b03d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d2c5a47e92b0b03d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d2c5a47e92b0b03d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d2c5a47e92b0b03d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d2c5a47e92b0b03d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d2c5a47e92b0b03d)]
    fn reference_d2c5a47e92b0b03d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d2c5a47e92b0b03d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0ad3563a288af95d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0AD3563A288AF95D,
        GROUP_NAME,
        "count_rust_pattern_0ad3563a288af95d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0ad3563a288af95d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0ad3563a288af95d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0ad3563a288af95d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0ad3563a288af95d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0ad3563a288af95d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0ad3563a288af95d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0ad3563a288af95d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0ad3563a288af95d)]
    #[bench::space_run(args = (8usize), setup = setup_native_0ad3563a288af95d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0ad3563a288af95d)]
    #[bench::alternating(args = (10usize), setup = setup_native_0ad3563a288af95d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0ad3563a288af95d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0ad3563a288af95d)]
    fn native_0ad3563a288af95d(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0ad3563a288af95d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0ad3563a288af95d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0AD3563A288AF95D,
        GROUP_NAME,
        "count_rust_pattern_0ad3563a288af95d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0ad3563a288af95d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0ad3563a288af95d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0ad3563a288af95d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0ad3563a288af95d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0ad3563a288af95d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0ad3563a288af95d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0ad3563a288af95d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0ad3563a288af95d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0ad3563a288af95d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0ad3563a288af95d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0ad3563a288af95d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0ad3563a288af95d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0ad3563a288af95d)]
    fn reference_0ad3563a288af95d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0ad3563a288af95d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_447c3a806a581db2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_447C3A806A581DB2,
        GROUP_NAME,
        "count_rust_backtrace_no_d_n_447c3a806a581db2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_447c3a806a581db2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_447c3a806a581db2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_447c3a806a581db2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_447c3a806a581db2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_447c3a806a581db2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_447c3a806a581db2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_447c3a806a581db2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_447c3a806a581db2)]
    #[bench::space_run(args = (8usize), setup = setup_native_447c3a806a581db2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_447c3a806a581db2)]
    #[bench::alternating(args = (10usize), setup = setup_native_447c3a806a581db2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_447c3a806a581db2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_447c3a806a581db2)]
    fn native_447c3a806a581db2(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_447c3a806a581db2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_447c3a806a581db2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_447C3A806A581DB2,
        GROUP_NAME,
        "count_rust_backtrace_no_d_n_447c3a806a581db2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_447c3a806a581db2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_447c3a806a581db2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_447c3a806a581db2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_447c3a806a581db2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_447c3a806a581db2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_447c3a806a581db2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_447c3a806a581db2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_447c3a806a581db2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_447c3a806a581db2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_447c3a806a581db2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_447c3a806a581db2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_447c3a806a581db2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_447c3a806a581db2)]
    fn reference_447c3a806a581db2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_447c3a806a581db2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a1a095f217524fac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A1A095F217524FAC,
        GROUP_NAME,
        "count_rust_a_z_a_za_a1a095f217524fac"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a1a095f217524fac)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a1a095f217524fac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a1a095f217524fac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a1a095f217524fac)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a1a095f217524fac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a1a095f217524fac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a1a095f217524fac)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a1a095f217524fac)]
    #[bench::space_run(args = (8usize), setup = setup_native_a1a095f217524fac)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a1a095f217524fac)]
    #[bench::alternating(args = (10usize), setup = setup_native_a1a095f217524fac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a1a095f217524fac)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a1a095f217524fac)]
    fn native_a1a095f217524fac(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a1a095f217524fac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a1a095f217524fac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A1A095F217524FAC,
        GROUP_NAME,
        "count_rust_a_z_a_za_a1a095f217524fac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a1a095f217524fac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a1a095f217524fac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a1a095f217524fac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a1a095f217524fac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a1a095f217524fac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a1a095f217524fac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a1a095f217524fac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a1a095f217524fac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a1a095f217524fac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a1a095f217524fac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a1a095f217524fac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a1a095f217524fac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a1a095f217524fac)]
    fn reference_a1a095f217524fac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a1a095f217524fac"
        );
        std::hint::black_box(result)
    }
    fn setup_native_075d01866225164a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_075D01866225164A,
        GROUP_NAME,
        "count_rust_linkcode_linkplain_link_see_075d01866225164a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_075d01866225164a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_075d01866225164a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_075d01866225164a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_075d01866225164a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_075d01866225164a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_075d01866225164a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_075d01866225164a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_075d01866225164a)]
    #[bench::space_run(args = (8usize), setup = setup_native_075d01866225164a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_075d01866225164a)]
    #[bench::alternating(args = (10usize), setup = setup_native_075d01866225164a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_075d01866225164a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_075d01866225164a)]
    fn native_075d01866225164a(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_075d01866225164a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_075d01866225164a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_075D01866225164A,
        GROUP_NAME,
        "count_rust_linkcode_linkplain_link_see_075d01866225164a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_075d01866225164a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_075d01866225164a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_075d01866225164a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_075d01866225164a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_075d01866225164a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_075d01866225164a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_075d01866225164a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_075d01866225164a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_075d01866225164a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_075d01866225164a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_075d01866225164a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_075d01866225164a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_075d01866225164a)]
    fn reference_075d01866225164a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_075d01866225164a"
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
                criterion::BenchmarkId::new(NATIVE_847A488BEA270944.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_847a488bea270944(regime);
                    bencher.iter(|| native_847a488bea270944(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_847A488BEA270944.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_847a488bea270944(regime);
                    bencher.iter(|| reference_847a488bea270944(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_84E9ED3D0D131A79.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_84e9ed3d0d131a79(regime);
                    bencher.iter(|| native_84e9ed3d0d131a79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_84E9ED3D0D131A79.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_84e9ed3d0d131a79(regime);
                    bencher.iter(|| reference_84e9ed3d0d131a79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_46D0F8771192EDA6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_46d0f8771192eda6(regime);
                    bencher.iter(|| native_46d0f8771192eda6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_46D0F8771192EDA6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_46d0f8771192eda6(regime);
                    bencher.iter(|| reference_46d0f8771192eda6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_870BD9C07398CACB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_870bd9c07398cacb(regime);
                    bencher.iter(|| native_870bd9c07398cacb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_870BD9C07398CACB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_870bd9c07398cacb(regime);
                    bencher.iter(|| reference_870bd9c07398cacb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4A9674A457D06ECC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4a9674a457d06ecc(regime);
                    bencher.iter(|| native_4a9674a457d06ecc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4A9674A457D06ECC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4a9674a457d06ecc(regime);
                    bencher.iter(|| reference_4a9674a457d06ecc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_46A7BF8998BC55C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_46a7bf8998bc55c8(regime);
                    bencher.iter(|| native_46a7bf8998bc55c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_46A7BF8998BC55C8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_46a7bf8998bc55c8(regime);
                    bencher.iter(|| reference_46a7bf8998bc55c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4DF601E784776C50.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4df601e784776c50(regime);
                    bencher.iter(|| native_4df601e784776c50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4DF601E784776C50.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4df601e784776c50(regime);
                    bencher.iter(|| reference_4df601e784776c50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0E274B374417B053.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0e274b374417b053(regime);
                    bencher.iter(|| native_0e274b374417b053(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0E274B374417B053.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0e274b374417b053(regime);
                    bencher.iter(|| reference_0e274b374417b053(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_011B00E4C41596B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_011b00e4c41596b8(regime);
                    bencher.iter(|| native_011b00e4c41596b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_011B00E4C41596B8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_011b00e4c41596b8(regime);
                    bencher.iter(|| reference_011b00e4c41596b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F4834C62205E47AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f4834c62205e47ad(regime);
                    bencher.iter(|| native_f4834c62205e47ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F4834C62205E47AD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f4834c62205e47ad(regime);
                    bencher.iter(|| reference_f4834c62205e47ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4AB644EB7F1B5793.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4ab644eb7f1b5793(regime);
                    bencher.iter(|| native_4ab644eb7f1b5793(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4AB644EB7F1B5793.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4ab644eb7f1b5793(regime);
                    bencher.iter(|| reference_4ab644eb7f1b5793(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A8E0C4C5D0952282.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a8e0c4c5d0952282(regime);
                    bencher.iter(|| native_a8e0c4c5d0952282(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A8E0C4C5D0952282.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a8e0c4c5d0952282(regime);
                    bencher.iter(|| reference_a8e0c4c5d0952282(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_291BA92E88E3CD2D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_291ba92e88e3cd2d(regime);
                    bencher.iter(|| native_291ba92e88e3cd2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_291BA92E88E3CD2D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_291ba92e88e3cd2d(regime);
                    bencher.iter(|| reference_291ba92e88e3cd2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3DB1D18337CF13A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3db1d18337cf13a4(regime);
                    bencher.iter(|| native_3db1d18337cf13a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3DB1D18337CF13A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3db1d18337cf13a4(regime);
                    bencher.iter(|| reference_3db1d18337cf13a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7730D9DBB1CADD56.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7730d9dbb1cadd56(regime);
                    bencher.iter(|| native_7730d9dbb1cadd56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7730D9DBB1CADD56.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7730d9dbb1cadd56(regime);
                    bencher.iter(|| reference_7730d9dbb1cadd56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7B03B562D0E0813E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7b03b562d0e0813e(regime);
                    bencher.iter(|| native_7b03b562d0e0813e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B03B562D0E0813E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b03b562d0e0813e(regime);
                    bencher.iter(|| reference_7b03b562d0e0813e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1B7B259C1B3CFBC4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1b7b259c1b3cfbc4(regime);
                    bencher.iter(|| native_1b7b259c1b3cfbc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B7B259C1B3CFBC4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b7b259c1b3cfbc4(regime);
                    bencher.iter(|| reference_1b7b259c1b3cfbc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_21B11518F1347EB3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_21b11518f1347eb3(regime);
                    bencher.iter(|| native_21b11518f1347eb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_21B11518F1347EB3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_21b11518f1347eb3(regime);
                    bencher.iter(|| reference_21b11518f1347eb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8F047389FEAFE58C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8f047389feafe58c(regime);
                    bencher.iter(|| native_8f047389feafe58c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8F047389FEAFE58C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8f047389feafe58c(regime);
                    bencher.iter(|| reference_8f047389feafe58c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8C7009EF2464E44F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8c7009ef2464e44f(regime);
                    bencher.iter(|| native_8c7009ef2464e44f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8C7009EF2464E44F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8c7009ef2464e44f(regime);
                    bencher.iter(|| reference_8c7009ef2464e44f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8D6528E5B8EE47B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8d6528e5b8ee47b8(regime);
                    bencher.iter(|| native_8d6528e5b8ee47b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8D6528E5B8EE47B8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8d6528e5b8ee47b8(regime);
                    bencher.iter(|| reference_8d6528e5b8ee47b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_850A4560A09CB04E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_850a4560a09cb04e(regime);
                    bencher.iter(|| native_850a4560a09cb04e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_850A4560A09CB04E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_850a4560a09cb04e(regime);
                    bencher.iter(|| reference_850a4560a09cb04e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F90CA337CBB5276A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f90ca337cbb5276a(regime);
                    bencher.iter(|| native_f90ca337cbb5276a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F90CA337CBB5276A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f90ca337cbb5276a(regime);
                    bencher.iter(|| reference_f90ca337cbb5276a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ECB44EA80C657325.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ecb44ea80c657325(regime);
                    bencher.iter(|| native_ecb44ea80c657325(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ECB44EA80C657325.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ecb44ea80c657325(regime);
                    bencher.iter(|| reference_ecb44ea80c657325(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D2FD36A341FFE889.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d2fd36a341ffe889(regime);
                    bencher.iter(|| native_d2fd36a341ffe889(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D2FD36A341FFE889.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d2fd36a341ffe889(regime);
                    bencher.iter(|| reference_d2fd36a341ffe889(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_52D1B5C3B5F35749.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_52d1b5c3b5f35749(regime);
                    bencher.iter(|| native_52d1b5c3b5f35749(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_52D1B5C3B5F35749.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_52d1b5c3b5f35749(regime);
                    bencher.iter(|| reference_52d1b5c3b5f35749(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0007AAC84F708381.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0007aac84f708381(regime);
                    bencher.iter(|| native_0007aac84f708381(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0007AAC84F708381.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0007aac84f708381(regime);
                    bencher.iter(|| reference_0007aac84f708381(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D2C5A47E92B0B03D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d2c5a47e92b0b03d(regime);
                    bencher.iter(|| native_d2c5a47e92b0b03d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D2C5A47E92B0B03D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d2c5a47e92b0b03d(regime);
                    bencher.iter(|| reference_d2c5a47e92b0b03d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0AD3563A288AF95D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0ad3563a288af95d(regime);
                    bencher.iter(|| native_0ad3563a288af95d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0AD3563A288AF95D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0ad3563a288af95d(regime);
                    bencher.iter(|| reference_0ad3563a288af95d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_447C3A806A581DB2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_447c3a806a581db2(regime);
                    bencher.iter(|| native_447c3a806a581db2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_447C3A806A581DB2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_447c3a806a581db2(regime);
                    bencher.iter(|| reference_447c3a806a581db2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A1A095F217524FAC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a1a095f217524fac(regime);
                    bencher.iter(|| native_a1a095f217524fac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A1A095F217524FAC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a1a095f217524fac(regime);
                    bencher.iter(|| reference_a1a095f217524fac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_075D01866225164A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_075d01866225164a(regime);
                    bencher.iter(|| native_075d01866225164a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_075D01866225164A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_075d01866225164a(regime);
                    bencher.iter(|| reference_075d01866225164a(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_847A488BEA270944 , REFERENCE_847A488BEA270944 , NATIVE_84E9ED3D0D131A79 , REFERENCE_84E9ED3D0D131A79 , NATIVE_46D0F8771192EDA6 , REFERENCE_46D0F8771192EDA6 , NATIVE_870BD9C07398CACB , REFERENCE_870BD9C07398CACB , NATIVE_4A9674A457D06ECC , REFERENCE_4A9674A457D06ECC , NATIVE_46A7BF8998BC55C8 , REFERENCE_46A7BF8998BC55C8 , NATIVE_4DF601E784776C50 , REFERENCE_4DF601E784776C50 , NATIVE_0E274B374417B053 , REFERENCE_0E274B374417B053 , NATIVE_011B00E4C41596B8 , REFERENCE_011B00E4C41596B8 , NATIVE_F4834C62205E47AD , REFERENCE_F4834C62205E47AD , NATIVE_4AB644EB7F1B5793 , REFERENCE_4AB644EB7F1B5793 , NATIVE_A8E0C4C5D0952282 , REFERENCE_A8E0C4C5D0952282 , NATIVE_291BA92E88E3CD2D , REFERENCE_291BA92E88E3CD2D , NATIVE_3DB1D18337CF13A4 , REFERENCE_3DB1D18337CF13A4 , NATIVE_7730D9DBB1CADD56 , REFERENCE_7730D9DBB1CADD56 , NATIVE_7B03B562D0E0813E , REFERENCE_7B03B562D0E0813E , NATIVE_1B7B259C1B3CFBC4 , REFERENCE_1B7B259C1B3CFBC4 , NATIVE_21B11518F1347EB3 , REFERENCE_21B11518F1347EB3 , NATIVE_8F047389FEAFE58C , REFERENCE_8F047389FEAFE58C , NATIVE_8C7009EF2464E44F , REFERENCE_8C7009EF2464E44F , NATIVE_8D6528E5B8EE47B8 , REFERENCE_8D6528E5B8EE47B8 , NATIVE_850A4560A09CB04E , REFERENCE_850A4560A09CB04E , NATIVE_F90CA337CBB5276A , REFERENCE_F90CA337CBB5276A , NATIVE_ECB44EA80C657325 , REFERENCE_ECB44EA80C657325 , NATIVE_D2FD36A341FFE889 , REFERENCE_D2FD36A341FFE889 , NATIVE_52D1B5C3B5F35749 , REFERENCE_52D1B5C3B5F35749 , NATIVE_0007AAC84F708381 , REFERENCE_0007AAC84F708381 , NATIVE_D2C5A47E92B0B03D , REFERENCE_D2C5A47E92B0B03D , NATIVE_0AD3563A288AF95D , REFERENCE_0AD3563A288AF95D , NATIVE_447C3A806A581DB2 , REFERENCE_447C3A806A581DB2 , NATIVE_A1A095F217524FAC , REFERENCE_A1A095F217524FAC , NATIVE_075D01866225164A , REFERENCE_075D01866225164A] , } , } ,);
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
