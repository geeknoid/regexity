//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_alternation_ascii_000";
regexity::regex!(
    Native0,
    "(\\$[-a-zA-Z0-9_]+|--[-a-zA-Z0-9_]+)",
    dialect = Rust
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "([ \"\\$'\\\\#=\\[\\]!><|;{}()\\*\\?&`~]|\\n|\\t)",
    dialect = Rust
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "([ \"\\$'#=\\[\\]!><|;{}()\\*&`@,]|\\n|\\t)",
    dialect = Rust
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "(/Users/|/home/|~/|[A-Za-z]:\\\\)", dialect = Rust);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "(\\{\\{|\\{\\%|\\{\\#|%\\}|#\\}|\\}\\})",
    dialect = Rust
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "(github_pat_|ghp_|gho_|ghu_|ghs_|ghr_)[A-Za-z0-9_]{20,}",
    dialect = Rust
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "[-+]?\\.(inf|Inf|INF)", dialect = Rust);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "Identifier\\((0x[0-9a-f]+|Pointer \\{ addr: 0x[0-9a-f]+, metadata: DynMetadata\\(0x[0-9a-f]+\\) \\})\\)",
    dialect = Rust
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "\\{(napi_build_version|node_napi_label)\\}",
    dialect = Rust
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "x (==|!=|<=?|>=?|&&|\\|\\||and|or|not in|in|eq|ne|lt|le|gt|ge|//|\\*\\*|\\+\\+|[+\\-*/%]) y",
    dialect = Rust
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Native10, "\\.(nan|NaN|NAN)", dialect = Rust);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Native11, " (=>|eq|in|as|\\|\\||[<>/+]) ", dialect = Rust);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "[ ](\\.|\\?|\\!|\\,|n't|'m|'s|'ve|'re)",
    dialect = Rust
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    " --(default-user|enable-wsl1|export|help|import|import-in-place|inbox|install|list|mount|no-distribution|no-launch|set-default|shutdown|status|terminate|uninstall|unmount|unregister|update|version|web-download)",
    dialect = Rust
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "node_modules[/\\\\]webpack|node_modules[/\\\\]css-loader",
    dialect = Rust
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Native15, "\\*\\.(?:js|css)", dialect = Rust);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Native16,
    "sk-(?:proj|org)-[A-Za-z0-9\\-_]{12,}",
    dialect = Rust
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Native17,
    "oa_(?:pat|agent|assignment)_[A-Za-z0-9._-]+",
    dialect = Rust
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Native18,
    "(webpack|rspack)[/\\\\]hot[/\\\\]|(webpack|rspack)-dev-server[/\\\\]client|(webpack|rspack)-hot-middleware[/\\\\]client",
    dialect = Rust
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Native19, ":([A-Za-z][A-Za-z0-9_]*)|\\*", dialect = Rust);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Native20,
    "(?:gh[psour]_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{22,})",
    dialect = Rust
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Native21,
    "(?:\\x0c|\\n-{3,}\\n|\\n\\* \\* \\*\\n)",
    dialect = Rust
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Native22, "\\r\\n|[\\n\\r\\t\\f]", dialect = Rust);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Native23, "AND | OR", dialect = Rust);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Native24, "git-media|hawser|git-lfs", dialect = Rust);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Native25, "true|false|null|/john/i?", dialect = Rust);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
static ENTRIES: [support::Entry; 26usize] = [
    support::Entry {
        local: 0usize,
        index: 14354usize,
        id: "cf4c9497ac46af00",
        pattern: "(\\$[-a-zA-Z0-9_]+|--[-a-zA-Z0-9_]+)",
        engine: "Rust regex",
        url: "https://github.com/pinoox/neuromesh/blob/0748fe05c36ffcd75d1c1490f68ee815f5f6d915/crates/neuromesh-parser/src/vue.rs#L210",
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
        index: 14180usize,
        id: "722803dd7b1a63c1",
        pattern: "([ \"\\$'\\\\#=\\[\\]!><|;{}()\\*\\?&`~]|\\n|\\t)",
        engine: "Rust regex",
        url: "https://github.com/warpdotdev/warp/blob/066ec71b736fc3755e29f58f733deadbdac3d1af/crates/warp_util/src/path.rs#L34",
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
        index: 14181usize,
        id: "c490ed4c4d662a7c",
        pattern: "([ \"\\$'#=\\[\\]!><|;{}()\\*&`@,]|\\n|\\t)",
        engine: "Rust regex",
        url: "https://github.com/warpdotdev/warp/blob/066ec71b736fc3755e29f58f733deadbdac3d1af/crates/warp_util/src/path.rs#L51",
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
        index: 14713usize,
        id: "791d4d7ede7b93b8",
        pattern: "(/Users/|/home/|~/|[A-Za-z]:\\\\)",
        engine: "Rust regex",
        url: "https://github.com/fluree/db/blob/54ab2f7c1b071f02aafdbeb660318f1859617a97/fluree-db-memory/src/audit.rs#L363",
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
        index: 14697usize,
        id: "34390546127ff210",
        pattern: "(\\{\\{|\\{\\%|\\{\\#|%\\}|#\\}|\\}\\})",
        engine: "Rust regex",
        url: "https://github.com/dbt-labs/dbt-core/blob/0d58a6b366fa723ca15e9ccfad34c55ba8accfc8/crates/dbt-jinja-utils/src/serde.rs#L576",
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
        index: 14858usize,
        id: "cf193b2176db0136",
        pattern: "(github_pat_|ghp_|gho_|ghu_|ghs_|ghr_)[A-Za-z0-9_]{20,}",
        engine: "Rust regex",
        url: "https://github.com/substrate-platform/superscalar/blob/eb60d38945e84f005978889e8e33b2510edf75ae/asp/crates/asp-worker-shell-exec/src/customization_runner.rs#L74",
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
        index: 5424usize,
        id: "e93511c763e30912",
        pattern: "[-+]?\\.(inf|Inf|INF)",
        engine: "Rust regex",
        url: "https://github.com/nushell/nushell/blob/cf5390edc58b54397b2461b083f3fbe4cecb9c56/crates/nu-heavy-utils/src/yaml/parse.rs#L918",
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
        index: 4911usize,
        id: "91effba132942ab5",
        pattern: "Identifier\\((0x[0-9a-f]+|Pointer \\{ addr: 0x[0-9a-f]+, metadata: DynMetadata\\(0x[0-9a-f]+\\) \\})\\)",
        engine: "Rust regex",
        url: "https://github.com/facebook/sapling/blob/ec5a6d75a0f6cccccdeeb78195281fcc4b532f93/eden/scm/lib/tracing-runtime-callsite/src/tests.rs#L178",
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
        index: 14119usize,
        id: "84079cd958415778",
        pattern: "\\{(napi_build_version|node_napi_label)\\}",
        engine: "Rust regex",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/turbopack/crates/turbopack-resolve/src/node_native_binding.rs#L90",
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
        index: 13921usize,
        id: "9fb6a9764c7e3a1d",
        pattern: "x (==|!=|<=?|>=?|&&|\\|\\||and|or|not in|in|eq|ne|lt|le|gt|ge|//|\\*\\*|\\+\\+|[+\\-*/%]) y",
        engine: "Rust regex",
        url: "https://github.com/medialab/xan/blob/60a89e5e2644400dec0f227f0d75ef3962ef92ed/src/cmd/help.rs#L656",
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
        index: 6654usize,
        id: "856b67a453525691",
        pattern: "\\.(nan|NaN|NAN)",
        engine: "Rust regex",
        url: "https://github.com/nushell/nushell/blob/cf5390edc58b54397b2461b083f3fbe4cecb9c56/crates/nu-heavy-utils/src/yaml/parse.rs#L922",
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
        index: 101usize,
        id: "d14ff4f078348e04",
        pattern: " (=>|eq|in|as|\\|\\||[<>/+]) ",
        engine: "Rust regex",
        url: "https://github.com/medialab/xan/blob/60a89e5e2644400dec0f227f0d75ef3962ef92ed/src/cmd/help.rs#L611",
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
        index: 5315usize,
        id: "2ede8bb0b27f35c3",
        pattern: "[ ](\\.|\\?|\\!|\\,|n't|'m|'s|'ve|'re)",
        engine: "Rust regex",
        url: "https://github.com/Systemcluster/kitoken/blob/11b655924c8e2a5d51fa3dc6d374bf75d2eada29/src/convert/tokenizers.rs#L976",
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
        index: 14195usize,
        id: "c6e0075500c9fc15",
        pattern: " --(default-user|enable-wsl1|export|help|import|import-in-place|inbox|install|list|mount|no-distribution|no-launch|set-default|shutdown|status|terminate|uninstall|unmount|unregister|update|version|web-download)",
        engine: "Rust regex",
        url: "https://github.com/warpdotdev/warp/blob/066ec71b736fc3755e29f58f733deadbdac3d1af/app/src/terminal/warpify/settings.rs#L239",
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
        index: 14402usize,
        id: "cc73a04e0ccb19a5",
        pattern: "node_modules[/\\\\]webpack|node_modules[/\\\\]css-loader",
        engine: "Rust regex",
        url: "https://github.com/Aloys7878/ROYAL-MIX-/blob/1ab0ab6779e24a00996644e7d4ed5484e6a0dbc8/rspack/crates/binding/src/handle_externals.rs#L58",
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
        index: 14896usize,
        id: "bef39ecff2086da1",
        pattern: "\\*\\.(?:js|css)",
        engine: "Rust regex",
        url: "https://github.com/nitra/7n-rules/blob/40af57694a1eba7dde1dd324e48cebd4a0aade45/crates/rules-core/src/concerns/nginx_default_tpl_template.rs#L172",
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
        index: 14087usize,
        id: "41088548c28163cf",
        pattern: "sk-(?:proj|org)-[A-Za-z0-9\\-_]{12,}",
        engine: "Rust regex",
        url: "https://github.com/tinyhumansai/openhuman/blob/f86c53b1e13d8efe170eae8f787b71ac8a260205/src/core/log_redaction.rs#L42",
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
        index: 14340usize,
        id: "3d6b5a0626deea0f",
        pattern: "oa_(?:pat|agent|assignment)_[A-Za-z0-9._-]+",
        engine: "Rust regex",
        url: "https://github.com/OpenAgentsInc/openagents/blob/5f53c8baa780ea2078a6ec23df10796c34e7f0ac/crates/openagents-cli/src/computer.rs#L862",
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
        index: 3241usize,
        id: "faa25654801ae8b1",
        pattern: "(webpack|rspack)[/\\\\]hot[/\\\\]|(webpack|rspack)-dev-server[/\\\\]client|(webpack|rspack)-hot-middleware[/\\\\]client",
        engine: "Rust regex",
        url: "https://github.com/web-infra-dev/rspack/blob/19f07b50cccabb05ec3eae47c79fb4d0a6889d11/crates/rspack_plugin_lazy_compilation/src/plugin.rs#L27",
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
        index: 14624usize,
        id: "8829448cc7a56a9f",
        pattern: ":([A-Za-z][A-Za-z0-9_]*)|\\*",
        engine: "Rust regex",
        url: "https://github.com/wasmerio/anybuild/blob/0ab96cfc92a9b181c14aca277e35974df51b9ccd/crates/anybuild/src/providers/staticfile.rs#L29",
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
        index: 14482usize,
        id: "96393e4918e61a29",
        pattern: "(?:gh[psour]_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{22,})",
        engine: "Rust regex",
        url: "https://github.com/microsoft/agent-governance-toolkit/blob/46463ef8689433817fcc0c582a7881f515d4df15/agent-governance-rust/agentmesh-mcp/src/mcp/redactor.rs#L154",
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
        index: 14618usize,
        id: "e034fd639f2443b0",
        pattern: "(?:\\x0c|\\n-{3,}\\n|\\n\\* \\* \\*\\n)",
        engine: "Rust regex",
        url: "https://github.com/byteowlz/ingestr/blob/a403bfe1b3b1fd5f408d6b21a22b4da38eb7c60a/ingestr-cli/src/main.rs#L1450",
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
        index: 8139usize,
        id: "f567ffd34e5f2f89",
        pattern: "\\r\\n|[\\n\\r\\t\\f]",
        engine: "Rust regex",
        url: "https://github.com/medialab/xan/blob/60a89e5e2644400dec0f227f0d75ef3962ef92ed/src/util.rs#L549",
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
        index: 4588usize,
        id: "a8ca075844328383",
        pattern: "AND | OR",
        engine: "Rust regex",
        url: "https://github.com/meilisearch/meilisearch/blob/577f7af28942b71782eab1e59f44ad8296ce0a92/crates/meilisearch/src/routes/indexes/search_analytics.rs#L157",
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
        index: 13325usize,
        id: "6a5cb3141185c72a",
        pattern: "git-media|hawser|git-lfs",
        engine: "Rust regex",
        url: "https://github.com/facebook/sapling/blob/ec5a6d75a0f6cccccdeeb78195281fcc4b532f93/eden/mononoke/git/git_types/src/git_lfs.rs#L71",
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
        index: 13825usize,
        id: "1eb178020d8a029c",
        pattern: "true|false|null|/john/i?",
        engine: "Rust regex",
        url: "https://github.com/medialab/xan/blob/60a89e5e2644400dec0f227f0d75ef3962ef92ed/src/cmd/help.rs#L609",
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
];
mod measurements {
    use super::*;
    fn setup_native_cf4c9497ac46af00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CF4C9497AC46AF00,
        GROUP_NAME,
        "count_rust_a_za_z0_9_cf4c9497ac46af00"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cf4c9497ac46af00)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cf4c9497ac46af00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cf4c9497ac46af00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cf4c9497ac46af00)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cf4c9497ac46af00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cf4c9497ac46af00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cf4c9497ac46af00)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cf4c9497ac46af00)]
    #[bench::space_run(args = (8usize), setup = setup_native_cf4c9497ac46af00)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cf4c9497ac46af00)]
    #[bench::alternating(args = (10usize), setup = setup_native_cf4c9497ac46af00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cf4c9497ac46af00)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cf4c9497ac46af00)]
    fn native_cf4c9497ac46af00(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cf4c9497ac46af00"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf4c9497ac46af00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF4C9497AC46AF00,
        GROUP_NAME,
        "count_rust_a_za_z0_9_cf4c9497ac46af00"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf4c9497ac46af00)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf4c9497ac46af00)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf4c9497ac46af00)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf4c9497ac46af00)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf4c9497ac46af00)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf4c9497ac46af00)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf4c9497ac46af00)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf4c9497ac46af00)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf4c9497ac46af00)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf4c9497ac46af00)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf4c9497ac46af00)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf4c9497ac46af00)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf4c9497ac46af00)]
    fn reference_cf4c9497ac46af00(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf4c9497ac46af00"
        );
        std::hint::black_box(result)
    }
    fn setup_native_722803dd7b1a63c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_722803DD7B1A63C1, GROUP_NAME, "count_rust_n_t_722803dd7b1a63c1")]
    #[bench::empty(args = (0usize), setup = setup_native_722803dd7b1a63c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_722803dd7b1a63c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_722803dd7b1a63c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_722803dd7b1a63c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_722803dd7b1a63c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_722803dd7b1a63c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_722803dd7b1a63c1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_722803dd7b1a63c1)]
    #[bench::space_run(args = (8usize), setup = setup_native_722803dd7b1a63c1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_722803dd7b1a63c1)]
    #[bench::alternating(args = (10usize), setup = setup_native_722803dd7b1a63c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_722803dd7b1a63c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_722803dd7b1a63c1)]
    fn native_722803dd7b1a63c1(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_722803dd7b1a63c1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_722803dd7b1a63c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_722803DD7B1A63C1,
        GROUP_NAME,
        "count_rust_n_t_722803dd7b1a63c1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_722803dd7b1a63c1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_722803dd7b1a63c1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_722803dd7b1a63c1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_722803dd7b1a63c1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_722803dd7b1a63c1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_722803dd7b1a63c1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_722803dd7b1a63c1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_722803dd7b1a63c1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_722803dd7b1a63c1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_722803dd7b1a63c1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_722803dd7b1a63c1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_722803dd7b1a63c1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_722803dd7b1a63c1)]
    fn reference_722803dd7b1a63c1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_722803dd7b1a63c1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c490ed4c4d662a7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_C490ED4C4D662A7C, GROUP_NAME, "count_rust_n_t_c490ed4c4d662a7c")]
    #[bench::empty(args = (0usize), setup = setup_native_c490ed4c4d662a7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c490ed4c4d662a7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c490ed4c4d662a7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c490ed4c4d662a7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c490ed4c4d662a7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c490ed4c4d662a7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c490ed4c4d662a7c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c490ed4c4d662a7c)]
    #[bench::space_run(args = (8usize), setup = setup_native_c490ed4c4d662a7c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c490ed4c4d662a7c)]
    #[bench::alternating(args = (10usize), setup = setup_native_c490ed4c4d662a7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c490ed4c4d662a7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c490ed4c4d662a7c)]
    fn native_c490ed4c4d662a7c(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c490ed4c4d662a7c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c490ed4c4d662a7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C490ED4C4D662A7C,
        GROUP_NAME,
        "count_rust_n_t_c490ed4c4d662a7c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c490ed4c4d662a7c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c490ed4c4d662a7c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c490ed4c4d662a7c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c490ed4c4d662a7c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c490ed4c4d662a7c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c490ed4c4d662a7c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c490ed4c4d662a7c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c490ed4c4d662a7c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c490ed4c4d662a7c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c490ed4c4d662a7c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c490ed4c4d662a7c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c490ed4c4d662a7c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c490ed4c4d662a7c)]
    fn reference_c490ed4c4d662a7c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c490ed4c4d662a7c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_791d4d7ede7b93b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_791D4D7EDE7B93B8,
        GROUP_NAME,
        "count_rust_users_home_a_za_791d4d7ede7b93b8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_791d4d7ede7b93b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_791d4d7ede7b93b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_791d4d7ede7b93b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_791d4d7ede7b93b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_791d4d7ede7b93b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_791d4d7ede7b93b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_791d4d7ede7b93b8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_791d4d7ede7b93b8)]
    #[bench::space_run(args = (8usize), setup = setup_native_791d4d7ede7b93b8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_791d4d7ede7b93b8)]
    #[bench::alternating(args = (10usize), setup = setup_native_791d4d7ede7b93b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_791d4d7ede7b93b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_791d4d7ede7b93b8)]
    fn native_791d4d7ede7b93b8(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_791d4d7ede7b93b8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_791d4d7ede7b93b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_791D4D7EDE7B93B8,
        GROUP_NAME,
        "count_rust_users_home_a_za_791d4d7ede7b93b8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_791d4d7ede7b93b8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_791d4d7ede7b93b8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_791d4d7ede7b93b8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_791d4d7ede7b93b8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_791d4d7ede7b93b8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_791d4d7ede7b93b8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_791d4d7ede7b93b8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_791d4d7ede7b93b8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_791d4d7ede7b93b8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_791d4d7ede7b93b8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_791d4d7ede7b93b8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_791d4d7ede7b93b8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_791d4d7ede7b93b8)]
    fn reference_791d4d7ede7b93b8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_791d4d7ede7b93b8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_34390546127ff210(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_34390546127FF210,
        GROUP_NAME,
        "count_rust_pattern_34390546127ff210"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_34390546127ff210)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_34390546127ff210)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_34390546127ff210)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_34390546127ff210)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_34390546127ff210)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_34390546127ff210)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_34390546127ff210)]
    #[bench::zero_run(args = (7usize), setup = setup_native_34390546127ff210)]
    #[bench::space_run(args = (8usize), setup = setup_native_34390546127ff210)]
    #[bench::newline_run(args = (9usize), setup = setup_native_34390546127ff210)]
    #[bench::alternating(args = (10usize), setup = setup_native_34390546127ff210)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_34390546127ff210)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_34390546127ff210)]
    fn native_34390546127ff210(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_34390546127ff210"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_34390546127ff210(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_34390546127FF210,
        GROUP_NAME,
        "count_rust_pattern_34390546127ff210"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_34390546127ff210)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_34390546127ff210)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_34390546127ff210)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_34390546127ff210)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_34390546127ff210)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_34390546127ff210)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_34390546127ff210)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_34390546127ff210)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_34390546127ff210)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_34390546127ff210)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_34390546127ff210)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_34390546127ff210)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_34390546127ff210)]
    fn reference_34390546127ff210(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_34390546127ff210"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cf193b2176db0136(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CF193B2176DB0136,
        GROUP_NAME,
        "count_rust_github_pat_ghp_gho_cf193b2176db0136"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cf193b2176db0136)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cf193b2176db0136)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cf193b2176db0136)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cf193b2176db0136)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cf193b2176db0136)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cf193b2176db0136)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cf193b2176db0136)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cf193b2176db0136)]
    #[bench::space_run(args = (8usize), setup = setup_native_cf193b2176db0136)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cf193b2176db0136)]
    #[bench::alternating(args = (10usize), setup = setup_native_cf193b2176db0136)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cf193b2176db0136)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cf193b2176db0136)]
    fn native_cf193b2176db0136(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cf193b2176db0136"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf193b2176db0136(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF193B2176DB0136,
        GROUP_NAME,
        "count_rust_github_pat_ghp_gho_cf193b2176db0136"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf193b2176db0136)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf193b2176db0136)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf193b2176db0136)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf193b2176db0136)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf193b2176db0136)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf193b2176db0136)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf193b2176db0136)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf193b2176db0136)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf193b2176db0136)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf193b2176db0136)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf193b2176db0136)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf193b2176db0136)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf193b2176db0136)]
    fn reference_cf193b2176db0136(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf193b2176db0136"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e93511c763e30912(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E93511C763E30912,
        GROUP_NAME,
        "count_rust_inf_inf_inf_e93511c763e30912"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e93511c763e30912)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e93511c763e30912)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e93511c763e30912)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e93511c763e30912)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e93511c763e30912)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e93511c763e30912)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e93511c763e30912)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e93511c763e30912)]
    #[bench::space_run(args = (8usize), setup = setup_native_e93511c763e30912)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e93511c763e30912)]
    #[bench::alternating(args = (10usize), setup = setup_native_e93511c763e30912)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e93511c763e30912)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e93511c763e30912)]
    fn native_e93511c763e30912(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e93511c763e30912"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e93511c763e30912(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E93511C763E30912,
        GROUP_NAME,
        "count_rust_inf_inf_inf_e93511c763e30912"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e93511c763e30912)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e93511c763e30912)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e93511c763e30912)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e93511c763e30912)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e93511c763e30912)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e93511c763e30912)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e93511c763e30912)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e93511c763e30912)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e93511c763e30912)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e93511c763e30912)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e93511c763e30912)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e93511c763e30912)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e93511c763e30912)]
    fn reference_e93511c763e30912(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e93511c763e30912"
        );
        std::hint::black_box(result)
    }
    fn setup_native_91effba132942ab5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_91EFFBA132942AB5,
        GROUP_NAME,
        "count_rust_identifier_0x_0_9a_91effba132942ab5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_91effba132942ab5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_91effba132942ab5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_91effba132942ab5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_91effba132942ab5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_91effba132942ab5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_91effba132942ab5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_91effba132942ab5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_91effba132942ab5)]
    #[bench::space_run(args = (8usize), setup = setup_native_91effba132942ab5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_91effba132942ab5)]
    #[bench::alternating(args = (10usize), setup = setup_native_91effba132942ab5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_91effba132942ab5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_91effba132942ab5)]
    fn native_91effba132942ab5(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_91effba132942ab5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_91effba132942ab5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_91EFFBA132942AB5,
        GROUP_NAME,
        "count_rust_identifier_0x_0_9a_91effba132942ab5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_91effba132942ab5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_91effba132942ab5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_91effba132942ab5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_91effba132942ab5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_91effba132942ab5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_91effba132942ab5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_91effba132942ab5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_91effba132942ab5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_91effba132942ab5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_91effba132942ab5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_91effba132942ab5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_91effba132942ab5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_91effba132942ab5)]
    fn reference_91effba132942ab5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_91effba132942ab5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_84079cd958415778(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_84079CD958415778,
        GROUP_NAME,
        "count_rust_napi_build_version_node_84079cd958415778"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_84079cd958415778)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_84079cd958415778)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_84079cd958415778)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_84079cd958415778)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_84079cd958415778)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_84079cd958415778)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_84079cd958415778)]
    #[bench::zero_run(args = (7usize), setup = setup_native_84079cd958415778)]
    #[bench::space_run(args = (8usize), setup = setup_native_84079cd958415778)]
    #[bench::newline_run(args = (9usize), setup = setup_native_84079cd958415778)]
    #[bench::alternating(args = (10usize), setup = setup_native_84079cd958415778)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_84079cd958415778)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_84079cd958415778)]
    fn native_84079cd958415778(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_84079cd958415778"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_84079cd958415778(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_84079CD958415778,
        GROUP_NAME,
        "count_rust_napi_build_version_node_84079cd958415778"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_84079cd958415778)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_84079cd958415778)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_84079cd958415778)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_84079cd958415778)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_84079cd958415778)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_84079cd958415778)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_84079cd958415778)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_84079cd958415778)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_84079cd958415778)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_84079cd958415778)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_84079cd958415778)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_84079cd958415778)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_84079cd958415778)]
    fn reference_84079cd958415778(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_84079cd958415778"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9fb6a9764c7e3a1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9FB6A9764C7E3A1D,
        GROUP_NAME,
        "count_rust_x_and_or_not_9fb6a9764c7e3a1d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9fb6a9764c7e3a1d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9fb6a9764c7e3a1d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9fb6a9764c7e3a1d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9fb6a9764c7e3a1d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9fb6a9764c7e3a1d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9fb6a9764c7e3a1d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9fb6a9764c7e3a1d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9fb6a9764c7e3a1d)]
    #[bench::space_run(args = (8usize), setup = setup_native_9fb6a9764c7e3a1d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9fb6a9764c7e3a1d)]
    #[bench::alternating(args = (10usize), setup = setup_native_9fb6a9764c7e3a1d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9fb6a9764c7e3a1d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9fb6a9764c7e3a1d)]
    fn native_9fb6a9764c7e3a1d(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9fb6a9764c7e3a1d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9fb6a9764c7e3a1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9FB6A9764C7E3A1D,
        GROUP_NAME,
        "count_rust_x_and_or_not_9fb6a9764c7e3a1d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9fb6a9764c7e3a1d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9fb6a9764c7e3a1d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9fb6a9764c7e3a1d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9fb6a9764c7e3a1d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9fb6a9764c7e3a1d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9fb6a9764c7e3a1d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9fb6a9764c7e3a1d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9fb6a9764c7e3a1d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9fb6a9764c7e3a1d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9fb6a9764c7e3a1d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9fb6a9764c7e3a1d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9fb6a9764c7e3a1d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9fb6a9764c7e3a1d)]
    fn reference_9fb6a9764c7e3a1d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9fb6a9764c7e3a1d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_856b67a453525691(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_856B67A453525691,
        GROUP_NAME,
        "count_rust_nan_nan_nan_856b67a453525691"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_856b67a453525691)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_856b67a453525691)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_856b67a453525691)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_856b67a453525691)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_856b67a453525691)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_856b67a453525691)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_856b67a453525691)]
    #[bench::zero_run(args = (7usize), setup = setup_native_856b67a453525691)]
    #[bench::space_run(args = (8usize), setup = setup_native_856b67a453525691)]
    #[bench::newline_run(args = (9usize), setup = setup_native_856b67a453525691)]
    #[bench::alternating(args = (10usize), setup = setup_native_856b67a453525691)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_856b67a453525691)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_856b67a453525691)]
    fn native_856b67a453525691(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_856b67a453525691"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_856b67a453525691(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_856B67A453525691,
        GROUP_NAME,
        "count_rust_nan_nan_nan_856b67a453525691"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_856b67a453525691)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_856b67a453525691)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_856b67a453525691)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_856b67a453525691)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_856b67a453525691)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_856b67a453525691)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_856b67a453525691)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_856b67a453525691)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_856b67a453525691)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_856b67a453525691)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_856b67a453525691)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_856b67a453525691)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_856b67a453525691)]
    fn reference_856b67a453525691(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_856b67a453525691"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d14ff4f078348e04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D14FF4F078348E04,
        GROUP_NAME,
        "count_rust_eq_in_as_d14ff4f078348e04"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d14ff4f078348e04)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d14ff4f078348e04)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d14ff4f078348e04)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d14ff4f078348e04)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d14ff4f078348e04)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d14ff4f078348e04)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d14ff4f078348e04)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d14ff4f078348e04)]
    #[bench::space_run(args = (8usize), setup = setup_native_d14ff4f078348e04)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d14ff4f078348e04)]
    #[bench::alternating(args = (10usize), setup = setup_native_d14ff4f078348e04)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d14ff4f078348e04)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d14ff4f078348e04)]
    fn native_d14ff4f078348e04(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d14ff4f078348e04"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d14ff4f078348e04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D14FF4F078348E04,
        GROUP_NAME,
        "count_rust_eq_in_as_d14ff4f078348e04"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d14ff4f078348e04)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d14ff4f078348e04)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d14ff4f078348e04)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d14ff4f078348e04)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d14ff4f078348e04)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d14ff4f078348e04)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d14ff4f078348e04)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d14ff4f078348e04)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d14ff4f078348e04)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d14ff4f078348e04)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d14ff4f078348e04)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d14ff4f078348e04)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d14ff4f078348e04)]
    fn reference_d14ff4f078348e04(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d14ff4f078348e04"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2ede8bb0b27f35c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2EDE8BB0B27F35C3,
        GROUP_NAME,
        "count_rust_n_t_m_s_2ede8bb0b27f35c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2ede8bb0b27f35c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2ede8bb0b27f35c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2ede8bb0b27f35c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2ede8bb0b27f35c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2ede8bb0b27f35c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2ede8bb0b27f35c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2ede8bb0b27f35c3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2ede8bb0b27f35c3)]
    #[bench::space_run(args = (8usize), setup = setup_native_2ede8bb0b27f35c3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2ede8bb0b27f35c3)]
    #[bench::alternating(args = (10usize), setup = setup_native_2ede8bb0b27f35c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2ede8bb0b27f35c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2ede8bb0b27f35c3)]
    fn native_2ede8bb0b27f35c3(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2ede8bb0b27f35c3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2ede8bb0b27f35c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2EDE8BB0B27F35C3,
        GROUP_NAME,
        "count_rust_n_t_m_s_2ede8bb0b27f35c3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2ede8bb0b27f35c3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2ede8bb0b27f35c3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2ede8bb0b27f35c3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2ede8bb0b27f35c3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2ede8bb0b27f35c3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2ede8bb0b27f35c3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2ede8bb0b27f35c3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2ede8bb0b27f35c3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2ede8bb0b27f35c3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2ede8bb0b27f35c3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2ede8bb0b27f35c3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2ede8bb0b27f35c3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2ede8bb0b27f35c3)]
    fn reference_2ede8bb0b27f35c3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2ede8bb0b27f35c3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c6e0075500c9fc15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C6E0075500C9FC15,
        GROUP_NAME,
        "count_rust_default_user_enable_wsl1_c6e0075500c9fc15"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c6e0075500c9fc15)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c6e0075500c9fc15)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c6e0075500c9fc15)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c6e0075500c9fc15)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c6e0075500c9fc15)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c6e0075500c9fc15)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c6e0075500c9fc15)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c6e0075500c9fc15)]
    #[bench::space_run(args = (8usize), setup = setup_native_c6e0075500c9fc15)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c6e0075500c9fc15)]
    #[bench::alternating(args = (10usize), setup = setup_native_c6e0075500c9fc15)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c6e0075500c9fc15)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c6e0075500c9fc15)]
    fn native_c6e0075500c9fc15(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c6e0075500c9fc15"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c6e0075500c9fc15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C6E0075500C9FC15,
        GROUP_NAME,
        "count_rust_default_user_enable_wsl1_c6e0075500c9fc15"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c6e0075500c9fc15)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c6e0075500c9fc15)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c6e0075500c9fc15)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c6e0075500c9fc15)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c6e0075500c9fc15)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c6e0075500c9fc15)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c6e0075500c9fc15)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c6e0075500c9fc15)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c6e0075500c9fc15)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c6e0075500c9fc15)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c6e0075500c9fc15)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c6e0075500c9fc15)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c6e0075500c9fc15)]
    fn reference_c6e0075500c9fc15(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c6e0075500c9fc15"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cc73a04e0ccb19a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CC73A04E0CCB19A5,
        GROUP_NAME,
        "count_rust_node_modules_webpack_node_cc73a04e0ccb19a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cc73a04e0ccb19a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cc73a04e0ccb19a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cc73a04e0ccb19a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cc73a04e0ccb19a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cc73a04e0ccb19a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cc73a04e0ccb19a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cc73a04e0ccb19a5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cc73a04e0ccb19a5)]
    #[bench::space_run(args = (8usize), setup = setup_native_cc73a04e0ccb19a5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cc73a04e0ccb19a5)]
    #[bench::alternating(args = (10usize), setup = setup_native_cc73a04e0ccb19a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cc73a04e0ccb19a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cc73a04e0ccb19a5)]
    fn native_cc73a04e0ccb19a5(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cc73a04e0ccb19a5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc73a04e0ccb19a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC73A04E0CCB19A5,
        GROUP_NAME,
        "count_rust_node_modules_webpack_node_cc73a04e0ccb19a5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc73a04e0ccb19a5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc73a04e0ccb19a5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc73a04e0ccb19a5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc73a04e0ccb19a5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc73a04e0ccb19a5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc73a04e0ccb19a5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc73a04e0ccb19a5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc73a04e0ccb19a5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc73a04e0ccb19a5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc73a04e0ccb19a5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc73a04e0ccb19a5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc73a04e0ccb19a5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc73a04e0ccb19a5)]
    fn reference_cc73a04e0ccb19a5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc73a04e0ccb19a5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bef39ecff2086da1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BEF39ECFF2086DA1,
        GROUP_NAME,
        "count_rust_js_css_bef39ecff2086da1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bef39ecff2086da1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bef39ecff2086da1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bef39ecff2086da1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bef39ecff2086da1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bef39ecff2086da1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bef39ecff2086da1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bef39ecff2086da1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bef39ecff2086da1)]
    #[bench::space_run(args = (8usize), setup = setup_native_bef39ecff2086da1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bef39ecff2086da1)]
    #[bench::alternating(args = (10usize), setup = setup_native_bef39ecff2086da1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bef39ecff2086da1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bef39ecff2086da1)]
    fn native_bef39ecff2086da1(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bef39ecff2086da1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bef39ecff2086da1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BEF39ECFF2086DA1,
        GROUP_NAME,
        "count_rust_js_css_bef39ecff2086da1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bef39ecff2086da1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bef39ecff2086da1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bef39ecff2086da1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bef39ecff2086da1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bef39ecff2086da1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bef39ecff2086da1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bef39ecff2086da1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bef39ecff2086da1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bef39ecff2086da1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bef39ecff2086da1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bef39ecff2086da1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bef39ecff2086da1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bef39ecff2086da1)]
    fn reference_bef39ecff2086da1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bef39ecff2086da1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_41088548c28163cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_41088548C28163CF,
        GROUP_NAME,
        "count_rust_sk_proj_org_a_41088548c28163cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_41088548c28163cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_41088548c28163cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_41088548c28163cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_41088548c28163cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_41088548c28163cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_41088548c28163cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_41088548c28163cf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_41088548c28163cf)]
    #[bench::space_run(args = (8usize), setup = setup_native_41088548c28163cf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_41088548c28163cf)]
    #[bench::alternating(args = (10usize), setup = setup_native_41088548c28163cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_41088548c28163cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_41088548c28163cf)]
    fn native_41088548c28163cf(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_41088548c28163cf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_41088548c28163cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_41088548C28163CF,
        GROUP_NAME,
        "count_rust_sk_proj_org_a_41088548c28163cf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_41088548c28163cf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_41088548c28163cf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_41088548c28163cf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_41088548c28163cf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_41088548c28163cf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_41088548c28163cf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_41088548c28163cf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_41088548c28163cf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_41088548c28163cf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_41088548c28163cf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_41088548c28163cf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_41088548c28163cf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_41088548c28163cf)]
    fn reference_41088548c28163cf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_41088548c28163cf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3d6b5a0626deea0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3D6B5A0626DEEA0F,
        GROUP_NAME,
        "count_rust_oa_pat_agent_assignment_3d6b5a0626deea0f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3d6b5a0626deea0f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3d6b5a0626deea0f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3d6b5a0626deea0f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3d6b5a0626deea0f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3d6b5a0626deea0f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3d6b5a0626deea0f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3d6b5a0626deea0f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3d6b5a0626deea0f)]
    #[bench::space_run(args = (8usize), setup = setup_native_3d6b5a0626deea0f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3d6b5a0626deea0f)]
    #[bench::alternating(args = (10usize), setup = setup_native_3d6b5a0626deea0f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3d6b5a0626deea0f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3d6b5a0626deea0f)]
    fn native_3d6b5a0626deea0f(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3d6b5a0626deea0f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3d6b5a0626deea0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3D6B5A0626DEEA0F,
        GROUP_NAME,
        "count_rust_oa_pat_agent_assignment_3d6b5a0626deea0f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3d6b5a0626deea0f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3d6b5a0626deea0f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3d6b5a0626deea0f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3d6b5a0626deea0f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3d6b5a0626deea0f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3d6b5a0626deea0f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3d6b5a0626deea0f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3d6b5a0626deea0f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3d6b5a0626deea0f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3d6b5a0626deea0f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3d6b5a0626deea0f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3d6b5a0626deea0f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3d6b5a0626deea0f)]
    fn reference_3d6b5a0626deea0f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3d6b5a0626deea0f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_faa25654801ae8b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FAA25654801AE8B1,
        GROUP_NAME,
        "count_rust_webpack_rspack_hot_webpack_faa25654801ae8b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_faa25654801ae8b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_faa25654801ae8b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_faa25654801ae8b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_faa25654801ae8b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_faa25654801ae8b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_faa25654801ae8b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_faa25654801ae8b1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_faa25654801ae8b1)]
    #[bench::space_run(args = (8usize), setup = setup_native_faa25654801ae8b1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_faa25654801ae8b1)]
    #[bench::alternating(args = (10usize), setup = setup_native_faa25654801ae8b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_faa25654801ae8b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_faa25654801ae8b1)]
    fn native_faa25654801ae8b1(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_faa25654801ae8b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_faa25654801ae8b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FAA25654801AE8B1,
        GROUP_NAME,
        "count_rust_webpack_rspack_hot_webpack_faa25654801ae8b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_faa25654801ae8b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_faa25654801ae8b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_faa25654801ae8b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_faa25654801ae8b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_faa25654801ae8b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_faa25654801ae8b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_faa25654801ae8b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_faa25654801ae8b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_faa25654801ae8b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_faa25654801ae8b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_faa25654801ae8b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_faa25654801ae8b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_faa25654801ae8b1)]
    fn reference_faa25654801ae8b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_faa25654801ae8b1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8829448cc7a56a9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8829448CC7A56A9F,
        GROUP_NAME,
        "count_rust_a_za_z_a_8829448cc7a56a9f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8829448cc7a56a9f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8829448cc7a56a9f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8829448cc7a56a9f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8829448cc7a56a9f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8829448cc7a56a9f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8829448cc7a56a9f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8829448cc7a56a9f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8829448cc7a56a9f)]
    #[bench::space_run(args = (8usize), setup = setup_native_8829448cc7a56a9f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8829448cc7a56a9f)]
    #[bench::alternating(args = (10usize), setup = setup_native_8829448cc7a56a9f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8829448cc7a56a9f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8829448cc7a56a9f)]
    fn native_8829448cc7a56a9f(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8829448cc7a56a9f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8829448cc7a56a9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8829448CC7A56A9F,
        GROUP_NAME,
        "count_rust_a_za_z_a_8829448cc7a56a9f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8829448cc7a56a9f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8829448cc7a56a9f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8829448cc7a56a9f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8829448cc7a56a9f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8829448cc7a56a9f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8829448cc7a56a9f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8829448cc7a56a9f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8829448cc7a56a9f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8829448cc7a56a9f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8829448cc7a56a9f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8829448cc7a56a9f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8829448cc7a56a9f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8829448cc7a56a9f)]
    fn reference_8829448cc7a56a9f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8829448cc7a56a9f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_96393e4918e61a29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_96393E4918E61A29,
        GROUP_NAME,
        "count_rust_gh_psour_a_za_96393e4918e61a29"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_96393e4918e61a29)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_96393e4918e61a29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_96393e4918e61a29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_96393e4918e61a29)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_96393e4918e61a29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_96393e4918e61a29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_96393e4918e61a29)]
    #[bench::zero_run(args = (7usize), setup = setup_native_96393e4918e61a29)]
    #[bench::space_run(args = (8usize), setup = setup_native_96393e4918e61a29)]
    #[bench::newline_run(args = (9usize), setup = setup_native_96393e4918e61a29)]
    #[bench::alternating(args = (10usize), setup = setup_native_96393e4918e61a29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_96393e4918e61a29)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_96393e4918e61a29)]
    fn native_96393e4918e61a29(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_96393e4918e61a29"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_96393e4918e61a29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_96393E4918E61A29,
        GROUP_NAME,
        "count_rust_gh_psour_a_za_96393e4918e61a29"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_96393e4918e61a29)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_96393e4918e61a29)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_96393e4918e61a29)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_96393e4918e61a29)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_96393e4918e61a29)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_96393e4918e61a29)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_96393e4918e61a29)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_96393e4918e61a29)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_96393e4918e61a29)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_96393e4918e61a29)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_96393e4918e61a29)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_96393e4918e61a29)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_96393e4918e61a29)]
    fn reference_96393e4918e61a29(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_96393e4918e61a29"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e034fd639f2443b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E034FD639F2443B0,
        GROUP_NAME,
        "count_rust_x0c_n_3_n_e034fd639f2443b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e034fd639f2443b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e034fd639f2443b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e034fd639f2443b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e034fd639f2443b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e034fd639f2443b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e034fd639f2443b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e034fd639f2443b0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e034fd639f2443b0)]
    #[bench::space_run(args = (8usize), setup = setup_native_e034fd639f2443b0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e034fd639f2443b0)]
    #[bench::alternating(args = (10usize), setup = setup_native_e034fd639f2443b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e034fd639f2443b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e034fd639f2443b0)]
    fn native_e034fd639f2443b0(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e034fd639f2443b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e034fd639f2443b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E034FD639F2443B0,
        GROUP_NAME,
        "count_rust_x0c_n_3_n_e034fd639f2443b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e034fd639f2443b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e034fd639f2443b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e034fd639f2443b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e034fd639f2443b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e034fd639f2443b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e034fd639f2443b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e034fd639f2443b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e034fd639f2443b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e034fd639f2443b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e034fd639f2443b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e034fd639f2443b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e034fd639f2443b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e034fd639f2443b0)]
    fn reference_e034fd639f2443b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e034fd639f2443b0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f567ffd34e5f2f89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F567FFD34E5F2F89,
        GROUP_NAME,
        "count_rust_r_n_n_r_f567ffd34e5f2f89"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f567ffd34e5f2f89)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f567ffd34e5f2f89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f567ffd34e5f2f89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f567ffd34e5f2f89)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f567ffd34e5f2f89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f567ffd34e5f2f89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f567ffd34e5f2f89)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f567ffd34e5f2f89)]
    #[bench::space_run(args = (8usize), setup = setup_native_f567ffd34e5f2f89)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f567ffd34e5f2f89)]
    #[bench::alternating(args = (10usize), setup = setup_native_f567ffd34e5f2f89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f567ffd34e5f2f89)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f567ffd34e5f2f89)]
    fn native_f567ffd34e5f2f89(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f567ffd34e5f2f89"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f567ffd34e5f2f89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F567FFD34E5F2F89,
        GROUP_NAME,
        "count_rust_r_n_n_r_f567ffd34e5f2f89"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f567ffd34e5f2f89)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f567ffd34e5f2f89)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f567ffd34e5f2f89)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f567ffd34e5f2f89)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f567ffd34e5f2f89)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f567ffd34e5f2f89)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f567ffd34e5f2f89)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f567ffd34e5f2f89)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f567ffd34e5f2f89)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f567ffd34e5f2f89)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f567ffd34e5f2f89)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f567ffd34e5f2f89)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f567ffd34e5f2f89)]
    fn reference_f567ffd34e5f2f89(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f567ffd34e5f2f89"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a8ca075844328383(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A8CA075844328383,
        GROUP_NAME,
        "count_rust_and_or_a8ca075844328383"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a8ca075844328383)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a8ca075844328383)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a8ca075844328383)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a8ca075844328383)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a8ca075844328383)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a8ca075844328383)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a8ca075844328383)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a8ca075844328383)]
    #[bench::space_run(args = (8usize), setup = setup_native_a8ca075844328383)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a8ca075844328383)]
    #[bench::alternating(args = (10usize), setup = setup_native_a8ca075844328383)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a8ca075844328383)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a8ca075844328383)]
    fn native_a8ca075844328383(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a8ca075844328383"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a8ca075844328383(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A8CA075844328383,
        GROUP_NAME,
        "count_rust_and_or_a8ca075844328383"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a8ca075844328383)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a8ca075844328383)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a8ca075844328383)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a8ca075844328383)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a8ca075844328383)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a8ca075844328383)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a8ca075844328383)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a8ca075844328383)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a8ca075844328383)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a8ca075844328383)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a8ca075844328383)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a8ca075844328383)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a8ca075844328383)]
    fn reference_a8ca075844328383(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a8ca075844328383"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6a5cb3141185c72a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6A5CB3141185C72A,
        GROUP_NAME,
        "count_rust_git_media_hawser_git_6a5cb3141185c72a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6a5cb3141185c72a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6a5cb3141185c72a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6a5cb3141185c72a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6a5cb3141185c72a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6a5cb3141185c72a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6a5cb3141185c72a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6a5cb3141185c72a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6a5cb3141185c72a)]
    #[bench::space_run(args = (8usize), setup = setup_native_6a5cb3141185c72a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6a5cb3141185c72a)]
    #[bench::alternating(args = (10usize), setup = setup_native_6a5cb3141185c72a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6a5cb3141185c72a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6a5cb3141185c72a)]
    fn native_6a5cb3141185c72a(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6a5cb3141185c72a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a5cb3141185c72a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A5CB3141185C72A,
        GROUP_NAME,
        "count_rust_git_media_hawser_git_6a5cb3141185c72a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a5cb3141185c72a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a5cb3141185c72a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a5cb3141185c72a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a5cb3141185c72a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a5cb3141185c72a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a5cb3141185c72a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a5cb3141185c72a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a5cb3141185c72a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a5cb3141185c72a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a5cb3141185c72a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a5cb3141185c72a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a5cb3141185c72a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a5cb3141185c72a)]
    fn reference_6a5cb3141185c72a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a5cb3141185c72a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1eb178020d8a029c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1EB178020D8A029C,
        GROUP_NAME,
        "count_rust_true_false_null_john_1eb178020d8a029c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1eb178020d8a029c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1eb178020d8a029c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1eb178020d8a029c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1eb178020d8a029c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1eb178020d8a029c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1eb178020d8a029c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1eb178020d8a029c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1eb178020d8a029c)]
    #[bench::space_run(args = (8usize), setup = setup_native_1eb178020d8a029c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1eb178020d8a029c)]
    #[bench::alternating(args = (10usize), setup = setup_native_1eb178020d8a029c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1eb178020d8a029c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1eb178020d8a029c)]
    fn native_1eb178020d8a029c(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1eb178020d8a029c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1eb178020d8a029c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1EB178020D8A029C,
        GROUP_NAME,
        "count_rust_true_false_null_john_1eb178020d8a029c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1eb178020d8a029c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1eb178020d8a029c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1eb178020d8a029c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1eb178020d8a029c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1eb178020d8a029c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1eb178020d8a029c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1eb178020d8a029c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1eb178020d8a029c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1eb178020d8a029c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1eb178020d8a029c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1eb178020d8a029c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1eb178020d8a029c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1eb178020d8a029c)]
    fn reference_1eb178020d8a029c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1eb178020d8a029c"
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
                criterion::BenchmarkId::new(NATIVE_CF4C9497AC46AF00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cf4c9497ac46af00(regime);
                    bencher.iter(|| native_cf4c9497ac46af00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF4C9497AC46AF00.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf4c9497ac46af00(regime);
                    bencher.iter(|| reference_cf4c9497ac46af00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_722803DD7B1A63C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_722803dd7b1a63c1(regime);
                    bencher.iter(|| native_722803dd7b1a63c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_722803DD7B1A63C1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_722803dd7b1a63c1(regime);
                    bencher.iter(|| reference_722803dd7b1a63c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C490ED4C4D662A7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c490ed4c4d662a7c(regime);
                    bencher.iter(|| native_c490ed4c4d662a7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C490ED4C4D662A7C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c490ed4c4d662a7c(regime);
                    bencher.iter(|| reference_c490ed4c4d662a7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_791D4D7EDE7B93B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_791d4d7ede7b93b8(regime);
                    bencher.iter(|| native_791d4d7ede7b93b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_791D4D7EDE7B93B8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_791d4d7ede7b93b8(regime);
                    bencher.iter(|| reference_791d4d7ede7b93b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_34390546127FF210.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_34390546127ff210(regime);
                    bencher.iter(|| native_34390546127ff210(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_34390546127FF210.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_34390546127ff210(regime);
                    bencher.iter(|| reference_34390546127ff210(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CF193B2176DB0136.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cf193b2176db0136(regime);
                    bencher.iter(|| native_cf193b2176db0136(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF193B2176DB0136.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf193b2176db0136(regime);
                    bencher.iter(|| reference_cf193b2176db0136(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E93511C763E30912.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e93511c763e30912(regime);
                    bencher.iter(|| native_e93511c763e30912(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E93511C763E30912.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e93511c763e30912(regime);
                    bencher.iter(|| reference_e93511c763e30912(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_91EFFBA132942AB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_91effba132942ab5(regime);
                    bencher.iter(|| native_91effba132942ab5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_91EFFBA132942AB5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_91effba132942ab5(regime);
                    bencher.iter(|| reference_91effba132942ab5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_84079CD958415778.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_84079cd958415778(regime);
                    bencher.iter(|| native_84079cd958415778(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_84079CD958415778.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_84079cd958415778(regime);
                    bencher.iter(|| reference_84079cd958415778(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9FB6A9764C7E3A1D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9fb6a9764c7e3a1d(regime);
                    bencher.iter(|| native_9fb6a9764c7e3a1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9FB6A9764C7E3A1D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9fb6a9764c7e3a1d(regime);
                    bencher.iter(|| reference_9fb6a9764c7e3a1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_856B67A453525691.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_856b67a453525691(regime);
                    bencher.iter(|| native_856b67a453525691(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_856B67A453525691.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_856b67a453525691(regime);
                    bencher.iter(|| reference_856b67a453525691(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D14FF4F078348E04.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d14ff4f078348e04(regime);
                    bencher.iter(|| native_d14ff4f078348e04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D14FF4F078348E04.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d14ff4f078348e04(regime);
                    bencher.iter(|| reference_d14ff4f078348e04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2EDE8BB0B27F35C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2ede8bb0b27f35c3(regime);
                    bencher.iter(|| native_2ede8bb0b27f35c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2EDE8BB0B27F35C3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2ede8bb0b27f35c3(regime);
                    bencher.iter(|| reference_2ede8bb0b27f35c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C6E0075500C9FC15.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c6e0075500c9fc15(regime);
                    bencher.iter(|| native_c6e0075500c9fc15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C6E0075500C9FC15.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c6e0075500c9fc15(regime);
                    bencher.iter(|| reference_c6e0075500c9fc15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CC73A04E0CCB19A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cc73a04e0ccb19a5(regime);
                    bencher.iter(|| native_cc73a04e0ccb19a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC73A04E0CCB19A5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc73a04e0ccb19a5(regime);
                    bencher.iter(|| reference_cc73a04e0ccb19a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BEF39ECFF2086DA1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bef39ecff2086da1(regime);
                    bencher.iter(|| native_bef39ecff2086da1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BEF39ECFF2086DA1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bef39ecff2086da1(regime);
                    bencher.iter(|| reference_bef39ecff2086da1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_41088548C28163CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_41088548c28163cf(regime);
                    bencher.iter(|| native_41088548c28163cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_41088548C28163CF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_41088548c28163cf(regime);
                    bencher.iter(|| reference_41088548c28163cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3D6B5A0626DEEA0F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3d6b5a0626deea0f(regime);
                    bencher.iter(|| native_3d6b5a0626deea0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3D6B5A0626DEEA0F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3d6b5a0626deea0f(regime);
                    bencher.iter(|| reference_3d6b5a0626deea0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FAA25654801AE8B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_faa25654801ae8b1(regime);
                    bencher.iter(|| native_faa25654801ae8b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FAA25654801AE8B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_faa25654801ae8b1(regime);
                    bencher.iter(|| reference_faa25654801ae8b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8829448CC7A56A9F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8829448cc7a56a9f(regime);
                    bencher.iter(|| native_8829448cc7a56a9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8829448CC7A56A9F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8829448cc7a56a9f(regime);
                    bencher.iter(|| reference_8829448cc7a56a9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_96393E4918E61A29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_96393e4918e61a29(regime);
                    bencher.iter(|| native_96393e4918e61a29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_96393E4918E61A29.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_96393e4918e61a29(regime);
                    bencher.iter(|| reference_96393e4918e61a29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E034FD639F2443B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e034fd639f2443b0(regime);
                    bencher.iter(|| native_e034fd639f2443b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E034FD639F2443B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e034fd639f2443b0(regime);
                    bencher.iter(|| reference_e034fd639f2443b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F567FFD34E5F2F89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f567ffd34e5f2f89(regime);
                    bencher.iter(|| native_f567ffd34e5f2f89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F567FFD34E5F2F89.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f567ffd34e5f2f89(regime);
                    bencher.iter(|| reference_f567ffd34e5f2f89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A8CA075844328383.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a8ca075844328383(regime);
                    bencher.iter(|| native_a8ca075844328383(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A8CA075844328383.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a8ca075844328383(regime);
                    bencher.iter(|| reference_a8ca075844328383(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6A5CB3141185C72A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6a5cb3141185c72a(regime);
                    bencher.iter(|| native_6a5cb3141185c72a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A5CB3141185C72A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a5cb3141185c72a(regime);
                    bencher.iter(|| reference_6a5cb3141185c72a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1EB178020D8A029C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1eb178020d8a029c(regime);
                    bencher.iter(|| native_1eb178020d8a029c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1EB178020D8A029C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1eb178020d8a029c(regime);
                    bencher.iter(|| reference_1eb178020d8a029c(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_CF4C9497AC46AF00 , REFERENCE_CF4C9497AC46AF00 , NATIVE_722803DD7B1A63C1 , REFERENCE_722803DD7B1A63C1 , NATIVE_C490ED4C4D662A7C , REFERENCE_C490ED4C4D662A7C , NATIVE_791D4D7EDE7B93B8 , REFERENCE_791D4D7EDE7B93B8 , NATIVE_34390546127FF210 , REFERENCE_34390546127FF210 , NATIVE_CF193B2176DB0136 , REFERENCE_CF193B2176DB0136 , NATIVE_E93511C763E30912 , REFERENCE_E93511C763E30912 , NATIVE_91EFFBA132942AB5 , REFERENCE_91EFFBA132942AB5 , NATIVE_84079CD958415778 , REFERENCE_84079CD958415778 , NATIVE_9FB6A9764C7E3A1D , REFERENCE_9FB6A9764C7E3A1D , NATIVE_856B67A453525691 , REFERENCE_856B67A453525691 , NATIVE_D14FF4F078348E04 , REFERENCE_D14FF4F078348E04 , NATIVE_2EDE8BB0B27F35C3 , REFERENCE_2EDE8BB0B27F35C3 , NATIVE_C6E0075500C9FC15 , REFERENCE_C6E0075500C9FC15 , NATIVE_CC73A04E0CCB19A5 , REFERENCE_CC73A04E0CCB19A5 , NATIVE_BEF39ECFF2086DA1 , REFERENCE_BEF39ECFF2086DA1 , NATIVE_41088548C28163CF , REFERENCE_41088548C28163CF , NATIVE_3D6B5A0626DEEA0F , REFERENCE_3D6B5A0626DEEA0F , NATIVE_FAA25654801AE8B1 , REFERENCE_FAA25654801AE8B1 , NATIVE_8829448CC7A56A9F , REFERENCE_8829448CC7A56A9F , NATIVE_96393E4918E61A29 , REFERENCE_96393E4918E61A29 , NATIVE_E034FD639F2443B0 , REFERENCE_E034FD639F2443B0 , NATIVE_F567FFD34E5F2F89 , REFERENCE_F567FFD34E5F2F89 , NATIVE_A8CA075844328383 , REFERENCE_A8CA075844328383 , NATIVE_6A5CB3141185C72A , REFERENCE_6A5CB3141185C72A , NATIVE_1EB178020D8A029C , REFERENCE_1EB178020D8A029C] , } , } ,);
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
