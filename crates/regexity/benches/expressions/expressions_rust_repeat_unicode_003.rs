//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_repeat_unicode_003";
regexity::regex!(Native0, "android(\\d+)", dialect = Rust);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native1, "\\[\\[([^\\]|]+)", dialect = Rust);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native2, "Web UI available at (.+)", dialect = Rust);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "/album/(\\d+)", dialect = Rust);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "\\+(\\d+)", dialect = Rust);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "exec (\\w+).+\\$0.+\\$@", dialect = Rust);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "uv ([\\w\\.]+).*", dialect = Rust);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native7, "pip ([\\w\\.]+).*", dialect = Rust);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "https://([^/]+)\\.atlassian\\.net/browse/([A-Z]+-\\d+)",
    dialect = Rust
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "git@([^:]+):([^\\s'\"]+)", dialect = Rust);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Native10, "\", line (\\d+), column (\\d+)", dialect = Rust);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Native11, "bytes=(\\d+)-(\\d+)", dialect = Rust);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "#L(\\d+):(\\d+)", dialect = Rust);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "Suites: completed (\\d+), aborted (\\d+)",
    dialect = Rust
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Native14, "<(\\d+):(\\d+)[:.](\\d+)>", dialect = Rust);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Native15, "\\[(\\d+):(\\d+)[:.](\\d+)\\]", dialect = Rust);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Native16,
    "Tests: succeeded (\\d+), failed (\\d+), canceled (\\d+), ignored (\\d+), pending (\\d+)",
    dialect = Rust
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Native17,
    "tuples: (\\d+) removed, (\\d+) remain, (\\d+) are dead but not yet removable",
    dialect = Rust
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Native18,
    "WAL usage: (\\d+) records, (\\d+) full page images, (\\d+) bytes",
    dialect = Rust
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Native19,
    "@\\[([^\\]]+)\\]\\(([^:]+):([^)]+)\\)",
    dialect = Rust
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Native20,
    "frozen: (\\d+) pages from table \\(([\\d.]+)% of total\\) had (\\d+) tuples frozen",
    dialect = Rust
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Native21,
    "system usage: CPU: user: ([\\d.]+) s, system: ([\\d.]+) s, elapsed: ([\\d.]+) s",
    dialect = Rust
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Native22,
    "Query (\\d+) avg time: ([\\d.]+) ms",
    dialect = Rust
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "pages: (\\d+) removed, (\\d+) remain",
    dialect = Rust
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Native24,
    "\\\\ExecuteMetaData\\[([^\\]]+)\\]\\{([^}]+)\\}",
    dialect = Rust
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Native25,
    "avg read rate: ([\\d.]+) MB/s, avg write rate: ([\\d.]+) MB/s",
    dialect = Rust
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Native26, "\\[(\\d+):(\\d+)\\]", dialect = Rust);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Native27, "run\\(([^()]+)\\)", dialect = Rust);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Native28, "\\$_(\\d+)_\\$", dialect = Rust);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Native29, "\"title\":\"([^\"]+)\"", dialect = Rust);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Native30, "\\{([^{}]+)\\}", dialect = Rust);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Native31, "\\[`([^`\\]]+)`\\]", dialect = Rust);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 13062usize,
        id: "c1e49ae6f39302b4",
        pattern: "android(\\d+)",
        engine: "Rust regex",
        url: "https://github.com/PyO3/maturin/blob/479658ad9bce22c6e4955b2e47182111c166e37c/src/target/platform_tag.rs#L453",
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
        index: 14422usize,
        id: "d413ff76cdca3e8a",
        pattern: "\\[\\[([^\\]|]+)",
        engine: "Rust regex",
        url: "https://github.com/polite0803/AxAgent/blob/992947dfc3b72155d8cc64b83b474bd908381290/src-tauri/crates/agent/src/lint_checker.rs#L336",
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
        index: 14020usize,
        id: "d8c655d3dbce51bf",
        pattern: "Web UI available at (.+)",
        engine: "Rust regex",
        url: "https://github.com/microsoft/vscode/blob/cd429513258458bcbe37b17fe714874197fe2adf/cli/src/tunnels/code_server.rs#L45",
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
        index: 14644usize,
        id: "e46c9741724ce8c6",
        pattern: "/album/(\\d+)",
        engine: "Rust regex",
        url: "https://github.com/twofolp/tucus-playes/blob/4229fa7b53a7f648418adc5487c7344326345de6/src-tauri/src/lib.rs#L3273",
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
        index: 14455usize,
        id: "e51af9c4042f4f50",
        pattern: "\\+(\\d+)",
        engine: "Rust regex",
        url: "https://github.com/diegonmarcos/cloud-u-containers/blob/df3825f078ebc0c0c3ff0747ec65d3afc00a716b/user-ai_my-ai-api/src/code/vendor/headroom/crates/headroom-core/src/transforms/diff_compressor.rs#L623",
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
        index: 13252usize,
        id: "d8941b726a24fb2b",
        pattern: "exec (\\w+).+\\$0.+\\$@",
        engine: "Rust regex",
        url: "https://github.com/monkslc/hyperpolyglot/blob/a55a3b58eaed09b4314ef93d78e50a80cfec36f4/src/detectors/interpreters.rs#L36",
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
        index: 13865usize,
        id: "62bb3ecf72f7503b",
        pattern: "uv ([\\w\\.]+).*",
        engine: "Rust regex",
        url: "https://github.com/PyO3/maturin/blob/479658ad9bce22c6e4955b2e47182111c166e37c/src/develop/install_backend.rs#L52",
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
        index: 13640usize,
        id: "f061b0d28d94944f",
        pattern: "pip ([\\w\\.]+).*",
        engine: "Rust regex",
        url: "https://github.com/PyO3/maturin/blob/479658ad9bce22c6e4955b2e47182111c166e37c/src/develop/install_backend.rs#L51",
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
        index: 14361usize,
        id: "c55bf32b96819896",
        pattern: "https://([^/]+)\\.atlassian\\.net/browse/([A-Z]+-\\d+)",
        engine: "Rust regex",
        url: "https://github.com/CortexLM/cortex-code/blob/7954d0218faf6f26aa84df0f6d8b09ea9f2e5ac9/src/cortex-engine/src/jira/client.rs#L30",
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
        index: 14157usize,
        id: "148e4a76c2411bd7",
        pattern: "git@([^:]+):([^\\s'\"]+)",
        engine: "Rust regex",
        url: "https://github.com/aaif-goose/goose/blob/8ae4e4ba02836529790f47109b8785e8b42843a7/crates/goose/src/security/egress_inspector.rs#L67",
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
        index: 14184usize,
        id: "64e481d200b0b751",
        pattern: "\", line (\\d+), column (\\d+)",
        engine: "Rust regex",
        url: "https://github.com/warpdotdev/warp/blob/066ec71b736fc3755e29f58f733deadbdac3d1af/crates/warp_util/src/path.rs#L59",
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
        index: 13131usize,
        id: "742bba1feb7881e8",
        pattern: "bytes=(\\d+)-(\\d+)",
        engine: "Rust regex",
        url: "https://github.com/facebook/sapling/blob/ec5a6d75a0f6cccccdeeb78195281fcc4b532f93/eden/mononoke/servers/lfs/lfs_server/src/download.rs#L81",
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
        index: 14188usize,
        id: "b9f806d08ee00c38",
        pattern: "#L(\\d+):(\\d+)",
        engine: "Rust regex",
        url: "https://github.com/warpdotdev/warp/blob/066ec71b736fc3755e29f58f733deadbdac3d1af/crates/warp_util/src/path.rs#L63",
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
        index: 14206usize,
        id: "fbdd960638ff0dc6",
        pattern: "Suites: completed (\\d+), aborted (\\d+)",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/scala/sbt_cmd.rs#L28",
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
        index: 14632usize,
        id: "0f667af49d1dce09",
        pattern: "<(\\d+):(\\d+)[:.](\\d+)>",
        engine: "Rust regex",
        url: "https://github.com/twofolp/tucus-playes/blob/4229fa7b53a7f648418adc5487c7344326345de6/src-tauri/src/lib.rs#L866",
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
        index: 14630usize,
        id: "f25bedabca5e1b75",
        pattern: "\\[(\\d+):(\\d+)[:.](\\d+)\\]",
        engine: "Rust regex",
        url: "https://github.com/twofolp/tucus-playes/blob/4229fa7b53a7f648418adc5487c7344326345de6/src-tauri/src/lib.rs#L863",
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
        index: 14204usize,
        id: "d59ddc0ae80cb722",
        pattern: "Tests: succeeded (\\d+), failed (\\d+), canceled (\\d+), ignored (\\d+), pending (\\d+)",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/scala/sbt_cmd.rs#L11",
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
        index: 14235usize,
        id: "0114ac9a77c7dac1",
        pattern: "tuples: (\\d+) removed, (\\d+) remain, (\\d+) are dead but not yet removable",
        engine: "Rust regex",
        url: "https://github.com/PostHog/posthog/blob/bb9b07e671770c3fca26b2f1cc52a7a9000be94d/rust/pgcollector/src/logs/parse.rs#L315",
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
        index: 14239usize,
        id: "57c11d8fcd11c27d",
        pattern: "WAL usage: (\\d+) records, (\\d+) full page images, (\\d+) bytes",
        engine: "Rust regex",
        url: "https://github.com/PostHog/posthog/blob/bb9b07e671770c3fca26b2f1cc52a7a9000be94d/rust/pgcollector/src/logs/parse.rs#L326",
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
        index: 14700usize,
        id: "8bdb2a12189cd29e",
        pattern: "@\\[([^\\]]+)\\]\\(([^:]+):([^)]+)\\)",
        engine: "Rust regex",
        url: "https://github.com/fastrepl/anarlog/blob/e0aa54afec9ac32215758b0b5ecea2ab3cd5f43b/crates/buffer/src/lib.rs#L92",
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
        index: 14241usize,
        id: "b6e3c2e6bc48dd80",
        pattern: "frozen: (\\d+) pages from table \\(([\\d.]+)% of total\\) had (\\d+) tuples frozen",
        engine: "Rust regex",
        url: "https://github.com/PostHog/posthog/blob/bb9b07e671770c3fca26b2f1cc52a7a9000be94d/rust/pgcollector/src/logs/parse.rs#L335",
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
        index: 14240usize,
        id: "db8ee0a070f2ef20",
        pattern: "system usage: CPU: user: ([\\d.]+) s, system: ([\\d.]+) s, elapsed: ([\\d.]+) s",
        engine: "Rust regex",
        url: "https://github.com/PostHog/posthog/blob/bb9b07e671770c3fca26b2f1cc52a7a9000be94d/rust/pgcollector/src/logs/parse.rs#L329",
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
        index: 14370usize,
        id: "3fb1ab1045b686ee",
        pattern: "Query (\\d+) avg time: ([\\d.]+) ms",
        engine: "Rust regex",
        url: "https://github.com/apache/datafusion-sandbox/blob/5b4507c1bb0b711f150351d34e184ad7dd64f9e6/benchmarks/src/bin/mem_profile.rs#L230",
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
        index: 14234usize,
        id: "4b4acef7361888fb",
        pattern: "pages: (\\d+) removed, (\\d+) remain",
        engine: "Rust regex",
        url: "https://github.com/PostHog/posthog/blob/bb9b07e671770c3fca26b2f1cc52a7a9000be94d/rust/pgcollector/src/logs/parse.rs#L313",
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
        index: 14428usize,
        id: "5f15eefa74817721",
        pattern: "\\\\ExecuteMetaData\\[([^\\]]+)\\]\\{([^}]+)\\}",
        engine: "Rust regex",
        url: "https://github.com/hmarquer/zetteltex/blob/83a0d3fffb99c6a9afff5025e1e8df0deccd204d/crates/zetteltex-cli/src/export.rs#L378",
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
        index: 14237usize,
        id: "8f6973c13433df52",
        pattern: "avg read rate: ([\\d.]+) MB/s, avg write rate: ([\\d.]+) MB/s",
        engine: "Rust regex",
        url: "https://github.com/PostHog/posthog/blob/bb9b07e671770c3fca26b2f1cc52a7a9000be94d/rust/pgcollector/src/logs/parse.rs#L320",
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
        index: 14631usize,
        id: "d136c119f53b0311",
        pattern: "\\[(\\d+):(\\d+)\\]",
        engine: "Rust regex",
        url: "https://github.com/twofolp/tucus-playes/blob/4229fa7b53a7f648418adc5487c7344326345de6/src-tauri/src/lib.rs#L864",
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
        index: 13712usize,
        id: "0e0fb0a6e9e451d4",
        pattern: "run\\(([^()]+)\\)",
        engine: "Rust regex",
        url: "https://github.com/raphamorim/rio/blob/9f03e682abac2bd17504bed0973dd1801310d3c4/frontends/rioterm/src/bindings/mod.rs#L290",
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
        index: 14854usize,
        id: "0f15367951c0e353",
        pattern: "\\$_(\\d+)_\\$",
        engine: "Rust regex",
        url: "https://github.com/ezeslucky/axis/blob/6a0ae89cf5171140e9009ff7ffa93e28361c75a8/rust/cubesqlplanner/cubesqlplanner/src/planner/params_allocator.rs#L9",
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
        index: 14639usize,
        id: "0fda0cf41f8e1cff",
        pattern: "\"title\":\"([^\"]+)\"",
        engine: "Rust regex",
        url: "https://github.com/twofolp/tucus-playes/blob/4229fa7b53a7f648418adc5487c7344326345de6/src-tauri/src/lib.rs#L3267",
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
        index: 14755usize,
        id: "1431deed5e6d29bb",
        pattern: "\\{([^{}]+)\\}",
        engine: "Rust regex",
        url: "https://github.com/jedarden/NEEDLE/blob/ca6e10969dac18e6d12625979508f112177c472f/src/bead_store/backend.rs#L287",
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
        index: 14605usize,
        id: "14cc8f036aa38286",
        pattern: "\\[`([^`\\]]+)`\\]",
        engine: "Rust regex",
        url: "https://github.com/microsoft/ox-tools/blob/95089c509ae50e028cb16406b07809f084150a42/crates/cargo-aprz-lib/src/facts/docs/calc_metrics.rs#L21",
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
    fn setup_native_c1e49ae6f39302b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C1E49AE6F39302B4,
        GROUP_NAME,
        "count_rust_android_d_c1e49ae6f39302b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c1e49ae6f39302b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c1e49ae6f39302b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c1e49ae6f39302b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c1e49ae6f39302b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c1e49ae6f39302b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c1e49ae6f39302b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c1e49ae6f39302b4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c1e49ae6f39302b4)]
    #[bench::space_run(args = (8usize), setup = setup_native_c1e49ae6f39302b4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c1e49ae6f39302b4)]
    #[bench::alternating(args = (10usize), setup = setup_native_c1e49ae6f39302b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c1e49ae6f39302b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c1e49ae6f39302b4)]
    fn native_c1e49ae6f39302b4(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c1e49ae6f39302b4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c1e49ae6f39302b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C1E49AE6F39302B4,
        GROUP_NAME,
        "count_rust_android_d_c1e49ae6f39302b4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c1e49ae6f39302b4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c1e49ae6f39302b4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c1e49ae6f39302b4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c1e49ae6f39302b4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c1e49ae6f39302b4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c1e49ae6f39302b4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c1e49ae6f39302b4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c1e49ae6f39302b4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c1e49ae6f39302b4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c1e49ae6f39302b4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c1e49ae6f39302b4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c1e49ae6f39302b4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c1e49ae6f39302b4)]
    fn reference_c1e49ae6f39302b4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c1e49ae6f39302b4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d413ff76cdca3e8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D413FF76CDCA3E8A,
        GROUP_NAME,
        "count_rust_pattern_d413ff76cdca3e8a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d413ff76cdca3e8a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d413ff76cdca3e8a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d413ff76cdca3e8a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d413ff76cdca3e8a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d413ff76cdca3e8a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d413ff76cdca3e8a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d413ff76cdca3e8a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d413ff76cdca3e8a)]
    #[bench::space_run(args = (8usize), setup = setup_native_d413ff76cdca3e8a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d413ff76cdca3e8a)]
    #[bench::alternating(args = (10usize), setup = setup_native_d413ff76cdca3e8a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d413ff76cdca3e8a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d413ff76cdca3e8a)]
    fn native_d413ff76cdca3e8a(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d413ff76cdca3e8a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d413ff76cdca3e8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D413FF76CDCA3E8A,
        GROUP_NAME,
        "count_rust_pattern_d413ff76cdca3e8a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d413ff76cdca3e8a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d413ff76cdca3e8a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d413ff76cdca3e8a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d413ff76cdca3e8a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d413ff76cdca3e8a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d413ff76cdca3e8a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d413ff76cdca3e8a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d413ff76cdca3e8a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d413ff76cdca3e8a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d413ff76cdca3e8a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d413ff76cdca3e8a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d413ff76cdca3e8a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d413ff76cdca3e8a)]
    fn reference_d413ff76cdca3e8a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d413ff76cdca3e8a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d8c655d3dbce51bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D8C655D3DBCE51BF,
        GROUP_NAME,
        "count_rust_web_ui_available_at_d8c655d3dbce51bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d8c655d3dbce51bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d8c655d3dbce51bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d8c655d3dbce51bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d8c655d3dbce51bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d8c655d3dbce51bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d8c655d3dbce51bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d8c655d3dbce51bf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d8c655d3dbce51bf)]
    #[bench::space_run(args = (8usize), setup = setup_native_d8c655d3dbce51bf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d8c655d3dbce51bf)]
    #[bench::alternating(args = (10usize), setup = setup_native_d8c655d3dbce51bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d8c655d3dbce51bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d8c655d3dbce51bf)]
    fn native_d8c655d3dbce51bf(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d8c655d3dbce51bf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d8c655d3dbce51bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D8C655D3DBCE51BF,
        GROUP_NAME,
        "count_rust_web_ui_available_at_d8c655d3dbce51bf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d8c655d3dbce51bf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d8c655d3dbce51bf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d8c655d3dbce51bf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d8c655d3dbce51bf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d8c655d3dbce51bf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d8c655d3dbce51bf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d8c655d3dbce51bf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d8c655d3dbce51bf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d8c655d3dbce51bf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d8c655d3dbce51bf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d8c655d3dbce51bf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d8c655d3dbce51bf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d8c655d3dbce51bf)]
    fn reference_d8c655d3dbce51bf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d8c655d3dbce51bf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e46c9741724ce8c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E46C9741724CE8C6,
        GROUP_NAME,
        "count_rust_album_d_e46c9741724ce8c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e46c9741724ce8c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e46c9741724ce8c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e46c9741724ce8c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e46c9741724ce8c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e46c9741724ce8c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e46c9741724ce8c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e46c9741724ce8c6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e46c9741724ce8c6)]
    #[bench::space_run(args = (8usize), setup = setup_native_e46c9741724ce8c6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e46c9741724ce8c6)]
    #[bench::alternating(args = (10usize), setup = setup_native_e46c9741724ce8c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e46c9741724ce8c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e46c9741724ce8c6)]
    fn native_e46c9741724ce8c6(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e46c9741724ce8c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e46c9741724ce8c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E46C9741724CE8C6,
        GROUP_NAME,
        "count_rust_album_d_e46c9741724ce8c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e46c9741724ce8c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e46c9741724ce8c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e46c9741724ce8c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e46c9741724ce8c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e46c9741724ce8c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e46c9741724ce8c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e46c9741724ce8c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e46c9741724ce8c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e46c9741724ce8c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e46c9741724ce8c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e46c9741724ce8c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e46c9741724ce8c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e46c9741724ce8c6)]
    fn reference_e46c9741724ce8c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e46c9741724ce8c6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e51af9c4042f4f50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_E51AF9C4042F4F50, GROUP_NAME, "count_rust_d_e51af9c4042f4f50")]
    #[bench::empty(args = (0usize), setup = setup_native_e51af9c4042f4f50)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e51af9c4042f4f50)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e51af9c4042f4f50)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e51af9c4042f4f50)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e51af9c4042f4f50)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e51af9c4042f4f50)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e51af9c4042f4f50)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e51af9c4042f4f50)]
    #[bench::space_run(args = (8usize), setup = setup_native_e51af9c4042f4f50)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e51af9c4042f4f50)]
    #[bench::alternating(args = (10usize), setup = setup_native_e51af9c4042f4f50)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e51af9c4042f4f50)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e51af9c4042f4f50)]
    fn native_e51af9c4042f4f50(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e51af9c4042f4f50"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e51af9c4042f4f50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E51AF9C4042F4F50,
        GROUP_NAME,
        "count_rust_d_e51af9c4042f4f50"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e51af9c4042f4f50)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e51af9c4042f4f50)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e51af9c4042f4f50)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e51af9c4042f4f50)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e51af9c4042f4f50)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e51af9c4042f4f50)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e51af9c4042f4f50)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e51af9c4042f4f50)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e51af9c4042f4f50)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e51af9c4042f4f50)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e51af9c4042f4f50)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e51af9c4042f4f50)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e51af9c4042f4f50)]
    fn reference_e51af9c4042f4f50(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e51af9c4042f4f50"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d8941b726a24fb2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D8941B726A24FB2B,
        GROUP_NAME,
        "count_rust_exec_w_0_d8941b726a24fb2b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d8941b726a24fb2b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d8941b726a24fb2b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d8941b726a24fb2b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d8941b726a24fb2b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d8941b726a24fb2b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d8941b726a24fb2b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d8941b726a24fb2b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d8941b726a24fb2b)]
    #[bench::space_run(args = (8usize), setup = setup_native_d8941b726a24fb2b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d8941b726a24fb2b)]
    #[bench::alternating(args = (10usize), setup = setup_native_d8941b726a24fb2b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d8941b726a24fb2b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d8941b726a24fb2b)]
    fn native_d8941b726a24fb2b(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d8941b726a24fb2b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d8941b726a24fb2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D8941B726A24FB2B,
        GROUP_NAME,
        "count_rust_exec_w_0_d8941b726a24fb2b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d8941b726a24fb2b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d8941b726a24fb2b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d8941b726a24fb2b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d8941b726a24fb2b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d8941b726a24fb2b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d8941b726a24fb2b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d8941b726a24fb2b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d8941b726a24fb2b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d8941b726a24fb2b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d8941b726a24fb2b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d8941b726a24fb2b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d8941b726a24fb2b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d8941b726a24fb2b)]
    fn reference_d8941b726a24fb2b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d8941b726a24fb2b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_62bb3ecf72f7503b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_62BB3ECF72F7503B,
        GROUP_NAME,
        "count_rust_uv_w_62bb3ecf72f7503b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_62bb3ecf72f7503b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_62bb3ecf72f7503b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_62bb3ecf72f7503b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_62bb3ecf72f7503b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_62bb3ecf72f7503b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_62bb3ecf72f7503b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_62bb3ecf72f7503b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_62bb3ecf72f7503b)]
    #[bench::space_run(args = (8usize), setup = setup_native_62bb3ecf72f7503b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_62bb3ecf72f7503b)]
    #[bench::alternating(args = (10usize), setup = setup_native_62bb3ecf72f7503b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_62bb3ecf72f7503b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_62bb3ecf72f7503b)]
    fn native_62bb3ecf72f7503b(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_62bb3ecf72f7503b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_62bb3ecf72f7503b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_62BB3ECF72F7503B,
        GROUP_NAME,
        "count_rust_uv_w_62bb3ecf72f7503b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_62bb3ecf72f7503b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_62bb3ecf72f7503b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_62bb3ecf72f7503b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_62bb3ecf72f7503b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_62bb3ecf72f7503b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_62bb3ecf72f7503b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_62bb3ecf72f7503b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_62bb3ecf72f7503b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_62bb3ecf72f7503b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_62bb3ecf72f7503b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_62bb3ecf72f7503b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_62bb3ecf72f7503b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_62bb3ecf72f7503b)]
    fn reference_62bb3ecf72f7503b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_62bb3ecf72f7503b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f061b0d28d94944f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F061B0D28D94944F,
        GROUP_NAME,
        "count_rust_pip_w_f061b0d28d94944f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f061b0d28d94944f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f061b0d28d94944f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f061b0d28d94944f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f061b0d28d94944f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f061b0d28d94944f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f061b0d28d94944f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f061b0d28d94944f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f061b0d28d94944f)]
    #[bench::space_run(args = (8usize), setup = setup_native_f061b0d28d94944f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f061b0d28d94944f)]
    #[bench::alternating(args = (10usize), setup = setup_native_f061b0d28d94944f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f061b0d28d94944f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f061b0d28d94944f)]
    fn native_f061b0d28d94944f(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f061b0d28d94944f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f061b0d28d94944f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F061B0D28D94944F,
        GROUP_NAME,
        "count_rust_pip_w_f061b0d28d94944f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f061b0d28d94944f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f061b0d28d94944f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f061b0d28d94944f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f061b0d28d94944f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f061b0d28d94944f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f061b0d28d94944f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f061b0d28d94944f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f061b0d28d94944f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f061b0d28d94944f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f061b0d28d94944f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f061b0d28d94944f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f061b0d28d94944f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f061b0d28d94944f)]
    fn reference_f061b0d28d94944f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f061b0d28d94944f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c55bf32b96819896(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C55BF32B96819896,
        GROUP_NAME,
        "count_rust_https_atlassian_net_browse_c55bf32b96819896"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c55bf32b96819896)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c55bf32b96819896)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c55bf32b96819896)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c55bf32b96819896)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c55bf32b96819896)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c55bf32b96819896)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c55bf32b96819896)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c55bf32b96819896)]
    #[bench::space_run(args = (8usize), setup = setup_native_c55bf32b96819896)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c55bf32b96819896)]
    #[bench::alternating(args = (10usize), setup = setup_native_c55bf32b96819896)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c55bf32b96819896)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c55bf32b96819896)]
    fn native_c55bf32b96819896(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c55bf32b96819896"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c55bf32b96819896(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C55BF32B96819896,
        GROUP_NAME,
        "count_rust_https_atlassian_net_browse_c55bf32b96819896"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c55bf32b96819896)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c55bf32b96819896)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c55bf32b96819896)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c55bf32b96819896)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c55bf32b96819896)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c55bf32b96819896)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c55bf32b96819896)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c55bf32b96819896)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c55bf32b96819896)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c55bf32b96819896)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c55bf32b96819896)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c55bf32b96819896)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c55bf32b96819896)]
    fn reference_c55bf32b96819896(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c55bf32b96819896"
        );
        std::hint::black_box(result)
    }
    fn setup_native_148e4a76c2411bd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_148E4A76C2411BD7,
        GROUP_NAME,
        "count_rust_git_s_148e4a76c2411bd7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_148e4a76c2411bd7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_148e4a76c2411bd7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_148e4a76c2411bd7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_148e4a76c2411bd7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_148e4a76c2411bd7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_148e4a76c2411bd7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_148e4a76c2411bd7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_148e4a76c2411bd7)]
    #[bench::space_run(args = (8usize), setup = setup_native_148e4a76c2411bd7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_148e4a76c2411bd7)]
    #[bench::alternating(args = (10usize), setup = setup_native_148e4a76c2411bd7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_148e4a76c2411bd7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_148e4a76c2411bd7)]
    fn native_148e4a76c2411bd7(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_148e4a76c2411bd7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_148e4a76c2411bd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_148E4A76C2411BD7,
        GROUP_NAME,
        "count_rust_git_s_148e4a76c2411bd7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_148e4a76c2411bd7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_148e4a76c2411bd7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_148e4a76c2411bd7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_148e4a76c2411bd7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_148e4a76c2411bd7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_148e4a76c2411bd7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_148e4a76c2411bd7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_148e4a76c2411bd7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_148e4a76c2411bd7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_148e4a76c2411bd7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_148e4a76c2411bd7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_148e4a76c2411bd7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_148e4a76c2411bd7)]
    fn reference_148e4a76c2411bd7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_148e4a76c2411bd7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_64e481d200b0b751(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_64E481D200B0B751,
        GROUP_NAME,
        "count_rust_line_d_column_d_64e481d200b0b751"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_64e481d200b0b751)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_64e481d200b0b751)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_64e481d200b0b751)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_64e481d200b0b751)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_64e481d200b0b751)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_64e481d200b0b751)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_64e481d200b0b751)]
    #[bench::zero_run(args = (7usize), setup = setup_native_64e481d200b0b751)]
    #[bench::space_run(args = (8usize), setup = setup_native_64e481d200b0b751)]
    #[bench::newline_run(args = (9usize), setup = setup_native_64e481d200b0b751)]
    #[bench::alternating(args = (10usize), setup = setup_native_64e481d200b0b751)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_64e481d200b0b751)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_64e481d200b0b751)]
    fn native_64e481d200b0b751(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_64e481d200b0b751"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_64e481d200b0b751(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_64E481D200B0B751,
        GROUP_NAME,
        "count_rust_line_d_column_d_64e481d200b0b751"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_64e481d200b0b751)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_64e481d200b0b751)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_64e481d200b0b751)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_64e481d200b0b751)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_64e481d200b0b751)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_64e481d200b0b751)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_64e481d200b0b751)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_64e481d200b0b751)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_64e481d200b0b751)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_64e481d200b0b751)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_64e481d200b0b751)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_64e481d200b0b751)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_64e481d200b0b751)]
    fn reference_64e481d200b0b751(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_64e481d200b0b751"
        );
        std::hint::black_box(result)
    }
    fn setup_native_742bba1feb7881e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_742BBA1FEB7881E8,
        GROUP_NAME,
        "count_rust_bytes_d_d_742bba1feb7881e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_742bba1feb7881e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_742bba1feb7881e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_742bba1feb7881e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_742bba1feb7881e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_742bba1feb7881e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_742bba1feb7881e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_742bba1feb7881e8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_742bba1feb7881e8)]
    #[bench::space_run(args = (8usize), setup = setup_native_742bba1feb7881e8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_742bba1feb7881e8)]
    #[bench::alternating(args = (10usize), setup = setup_native_742bba1feb7881e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_742bba1feb7881e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_742bba1feb7881e8)]
    fn native_742bba1feb7881e8(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_742bba1feb7881e8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_742bba1feb7881e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_742BBA1FEB7881E8,
        GROUP_NAME,
        "count_rust_bytes_d_d_742bba1feb7881e8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_742bba1feb7881e8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_742bba1feb7881e8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_742bba1feb7881e8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_742bba1feb7881e8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_742bba1feb7881e8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_742bba1feb7881e8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_742bba1feb7881e8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_742bba1feb7881e8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_742bba1feb7881e8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_742bba1feb7881e8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_742bba1feb7881e8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_742bba1feb7881e8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_742bba1feb7881e8)]
    fn reference_742bba1feb7881e8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_742bba1feb7881e8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b9f806d08ee00c38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B9F806D08EE00C38,
        GROUP_NAME,
        "count_rust_l_d_d_b9f806d08ee00c38"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b9f806d08ee00c38)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b9f806d08ee00c38)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b9f806d08ee00c38)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b9f806d08ee00c38)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b9f806d08ee00c38)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b9f806d08ee00c38)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b9f806d08ee00c38)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b9f806d08ee00c38)]
    #[bench::space_run(args = (8usize), setup = setup_native_b9f806d08ee00c38)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b9f806d08ee00c38)]
    #[bench::alternating(args = (10usize), setup = setup_native_b9f806d08ee00c38)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b9f806d08ee00c38)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b9f806d08ee00c38)]
    fn native_b9f806d08ee00c38(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b9f806d08ee00c38"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b9f806d08ee00c38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B9F806D08EE00C38,
        GROUP_NAME,
        "count_rust_l_d_d_b9f806d08ee00c38"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b9f806d08ee00c38)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b9f806d08ee00c38)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b9f806d08ee00c38)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b9f806d08ee00c38)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b9f806d08ee00c38)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b9f806d08ee00c38)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b9f806d08ee00c38)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b9f806d08ee00c38)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b9f806d08ee00c38)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b9f806d08ee00c38)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b9f806d08ee00c38)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b9f806d08ee00c38)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b9f806d08ee00c38)]
    fn reference_b9f806d08ee00c38(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b9f806d08ee00c38"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fbdd960638ff0dc6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FBDD960638FF0DC6,
        GROUP_NAME,
        "count_rust_suites_completed_d_aborted_fbdd960638ff0dc6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fbdd960638ff0dc6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fbdd960638ff0dc6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fbdd960638ff0dc6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fbdd960638ff0dc6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fbdd960638ff0dc6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fbdd960638ff0dc6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fbdd960638ff0dc6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fbdd960638ff0dc6)]
    #[bench::space_run(args = (8usize), setup = setup_native_fbdd960638ff0dc6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fbdd960638ff0dc6)]
    #[bench::alternating(args = (10usize), setup = setup_native_fbdd960638ff0dc6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fbdd960638ff0dc6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fbdd960638ff0dc6)]
    fn native_fbdd960638ff0dc6(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fbdd960638ff0dc6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fbdd960638ff0dc6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FBDD960638FF0DC6,
        GROUP_NAME,
        "count_rust_suites_completed_d_aborted_fbdd960638ff0dc6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fbdd960638ff0dc6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fbdd960638ff0dc6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fbdd960638ff0dc6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fbdd960638ff0dc6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fbdd960638ff0dc6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fbdd960638ff0dc6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fbdd960638ff0dc6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fbdd960638ff0dc6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fbdd960638ff0dc6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fbdd960638ff0dc6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fbdd960638ff0dc6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fbdd960638ff0dc6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fbdd960638ff0dc6)]
    fn reference_fbdd960638ff0dc6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fbdd960638ff0dc6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0f667af49d1dce09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0F667AF49D1DCE09,
        GROUP_NAME,
        "count_rust_d_d_d_0f667af49d1dce09"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0f667af49d1dce09)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0f667af49d1dce09)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0f667af49d1dce09)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0f667af49d1dce09)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0f667af49d1dce09)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0f667af49d1dce09)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0f667af49d1dce09)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0f667af49d1dce09)]
    #[bench::space_run(args = (8usize), setup = setup_native_0f667af49d1dce09)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0f667af49d1dce09)]
    #[bench::alternating(args = (10usize), setup = setup_native_0f667af49d1dce09)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0f667af49d1dce09)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0f667af49d1dce09)]
    fn native_0f667af49d1dce09(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0f667af49d1dce09"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f667af49d1dce09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F667AF49D1DCE09,
        GROUP_NAME,
        "count_rust_d_d_d_0f667af49d1dce09"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f667af49d1dce09)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f667af49d1dce09)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f667af49d1dce09)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f667af49d1dce09)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f667af49d1dce09)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f667af49d1dce09)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f667af49d1dce09)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f667af49d1dce09)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f667af49d1dce09)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f667af49d1dce09)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f667af49d1dce09)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f667af49d1dce09)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f667af49d1dce09)]
    fn reference_0f667af49d1dce09(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f667af49d1dce09"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f25bedabca5e1b75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F25BEDABCA5E1B75,
        GROUP_NAME,
        "count_rust_d_d_d_f25bedabca5e1b75"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f25bedabca5e1b75)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f25bedabca5e1b75)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f25bedabca5e1b75)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f25bedabca5e1b75)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f25bedabca5e1b75)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f25bedabca5e1b75)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f25bedabca5e1b75)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f25bedabca5e1b75)]
    #[bench::space_run(args = (8usize), setup = setup_native_f25bedabca5e1b75)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f25bedabca5e1b75)]
    #[bench::alternating(args = (10usize), setup = setup_native_f25bedabca5e1b75)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f25bedabca5e1b75)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f25bedabca5e1b75)]
    fn native_f25bedabca5e1b75(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f25bedabca5e1b75"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f25bedabca5e1b75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F25BEDABCA5E1B75,
        GROUP_NAME,
        "count_rust_d_d_d_f25bedabca5e1b75"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f25bedabca5e1b75)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f25bedabca5e1b75)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f25bedabca5e1b75)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f25bedabca5e1b75)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f25bedabca5e1b75)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f25bedabca5e1b75)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f25bedabca5e1b75)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f25bedabca5e1b75)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f25bedabca5e1b75)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f25bedabca5e1b75)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f25bedabca5e1b75)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f25bedabca5e1b75)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f25bedabca5e1b75)]
    fn reference_f25bedabca5e1b75(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f25bedabca5e1b75"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d59ddc0ae80cb722(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D59DDC0AE80CB722,
        GROUP_NAME,
        "count_rust_tests_succeeded_d_failed_d59ddc0ae80cb722"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d59ddc0ae80cb722)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d59ddc0ae80cb722)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d59ddc0ae80cb722)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d59ddc0ae80cb722)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d59ddc0ae80cb722)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d59ddc0ae80cb722)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d59ddc0ae80cb722)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d59ddc0ae80cb722)]
    #[bench::space_run(args = (8usize), setup = setup_native_d59ddc0ae80cb722)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d59ddc0ae80cb722)]
    #[bench::alternating(args = (10usize), setup = setup_native_d59ddc0ae80cb722)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d59ddc0ae80cb722)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d59ddc0ae80cb722)]
    fn native_d59ddc0ae80cb722(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d59ddc0ae80cb722"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d59ddc0ae80cb722(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D59DDC0AE80CB722,
        GROUP_NAME,
        "count_rust_tests_succeeded_d_failed_d59ddc0ae80cb722"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d59ddc0ae80cb722)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d59ddc0ae80cb722)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d59ddc0ae80cb722)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d59ddc0ae80cb722)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d59ddc0ae80cb722)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d59ddc0ae80cb722)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d59ddc0ae80cb722)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d59ddc0ae80cb722)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d59ddc0ae80cb722)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d59ddc0ae80cb722)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d59ddc0ae80cb722)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d59ddc0ae80cb722)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d59ddc0ae80cb722)]
    fn reference_d59ddc0ae80cb722(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d59ddc0ae80cb722"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0114ac9a77c7dac1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0114AC9A77C7DAC1,
        GROUP_NAME,
        "count_rust_tuples_d_removed_d_0114ac9a77c7dac1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0114ac9a77c7dac1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0114ac9a77c7dac1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0114ac9a77c7dac1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0114ac9a77c7dac1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0114ac9a77c7dac1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0114ac9a77c7dac1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0114ac9a77c7dac1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0114ac9a77c7dac1)]
    #[bench::space_run(args = (8usize), setup = setup_native_0114ac9a77c7dac1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0114ac9a77c7dac1)]
    #[bench::alternating(args = (10usize), setup = setup_native_0114ac9a77c7dac1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0114ac9a77c7dac1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0114ac9a77c7dac1)]
    fn native_0114ac9a77c7dac1(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0114ac9a77c7dac1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0114ac9a77c7dac1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0114AC9A77C7DAC1,
        GROUP_NAME,
        "count_rust_tuples_d_removed_d_0114ac9a77c7dac1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0114ac9a77c7dac1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0114ac9a77c7dac1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0114ac9a77c7dac1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0114ac9a77c7dac1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0114ac9a77c7dac1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0114ac9a77c7dac1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0114ac9a77c7dac1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0114ac9a77c7dac1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0114ac9a77c7dac1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0114ac9a77c7dac1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0114ac9a77c7dac1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0114ac9a77c7dac1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0114ac9a77c7dac1)]
    fn reference_0114ac9a77c7dac1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0114ac9a77c7dac1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_57c11d8fcd11c27d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_57C11D8FCD11C27D,
        GROUP_NAME,
        "count_rust_wal_usage_d_records_57c11d8fcd11c27d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_57c11d8fcd11c27d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_57c11d8fcd11c27d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_57c11d8fcd11c27d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_57c11d8fcd11c27d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_57c11d8fcd11c27d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_57c11d8fcd11c27d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_57c11d8fcd11c27d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_57c11d8fcd11c27d)]
    #[bench::space_run(args = (8usize), setup = setup_native_57c11d8fcd11c27d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_57c11d8fcd11c27d)]
    #[bench::alternating(args = (10usize), setup = setup_native_57c11d8fcd11c27d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_57c11d8fcd11c27d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_57c11d8fcd11c27d)]
    fn native_57c11d8fcd11c27d(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_57c11d8fcd11c27d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_57c11d8fcd11c27d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_57C11D8FCD11C27D,
        GROUP_NAME,
        "count_rust_wal_usage_d_records_57c11d8fcd11c27d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_57c11d8fcd11c27d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_57c11d8fcd11c27d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_57c11d8fcd11c27d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_57c11d8fcd11c27d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_57c11d8fcd11c27d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_57c11d8fcd11c27d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_57c11d8fcd11c27d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_57c11d8fcd11c27d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_57c11d8fcd11c27d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_57c11d8fcd11c27d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_57c11d8fcd11c27d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_57c11d8fcd11c27d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_57c11d8fcd11c27d)]
    fn reference_57c11d8fcd11c27d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_57c11d8fcd11c27d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8bdb2a12189cd29e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8BDB2A12189CD29E,
        GROUP_NAME,
        "count_rust_pattern_8bdb2a12189cd29e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8bdb2a12189cd29e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8bdb2a12189cd29e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8bdb2a12189cd29e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8bdb2a12189cd29e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8bdb2a12189cd29e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8bdb2a12189cd29e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8bdb2a12189cd29e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8bdb2a12189cd29e)]
    #[bench::space_run(args = (8usize), setup = setup_native_8bdb2a12189cd29e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8bdb2a12189cd29e)]
    #[bench::alternating(args = (10usize), setup = setup_native_8bdb2a12189cd29e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8bdb2a12189cd29e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8bdb2a12189cd29e)]
    fn native_8bdb2a12189cd29e(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8bdb2a12189cd29e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8bdb2a12189cd29e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8BDB2A12189CD29E,
        GROUP_NAME,
        "count_rust_pattern_8bdb2a12189cd29e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8bdb2a12189cd29e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8bdb2a12189cd29e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8bdb2a12189cd29e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8bdb2a12189cd29e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8bdb2a12189cd29e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8bdb2a12189cd29e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8bdb2a12189cd29e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8bdb2a12189cd29e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8bdb2a12189cd29e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8bdb2a12189cd29e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8bdb2a12189cd29e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8bdb2a12189cd29e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8bdb2a12189cd29e)]
    fn reference_8bdb2a12189cd29e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8bdb2a12189cd29e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b6e3c2e6bc48dd80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B6E3C2E6BC48DD80,
        GROUP_NAME,
        "count_rust_frozen_d_pages_from_b6e3c2e6bc48dd80"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b6e3c2e6bc48dd80)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b6e3c2e6bc48dd80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b6e3c2e6bc48dd80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b6e3c2e6bc48dd80)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b6e3c2e6bc48dd80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b6e3c2e6bc48dd80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b6e3c2e6bc48dd80)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b6e3c2e6bc48dd80)]
    #[bench::space_run(args = (8usize), setup = setup_native_b6e3c2e6bc48dd80)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b6e3c2e6bc48dd80)]
    #[bench::alternating(args = (10usize), setup = setup_native_b6e3c2e6bc48dd80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b6e3c2e6bc48dd80)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b6e3c2e6bc48dd80)]
    fn native_b6e3c2e6bc48dd80(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b6e3c2e6bc48dd80"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b6e3c2e6bc48dd80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B6E3C2E6BC48DD80,
        GROUP_NAME,
        "count_rust_frozen_d_pages_from_b6e3c2e6bc48dd80"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b6e3c2e6bc48dd80)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b6e3c2e6bc48dd80)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b6e3c2e6bc48dd80)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b6e3c2e6bc48dd80)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b6e3c2e6bc48dd80)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b6e3c2e6bc48dd80)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b6e3c2e6bc48dd80)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b6e3c2e6bc48dd80)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b6e3c2e6bc48dd80)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b6e3c2e6bc48dd80)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b6e3c2e6bc48dd80)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b6e3c2e6bc48dd80)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b6e3c2e6bc48dd80)]
    fn reference_b6e3c2e6bc48dd80(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b6e3c2e6bc48dd80"
        );
        std::hint::black_box(result)
    }
    fn setup_native_db8ee0a070f2ef20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DB8EE0A070F2EF20,
        GROUP_NAME,
        "count_rust_system_usage_cpu_user_db8ee0a070f2ef20"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_db8ee0a070f2ef20)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_db8ee0a070f2ef20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_db8ee0a070f2ef20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_db8ee0a070f2ef20)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_db8ee0a070f2ef20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_db8ee0a070f2ef20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_db8ee0a070f2ef20)]
    #[bench::zero_run(args = (7usize), setup = setup_native_db8ee0a070f2ef20)]
    #[bench::space_run(args = (8usize), setup = setup_native_db8ee0a070f2ef20)]
    #[bench::newline_run(args = (9usize), setup = setup_native_db8ee0a070f2ef20)]
    #[bench::alternating(args = (10usize), setup = setup_native_db8ee0a070f2ef20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_db8ee0a070f2ef20)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_db8ee0a070f2ef20)]
    fn native_db8ee0a070f2ef20(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_db8ee0a070f2ef20"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_db8ee0a070f2ef20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DB8EE0A070F2EF20,
        GROUP_NAME,
        "count_rust_system_usage_cpu_user_db8ee0a070f2ef20"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_db8ee0a070f2ef20)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_db8ee0a070f2ef20)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_db8ee0a070f2ef20)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_db8ee0a070f2ef20)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_db8ee0a070f2ef20)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_db8ee0a070f2ef20)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_db8ee0a070f2ef20)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_db8ee0a070f2ef20)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_db8ee0a070f2ef20)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_db8ee0a070f2ef20)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_db8ee0a070f2ef20)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_db8ee0a070f2ef20)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_db8ee0a070f2ef20)]
    fn reference_db8ee0a070f2ef20(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_db8ee0a070f2ef20"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3fb1ab1045b686ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3FB1AB1045B686EE,
        GROUP_NAME,
        "count_rust_query_d_avg_time_3fb1ab1045b686ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3fb1ab1045b686ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3fb1ab1045b686ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3fb1ab1045b686ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3fb1ab1045b686ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3fb1ab1045b686ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3fb1ab1045b686ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3fb1ab1045b686ee)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3fb1ab1045b686ee)]
    #[bench::space_run(args = (8usize), setup = setup_native_3fb1ab1045b686ee)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3fb1ab1045b686ee)]
    #[bench::alternating(args = (10usize), setup = setup_native_3fb1ab1045b686ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3fb1ab1045b686ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3fb1ab1045b686ee)]
    fn native_3fb1ab1045b686ee(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3fb1ab1045b686ee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3fb1ab1045b686ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3FB1AB1045B686EE,
        GROUP_NAME,
        "count_rust_query_d_avg_time_3fb1ab1045b686ee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3fb1ab1045b686ee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3fb1ab1045b686ee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3fb1ab1045b686ee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3fb1ab1045b686ee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3fb1ab1045b686ee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3fb1ab1045b686ee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3fb1ab1045b686ee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3fb1ab1045b686ee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3fb1ab1045b686ee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3fb1ab1045b686ee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3fb1ab1045b686ee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3fb1ab1045b686ee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3fb1ab1045b686ee)]
    fn reference_3fb1ab1045b686ee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3fb1ab1045b686ee"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4b4acef7361888fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4B4ACEF7361888FB,
        GROUP_NAME,
        "count_rust_pages_d_removed_d_4b4acef7361888fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4b4acef7361888fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4b4acef7361888fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4b4acef7361888fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4b4acef7361888fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4b4acef7361888fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4b4acef7361888fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4b4acef7361888fb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4b4acef7361888fb)]
    #[bench::space_run(args = (8usize), setup = setup_native_4b4acef7361888fb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4b4acef7361888fb)]
    #[bench::alternating(args = (10usize), setup = setup_native_4b4acef7361888fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4b4acef7361888fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4b4acef7361888fb)]
    fn native_4b4acef7361888fb(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4b4acef7361888fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4b4acef7361888fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4B4ACEF7361888FB,
        GROUP_NAME,
        "count_rust_pages_d_removed_d_4b4acef7361888fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4b4acef7361888fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4b4acef7361888fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4b4acef7361888fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4b4acef7361888fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4b4acef7361888fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4b4acef7361888fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4b4acef7361888fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4b4acef7361888fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4b4acef7361888fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4b4acef7361888fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4b4acef7361888fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4b4acef7361888fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4b4acef7361888fb)]
    fn reference_4b4acef7361888fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4b4acef7361888fb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5f15eefa74817721(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5F15EEFA74817721,
        GROUP_NAME,
        "count_rust_executemetadata_5f15eefa74817721"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5f15eefa74817721)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5f15eefa74817721)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5f15eefa74817721)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5f15eefa74817721)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5f15eefa74817721)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5f15eefa74817721)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5f15eefa74817721)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5f15eefa74817721)]
    #[bench::space_run(args = (8usize), setup = setup_native_5f15eefa74817721)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5f15eefa74817721)]
    #[bench::alternating(args = (10usize), setup = setup_native_5f15eefa74817721)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5f15eefa74817721)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5f15eefa74817721)]
    fn native_5f15eefa74817721(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5f15eefa74817721"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5f15eefa74817721(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5F15EEFA74817721,
        GROUP_NAME,
        "count_rust_executemetadata_5f15eefa74817721"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5f15eefa74817721)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5f15eefa74817721)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5f15eefa74817721)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5f15eefa74817721)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5f15eefa74817721)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5f15eefa74817721)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5f15eefa74817721)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5f15eefa74817721)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5f15eefa74817721)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5f15eefa74817721)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5f15eefa74817721)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5f15eefa74817721)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5f15eefa74817721)]
    fn reference_5f15eefa74817721(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5f15eefa74817721"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8f6973c13433df52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8F6973C13433DF52,
        GROUP_NAME,
        "count_rust_avg_read_rate_d_8f6973c13433df52"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8f6973c13433df52)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8f6973c13433df52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8f6973c13433df52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8f6973c13433df52)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8f6973c13433df52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8f6973c13433df52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8f6973c13433df52)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8f6973c13433df52)]
    #[bench::space_run(args = (8usize), setup = setup_native_8f6973c13433df52)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8f6973c13433df52)]
    #[bench::alternating(args = (10usize), setup = setup_native_8f6973c13433df52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8f6973c13433df52)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8f6973c13433df52)]
    fn native_8f6973c13433df52(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8f6973c13433df52"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8f6973c13433df52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8F6973C13433DF52,
        GROUP_NAME,
        "count_rust_avg_read_rate_d_8f6973c13433df52"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8f6973c13433df52)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8f6973c13433df52)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8f6973c13433df52)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8f6973c13433df52)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8f6973c13433df52)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8f6973c13433df52)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8f6973c13433df52)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8f6973c13433df52)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8f6973c13433df52)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8f6973c13433df52)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8f6973c13433df52)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8f6973c13433df52)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8f6973c13433df52)]
    fn reference_8f6973c13433df52(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8f6973c13433df52"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d136c119f53b0311(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_D136C119F53B0311, GROUP_NAME, "count_rust_d_d_d136c119f53b0311")]
    #[bench::empty(args = (0usize), setup = setup_native_d136c119f53b0311)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d136c119f53b0311)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d136c119f53b0311)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d136c119f53b0311)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d136c119f53b0311)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d136c119f53b0311)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d136c119f53b0311)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d136c119f53b0311)]
    #[bench::space_run(args = (8usize), setup = setup_native_d136c119f53b0311)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d136c119f53b0311)]
    #[bench::alternating(args = (10usize), setup = setup_native_d136c119f53b0311)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d136c119f53b0311)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d136c119f53b0311)]
    fn native_d136c119f53b0311(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d136c119f53b0311"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d136c119f53b0311(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D136C119F53B0311,
        GROUP_NAME,
        "count_rust_d_d_d136c119f53b0311"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d136c119f53b0311)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d136c119f53b0311)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d136c119f53b0311)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d136c119f53b0311)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d136c119f53b0311)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d136c119f53b0311)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d136c119f53b0311)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d136c119f53b0311)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d136c119f53b0311)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d136c119f53b0311)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d136c119f53b0311)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d136c119f53b0311)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d136c119f53b0311)]
    fn reference_d136c119f53b0311(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d136c119f53b0311"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0e0fb0a6e9e451d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_0E0FB0A6E9E451D4, GROUP_NAME, "count_rust_run_0e0fb0a6e9e451d4")]
    #[bench::empty(args = (0usize), setup = setup_native_0e0fb0a6e9e451d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0e0fb0a6e9e451d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0e0fb0a6e9e451d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0e0fb0a6e9e451d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0e0fb0a6e9e451d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0e0fb0a6e9e451d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0e0fb0a6e9e451d4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0e0fb0a6e9e451d4)]
    #[bench::space_run(args = (8usize), setup = setup_native_0e0fb0a6e9e451d4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0e0fb0a6e9e451d4)]
    #[bench::alternating(args = (10usize), setup = setup_native_0e0fb0a6e9e451d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0e0fb0a6e9e451d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0e0fb0a6e9e451d4)]
    fn native_0e0fb0a6e9e451d4(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0e0fb0a6e9e451d4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0e0fb0a6e9e451d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0E0FB0A6E9E451D4,
        GROUP_NAME,
        "count_rust_run_0e0fb0a6e9e451d4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0e0fb0a6e9e451d4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0e0fb0a6e9e451d4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0e0fb0a6e9e451d4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0e0fb0a6e9e451d4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0e0fb0a6e9e451d4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0e0fb0a6e9e451d4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0e0fb0a6e9e451d4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0e0fb0a6e9e451d4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0e0fb0a6e9e451d4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0e0fb0a6e9e451d4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0e0fb0a6e9e451d4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0e0fb0a6e9e451d4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0e0fb0a6e9e451d4)]
    fn reference_0e0fb0a6e9e451d4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0e0fb0a6e9e451d4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0f15367951c0e353(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_0F15367951C0E353, GROUP_NAME, "count_rust_d_0f15367951c0e353")]
    #[bench::empty(args = (0usize), setup = setup_native_0f15367951c0e353)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0f15367951c0e353)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0f15367951c0e353)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0f15367951c0e353)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0f15367951c0e353)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0f15367951c0e353)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0f15367951c0e353)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0f15367951c0e353)]
    #[bench::space_run(args = (8usize), setup = setup_native_0f15367951c0e353)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0f15367951c0e353)]
    #[bench::alternating(args = (10usize), setup = setup_native_0f15367951c0e353)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0f15367951c0e353)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0f15367951c0e353)]
    fn native_0f15367951c0e353(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0f15367951c0e353"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f15367951c0e353(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F15367951C0E353,
        GROUP_NAME,
        "count_rust_d_0f15367951c0e353"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f15367951c0e353)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f15367951c0e353)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f15367951c0e353)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f15367951c0e353)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f15367951c0e353)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f15367951c0e353)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f15367951c0e353)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f15367951c0e353)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f15367951c0e353)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f15367951c0e353)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f15367951c0e353)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f15367951c0e353)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f15367951c0e353)]
    fn reference_0f15367951c0e353(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f15367951c0e353"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0fda0cf41f8e1cff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0FDA0CF41F8E1CFF,
        GROUP_NAME,
        "count_rust_title_0fda0cf41f8e1cff"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0fda0cf41f8e1cff)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0fda0cf41f8e1cff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0fda0cf41f8e1cff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0fda0cf41f8e1cff)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0fda0cf41f8e1cff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0fda0cf41f8e1cff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0fda0cf41f8e1cff)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0fda0cf41f8e1cff)]
    #[bench::space_run(args = (8usize), setup = setup_native_0fda0cf41f8e1cff)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0fda0cf41f8e1cff)]
    #[bench::alternating(args = (10usize), setup = setup_native_0fda0cf41f8e1cff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0fda0cf41f8e1cff)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0fda0cf41f8e1cff)]
    fn native_0fda0cf41f8e1cff(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0fda0cf41f8e1cff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0fda0cf41f8e1cff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0FDA0CF41F8E1CFF,
        GROUP_NAME,
        "count_rust_title_0fda0cf41f8e1cff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0fda0cf41f8e1cff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0fda0cf41f8e1cff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0fda0cf41f8e1cff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0fda0cf41f8e1cff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0fda0cf41f8e1cff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0fda0cf41f8e1cff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0fda0cf41f8e1cff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0fda0cf41f8e1cff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0fda0cf41f8e1cff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0fda0cf41f8e1cff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0fda0cf41f8e1cff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0fda0cf41f8e1cff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0fda0cf41f8e1cff)]
    fn reference_0fda0cf41f8e1cff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0fda0cf41f8e1cff"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1431deed5e6d29bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1431DEED5E6D29BB,
        GROUP_NAME,
        "count_rust_pattern_1431deed5e6d29bb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1431deed5e6d29bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1431deed5e6d29bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1431deed5e6d29bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1431deed5e6d29bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1431deed5e6d29bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1431deed5e6d29bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1431deed5e6d29bb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1431deed5e6d29bb)]
    #[bench::space_run(args = (8usize), setup = setup_native_1431deed5e6d29bb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1431deed5e6d29bb)]
    #[bench::alternating(args = (10usize), setup = setup_native_1431deed5e6d29bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1431deed5e6d29bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1431deed5e6d29bb)]
    fn native_1431deed5e6d29bb(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1431deed5e6d29bb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1431deed5e6d29bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1431DEED5E6D29BB,
        GROUP_NAME,
        "count_rust_pattern_1431deed5e6d29bb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1431deed5e6d29bb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1431deed5e6d29bb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1431deed5e6d29bb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1431deed5e6d29bb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1431deed5e6d29bb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1431deed5e6d29bb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1431deed5e6d29bb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1431deed5e6d29bb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1431deed5e6d29bb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1431deed5e6d29bb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1431deed5e6d29bb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1431deed5e6d29bb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1431deed5e6d29bb)]
    fn reference_1431deed5e6d29bb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1431deed5e6d29bb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_14cc8f036aa38286(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_14CC8F036AA38286,
        GROUP_NAME,
        "count_rust_pattern_14cc8f036aa38286"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_14cc8f036aa38286)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_14cc8f036aa38286)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_14cc8f036aa38286)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_14cc8f036aa38286)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_14cc8f036aa38286)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_14cc8f036aa38286)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_14cc8f036aa38286)]
    #[bench::zero_run(args = (7usize), setup = setup_native_14cc8f036aa38286)]
    #[bench::space_run(args = (8usize), setup = setup_native_14cc8f036aa38286)]
    #[bench::newline_run(args = (9usize), setup = setup_native_14cc8f036aa38286)]
    #[bench::alternating(args = (10usize), setup = setup_native_14cc8f036aa38286)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_14cc8f036aa38286)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_14cc8f036aa38286)]
    fn native_14cc8f036aa38286(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_14cc8f036aa38286"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_14cc8f036aa38286(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_14CC8F036AA38286,
        GROUP_NAME,
        "count_rust_pattern_14cc8f036aa38286"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_14cc8f036aa38286)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_14cc8f036aa38286)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_14cc8f036aa38286)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_14cc8f036aa38286)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_14cc8f036aa38286)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_14cc8f036aa38286)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_14cc8f036aa38286)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_14cc8f036aa38286)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_14cc8f036aa38286)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_14cc8f036aa38286)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_14cc8f036aa38286)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_14cc8f036aa38286)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_14cc8f036aa38286)]
    fn reference_14cc8f036aa38286(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_14cc8f036aa38286"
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
                criterion::BenchmarkId::new(NATIVE_C1E49AE6F39302B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c1e49ae6f39302b4(regime);
                    bencher.iter(|| native_c1e49ae6f39302b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C1E49AE6F39302B4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c1e49ae6f39302b4(regime);
                    bencher.iter(|| reference_c1e49ae6f39302b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D413FF76CDCA3E8A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d413ff76cdca3e8a(regime);
                    bencher.iter(|| native_d413ff76cdca3e8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D413FF76CDCA3E8A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d413ff76cdca3e8a(regime);
                    bencher.iter(|| reference_d413ff76cdca3e8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D8C655D3DBCE51BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d8c655d3dbce51bf(regime);
                    bencher.iter(|| native_d8c655d3dbce51bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D8C655D3DBCE51BF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d8c655d3dbce51bf(regime);
                    bencher.iter(|| reference_d8c655d3dbce51bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E46C9741724CE8C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e46c9741724ce8c6(regime);
                    bencher.iter(|| native_e46c9741724ce8c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E46C9741724CE8C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e46c9741724ce8c6(regime);
                    bencher.iter(|| reference_e46c9741724ce8c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E51AF9C4042F4F50.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e51af9c4042f4f50(regime);
                    bencher.iter(|| native_e51af9c4042f4f50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E51AF9C4042F4F50.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e51af9c4042f4f50(regime);
                    bencher.iter(|| reference_e51af9c4042f4f50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D8941B726A24FB2B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d8941b726a24fb2b(regime);
                    bencher.iter(|| native_d8941b726a24fb2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D8941B726A24FB2B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d8941b726a24fb2b(regime);
                    bencher.iter(|| reference_d8941b726a24fb2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_62BB3ECF72F7503B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_62bb3ecf72f7503b(regime);
                    bencher.iter(|| native_62bb3ecf72f7503b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_62BB3ECF72F7503B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_62bb3ecf72f7503b(regime);
                    bencher.iter(|| reference_62bb3ecf72f7503b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F061B0D28D94944F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f061b0d28d94944f(regime);
                    bencher.iter(|| native_f061b0d28d94944f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F061B0D28D94944F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f061b0d28d94944f(regime);
                    bencher.iter(|| reference_f061b0d28d94944f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C55BF32B96819896.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c55bf32b96819896(regime);
                    bencher.iter(|| native_c55bf32b96819896(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C55BF32B96819896.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c55bf32b96819896(regime);
                    bencher.iter(|| reference_c55bf32b96819896(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_148E4A76C2411BD7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_148e4a76c2411bd7(regime);
                    bencher.iter(|| native_148e4a76c2411bd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_148E4A76C2411BD7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_148e4a76c2411bd7(regime);
                    bencher.iter(|| reference_148e4a76c2411bd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_64E481D200B0B751.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_64e481d200b0b751(regime);
                    bencher.iter(|| native_64e481d200b0b751(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_64E481D200B0B751.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_64e481d200b0b751(regime);
                    bencher.iter(|| reference_64e481d200b0b751(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_742BBA1FEB7881E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_742bba1feb7881e8(regime);
                    bencher.iter(|| native_742bba1feb7881e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_742BBA1FEB7881E8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_742bba1feb7881e8(regime);
                    bencher.iter(|| reference_742bba1feb7881e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B9F806D08EE00C38.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b9f806d08ee00c38(regime);
                    bencher.iter(|| native_b9f806d08ee00c38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B9F806D08EE00C38.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b9f806d08ee00c38(regime);
                    bencher.iter(|| reference_b9f806d08ee00c38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FBDD960638FF0DC6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fbdd960638ff0dc6(regime);
                    bencher.iter(|| native_fbdd960638ff0dc6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FBDD960638FF0DC6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fbdd960638ff0dc6(regime);
                    bencher.iter(|| reference_fbdd960638ff0dc6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0F667AF49D1DCE09.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0f667af49d1dce09(regime);
                    bencher.iter(|| native_0f667af49d1dce09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F667AF49D1DCE09.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f667af49d1dce09(regime);
                    bencher.iter(|| reference_0f667af49d1dce09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F25BEDABCA5E1B75.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f25bedabca5e1b75(regime);
                    bencher.iter(|| native_f25bedabca5e1b75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F25BEDABCA5E1B75.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f25bedabca5e1b75(regime);
                    bencher.iter(|| reference_f25bedabca5e1b75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D59DDC0AE80CB722.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d59ddc0ae80cb722(regime);
                    bencher.iter(|| native_d59ddc0ae80cb722(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D59DDC0AE80CB722.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d59ddc0ae80cb722(regime);
                    bencher.iter(|| reference_d59ddc0ae80cb722(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0114AC9A77C7DAC1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0114ac9a77c7dac1(regime);
                    bencher.iter(|| native_0114ac9a77c7dac1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0114AC9A77C7DAC1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0114ac9a77c7dac1(regime);
                    bencher.iter(|| reference_0114ac9a77c7dac1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_57C11D8FCD11C27D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_57c11d8fcd11c27d(regime);
                    bencher.iter(|| native_57c11d8fcd11c27d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_57C11D8FCD11C27D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_57c11d8fcd11c27d(regime);
                    bencher.iter(|| reference_57c11d8fcd11c27d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8BDB2A12189CD29E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8bdb2a12189cd29e(regime);
                    bencher.iter(|| native_8bdb2a12189cd29e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8BDB2A12189CD29E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8bdb2a12189cd29e(regime);
                    bencher.iter(|| reference_8bdb2a12189cd29e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B6E3C2E6BC48DD80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b6e3c2e6bc48dd80(regime);
                    bencher.iter(|| native_b6e3c2e6bc48dd80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B6E3C2E6BC48DD80.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b6e3c2e6bc48dd80(regime);
                    bencher.iter(|| reference_b6e3c2e6bc48dd80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DB8EE0A070F2EF20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_db8ee0a070f2ef20(regime);
                    bencher.iter(|| native_db8ee0a070f2ef20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DB8EE0A070F2EF20.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_db8ee0a070f2ef20(regime);
                    bencher.iter(|| reference_db8ee0a070f2ef20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3FB1AB1045B686EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3fb1ab1045b686ee(regime);
                    bencher.iter(|| native_3fb1ab1045b686ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3FB1AB1045B686EE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3fb1ab1045b686ee(regime);
                    bencher.iter(|| reference_3fb1ab1045b686ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4B4ACEF7361888FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4b4acef7361888fb(regime);
                    bencher.iter(|| native_4b4acef7361888fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4B4ACEF7361888FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4b4acef7361888fb(regime);
                    bencher.iter(|| reference_4b4acef7361888fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5F15EEFA74817721.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5f15eefa74817721(regime);
                    bencher.iter(|| native_5f15eefa74817721(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5F15EEFA74817721.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5f15eefa74817721(regime);
                    bencher.iter(|| reference_5f15eefa74817721(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8F6973C13433DF52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8f6973c13433df52(regime);
                    bencher.iter(|| native_8f6973c13433df52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8F6973C13433DF52.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8f6973c13433df52(regime);
                    bencher.iter(|| reference_8f6973c13433df52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D136C119F53B0311.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d136c119f53b0311(regime);
                    bencher.iter(|| native_d136c119f53b0311(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D136C119F53B0311.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d136c119f53b0311(regime);
                    bencher.iter(|| reference_d136c119f53b0311(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0E0FB0A6E9E451D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0e0fb0a6e9e451d4(regime);
                    bencher.iter(|| native_0e0fb0a6e9e451d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0E0FB0A6E9E451D4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0e0fb0a6e9e451d4(regime);
                    bencher.iter(|| reference_0e0fb0a6e9e451d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0F15367951C0E353.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0f15367951c0e353(regime);
                    bencher.iter(|| native_0f15367951c0e353(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F15367951C0E353.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f15367951c0e353(regime);
                    bencher.iter(|| reference_0f15367951c0e353(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0FDA0CF41F8E1CFF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0fda0cf41f8e1cff(regime);
                    bencher.iter(|| native_0fda0cf41f8e1cff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0FDA0CF41F8E1CFF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0fda0cf41f8e1cff(regime);
                    bencher.iter(|| reference_0fda0cf41f8e1cff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1431DEED5E6D29BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1431deed5e6d29bb(regime);
                    bencher.iter(|| native_1431deed5e6d29bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1431DEED5E6D29BB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1431deed5e6d29bb(regime);
                    bencher.iter(|| reference_1431deed5e6d29bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_14CC8F036AA38286.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_14cc8f036aa38286(regime);
                    bencher.iter(|| native_14cc8f036aa38286(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_14CC8F036AA38286.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_14cc8f036aa38286(regime);
                    bencher.iter(|| reference_14cc8f036aa38286(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_C1E49AE6F39302B4 , REFERENCE_C1E49AE6F39302B4 , NATIVE_D413FF76CDCA3E8A , REFERENCE_D413FF76CDCA3E8A , NATIVE_D8C655D3DBCE51BF , REFERENCE_D8C655D3DBCE51BF , NATIVE_E46C9741724CE8C6 , REFERENCE_E46C9741724CE8C6 , NATIVE_E51AF9C4042F4F50 , REFERENCE_E51AF9C4042F4F50 , NATIVE_D8941B726A24FB2B , REFERENCE_D8941B726A24FB2B , NATIVE_62BB3ECF72F7503B , REFERENCE_62BB3ECF72F7503B , NATIVE_F061B0D28D94944F , REFERENCE_F061B0D28D94944F , NATIVE_C55BF32B96819896 , REFERENCE_C55BF32B96819896 , NATIVE_148E4A76C2411BD7 , REFERENCE_148E4A76C2411BD7 , NATIVE_64E481D200B0B751 , REFERENCE_64E481D200B0B751 , NATIVE_742BBA1FEB7881E8 , REFERENCE_742BBA1FEB7881E8 , NATIVE_B9F806D08EE00C38 , REFERENCE_B9F806D08EE00C38 , NATIVE_FBDD960638FF0DC6 , REFERENCE_FBDD960638FF0DC6 , NATIVE_0F667AF49D1DCE09 , REFERENCE_0F667AF49D1DCE09 , NATIVE_F25BEDABCA5E1B75 , REFERENCE_F25BEDABCA5E1B75 , NATIVE_D59DDC0AE80CB722 , REFERENCE_D59DDC0AE80CB722 , NATIVE_0114AC9A77C7DAC1 , REFERENCE_0114AC9A77C7DAC1 , NATIVE_57C11D8FCD11C27D , REFERENCE_57C11D8FCD11C27D , NATIVE_8BDB2A12189CD29E , REFERENCE_8BDB2A12189CD29E , NATIVE_B6E3C2E6BC48DD80 , REFERENCE_B6E3C2E6BC48DD80 , NATIVE_DB8EE0A070F2EF20 , REFERENCE_DB8EE0A070F2EF20 , NATIVE_3FB1AB1045B686EE , REFERENCE_3FB1AB1045B686EE , NATIVE_4B4ACEF7361888FB , REFERENCE_4B4ACEF7361888FB , NATIVE_5F15EEFA74817721 , REFERENCE_5F15EEFA74817721 , NATIVE_8F6973C13433DF52 , REFERENCE_8F6973C13433DF52 , NATIVE_D136C119F53B0311 , REFERENCE_D136C119F53B0311 , NATIVE_0E0FB0A6E9E451D4 , REFERENCE_0E0FB0A6E9E451D4 , NATIVE_0F15367951C0E353 , REFERENCE_0F15367951C0E353 , NATIVE_0FDA0CF41F8E1CFF , REFERENCE_0FDA0CF41F8E1CFF , NATIVE_1431DEED5E6D29BB , REFERENCE_1431DEED5E6D29BB , NATIVE_14CC8F036AA38286 , REFERENCE_14CC8F036AA38286] , } , } ,);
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
