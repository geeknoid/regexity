//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_alternation_unicode_000";
regexity::regex!(
    Native0,
    "(?i)(unexpected argument|unknown (option|flag)|unrecognized (option|flag)|invalid (option|flag))",
    dialect = Rust
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "(?i)(requires a value|requires an argument|missing (required )?argument|expected.*argument)",
    dialect = Rust
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "(?i)(command not found|not recognized as an internal|no such file or directory.*command)",
    dialect = Rust
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "(?i)(permission denied|access denied|not permitted)",
    dialect = Rust
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "(?i)(no such file or directory|cannot find the path|file not found)",
    dialect = Rust
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "(?i)(user (doesn't want|declined|rejected|cancelled)|operation (cancelled|aborted) by user)",
    dialect = Rust
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "([+-]?\\d+|[a-zA-Z]+|\\+|-)", dialect = Rust);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native7, "(setenv\\s+PATH|set\\s+path\\s*=)", dialect = Rust);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "(<=|>=|==|<>|\\d+\\.?\\d*|\\.\\d+|[-+*/^(),=<>\\[\\]×÷!;]|[a-zA-Z_][a-zA-Z0-9_]*)",
    dialect = Rust
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "([a-zA-Z_][a-zA-Z0-9_]*)\\s*[:=]\\s*(?:\"([^\"]*)\"|'([^']*)'|(\\S+))",
    dialect = Rust
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "(U?R\\d+)\\s+(-?0x[0-9a-fA-F]+|-?\\d+)",
    dialect = Rust
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "(?i)((?:api[_\\-]?key|password|token|secret|pat)[\"']?\\s*[:=]\\s*[\"']?)[^\\s\"'\\r\\n]{8,}",
    dialect = Rust
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "(?i)(https?|ftp)://[^\\s'\"<>|;&)]+",
    dialect = Rust
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "([^\\.\\d\\-\\*]\\.|[^r\\~]\\?|!)\\s",
    dialect = Rust
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "(__version__|VERSION)\\s*=\\s*[\"']([^\"']+)[\"']",
    dialect = Rust
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Native15, "(import|export)\\s", dialect = Rust);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, "(asc|desc)\\(([\\w_-]+)\\)", dialect = Rust);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Native17,
    "(?i)API call failed after \\d+ retr(?:y|ies)",
    dialect = Rust
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Native18, "(?i)usage[ _-]?(?:limit|cap)", dialect = Rust);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Native19,
    "['\"]target_name['\"]\\s*:\\s*(?:\"(.*?)\"|'(.*?)')",
    dialect = Rust
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Native20,
    "[\\s,]*(~@|[\\[\\]{}()'`~^@]|\"(?:\\\\.|[^\\\\\"])*\"?|;.*|[^\\s\\[\\]{}('\"`,;)]+)",
    dialect = Rust
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Native21,
    "[^\\r\\n\\p{L}\\p{N}]?[\\p{Lu}\\p{Lt}\\p{Lm}\\p{Lo}\\p{M}]*[\\p{Ll}\\p{Lm}\\p{Lo}\\p{M}]+(?i:'s|'t|'re|'ve|'m|'ll|'d)?",
    dialect = Rust
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Native22,
    "--([a-zA-Z_][a-zA-Z0-9_]*)\\s+(?:\"([^\"]*)\"|'([^']*)'|(\\S+))",
    dialect = Rust
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "file=\"([^\"]+\\.(?:jsonl|json))\"",
    dialect = Rust
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Native24,
    "buffer usage: (\\d+) hits, (\\d+) (?:misses|reads), (\\d+) dirtied",
    dialect = Rust
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Native25, "\\(lines (\\d+)-(\\d+|end)\\)", dialect = Rust);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Native26, "'(.+)': \\[(FAIL|SKIP)\\]", dialect = Rust);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Native27, "\\[((?:\\[.*\\])|.+)\\]", dialect = Rust);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Native28,
    "(?m)@(use|import)\\s+['\"]([^'\"]+)['\"]",
    dialect = Rust
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Native29,
    "@(param|returns|type|typedef)\\s*\\{([^}]+)\\}",
    dialect = Rust
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Native30,
    "\\/\\* RSTEST:(MOCK|UNMOCK|MOCKREQUIRE|HOISTED):([^:]+):(.*?):(HOIST_START|HOIST_END|PLACEHOLDER) \\*\\/",
    dialect = Rust
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Native31,
    "every\\s+(\\d+)\\s*(minute|min|hour|hr|day)s?",
    dialect = Rust
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 14144usize,
        id: "6477f1165969ca39",
        pattern: "(?i)(unexpected argument|unknown (option|flag)|unrecognized (option|flag)|invalid (option|flag))",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/learn/detector.rs#L52",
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
        index: 14147usize,
        id: "e7e638a071ea2a80",
        pattern: "(?i)(requires a value|requires an argument|missing (required )?argument|expected.*argument)",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/learn/detector.rs#L69",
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
        index: 14145usize,
        id: "c88ad3080f57d7e1",
        pattern: "(?i)(command not found|not recognized as an internal|no such file or directory.*command)",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/learn/detector.rs#L58",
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
        index: 14148usize,
        id: "128bfc4609de797b",
        pattern: "(?i)(permission denied|access denied|not permitted)",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/learn/detector.rs#L75",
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
        index: 14146usize,
        id: "a07b3078d490e176",
        pattern: "(?i)(no such file or directory|cannot find the path|file not found)",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/learn/detector.rs#L65",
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
        index: 14149usize,
        id: "dee688fb30aa59e6",
        pattern: "(?i)(user (doesn't want|declined|rejected|cancelled)|operation (cancelled|aborted) by user)",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/learn/detector.rs#L79",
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
        index: 2293usize,
        id: "cb8a038b4fe44865",
        pattern: "([+-]?\\d+|[a-zA-Z]+|\\+|-)",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/sql/src/statements/transform/expand_interval.rs#L28",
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
        index: 14753usize,
        id: "976834893e33ae15",
        pattern: "(setenv\\s+PATH|set\\s+path\\s*=)",
        engine: "Rust regex",
        url: "https://github.com/jwliles/pathmaster/blob/7d3e2bafe27594b603888194a2da580a30c371d7/src/utils/shell/handlers/tcsh.rs#L83",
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
        index: 14355usize,
        id: "c9afaf2038ce0c4a",
        pattern: "(<=|>=|==|<>|\\d+\\.?\\d*|\\.\\d+|[-+*/^(),=<>\\[\\]×÷!;]|[a-zA-Z_][a-zA-Z0-9_]*)",
        engine: "Rust regex",
        url: "https://github.com/davassi/yarer/blob/9312f2a5da13b4de7ee2883a5bb3f0d3cd8107b1/src/parser.rs#L19",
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
        index: 14226usize,
        id: "cd778e5837e20171",
        pattern: "([a-zA-Z_][a-zA-Z0-9_]*)\\s*[:=]\\s*(?:\"([^\"]*)\"|'([^']*)'|(\\S+))",
        engine: "Rust regex",
        url: "https://github.com/Hmbown/CodeWhale/blob/53cfc37011c2e131c3e1dbd0f0845631b3634f37/crates/core/src/tool_parser.rs#L436",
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
        index: 14749usize,
        id: "ba880c05009c06f4",
        pattern: "(U?R\\d+)\\s+(-?0x[0-9a-fA-F]+|-?\\d+)",
        engine: "Rust regex",
        url: "https://github.com/kacper-daftcode/cubit/blob/1eb8dc68d977c323fb6a24a60b8b76cc0813bc59/src/parser.rs#L568",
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
        index: 14857usize,
        id: "da93ff1d948c4997",
        pattern: "(?i)((?:api[_\\-]?key|password|token|secret|pat)[\"']?\\s*[:=]\\s*[\"']?)[^\\s\"'\\r\\n]{8,}",
        engine: "Rust regex",
        url: "https://github.com/substrate-platform/superscalar/blob/eb60d38945e84f005978889e8e33b2510edf75ae/asp/crates/asp-worker-shell-exec/src/customization_runner.rs#L71",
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
        index: 14156usize,
        id: "e775a54995ebef20",
        pattern: "(?i)(https?|ftp)://[^\\s'\"<>|;&)]+",
        engine: "Rust regex",
        url: "https://github.com/aaif-goose/goose/blob/8ae4e4ba02836529790f47109b8785e8b42843a7/crates/goose/src/security/egress_inspector.rs#L53",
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
        index: 14011usize,
        id: "503ea48f3209b410",
        pattern: "([^\\.\\d\\-\\*]\\.|[^r\\~]\\?|!)\\s",
        engine: "Rust regex",
        url: "https://github.com/rust-lang/rust/blob/6bb812b714cce8e08864b7b569303f25ab08eaad/src/doc/rustc-dev-guide/ci/sembr/src/main.rs#L27",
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
        index: 2982usize,
        id: "e353269161d9ecd4",
        pattern: "(__version__|VERSION)\\s*=\\s*[\"']([^\"']+)[\"']",
        engine: "Rust regex",
        url: "https://github.com/starship/starship/blob/0b48f454da65c147b360c3d7357d16412d00df4c/src/modules/package.rs#L105",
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
        index: 3109usize,
        id: "fc6a486e2a1078a6",
        pattern: "(import|export)\\s",
        engine: "Rust regex",
        url: "https://github.com/biomejs/biome/blob/e2fc03669886732ac9c768aa00f3ffae46241848/xtask/coverage/src/ts/ts_microsoft.rs#L191",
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
        index: 3005usize,
        id: "36dae6908d9dd3b0",
        pattern: "(asc|desc)\\(([\\w_-]+)\\)",
        engine: "Rust regex",
        url: "https://github.com/meilisearch/meilisearch/blob/577f7af28942b71782eab1e59f44ad8296ce0a92/crates/dump/src/reader/v1/settings.rs#L59",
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
        index: 14873usize,
        id: "fc83d50c6440ac4f",
        pattern: "(?i)API call failed after \\d+ retr(?:y|ies)",
        engine: "Rust regex",
        url: "https://github.com/alexj11324/Cordy/blob/9759f6284d713a1e68b83e6f71571376a4b8cd93/server-rs/crates/patchbay-agent/src/qoder.rs#L152",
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
        index: 14569usize,
        id: "2e15a1aab79a7afd",
        pattern: "(?i)usage[ _-]?(?:limit|cap)",
        engine: "Rust regex",
        url: "https://github.com/Extra-Chill/homeboy/blob/4560bcaaf3acd281522756edefc253a79bd99661/crates/homeboy-agents/src/agent_task_provider/usage_cap.rs#L105",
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
        index: 14121usize,
        id: "7222ac37d3c3edb0",
        pattern: "['\"]target_name['\"]\\s*:\\s*(?:\"(.*?)\"|'(.*?)')",
        engine: "Rust regex",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/turbopack/crates/turbopack-resolve/src/node_native_binding.rs#L274",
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
        index: 14243usize,
        id: "f5d9a3dd5208b192",
        pattern: "[\\s,]*(~@|[\\[\\]{}()'`~^@]|\"(?:\\\\.|[^\\\\\"])*\"?|;.*|[^\\s\\[\\]{}('\"`,;)]+)",
        engine: "Rust regex",
        url: "https://github.com/kanaka/mal/blob/2bbfaa54cca4908efc90b4173b1406e260788e8a/impls/rust/reader.rs#L32",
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
        index: 5998usize,
        id: "a56c9804a7c66811",
        pattern: "[^\\r\\n\\p{L}\\p{N}]?[\\p{Lu}\\p{Lt}\\p{Lm}\\p{Lo}\\p{M}]*[\\p{Ll}\\p{Lm}\\p{Lo}\\p{M}]+(?i:'s|'t|'re|'ve|'m|'ll|'d)?",
        engine: "Rust regex",
        url: "https://github.com/Systemcluster/kitoken/blob/11b655924c8e2a5d51fa3dc6d374bf75d2eada29/src/convert/tiktoken.rs#L100",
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
        index: 14225usize,
        id: "29e4a00a32c6ce68",
        pattern: "--([a-zA-Z_][a-zA-Z0-9_]*)\\s+(?:\"([^\"]*)\"|'([^']*)'|(\\S+))",
        engine: "Rust regex",
        url: "https://github.com/Hmbown/CodeWhale/blob/53cfc37011c2e131c3e1dbd0f0845631b3634f37/crates/core/src/tool_parser.rs#L413",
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
        index: 14803usize,
        id: "66a6b0dc9902bd18",
        pattern: "file=\"([^\"]+\\.(?:jsonl|json))\"",
        engine: "Rust regex",
        url: "https://github.com/dinglebear-ai/cortex/blob/63df9d6223d51db93a17ce05f6d1d32ef73b3066/src/receiver/enrichment.rs#L88",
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
        index: 14238usize,
        id: "fec6a3b093982f10",
        pattern: "buffer usage: (\\d+) hits, (\\d+) (?:misses|reads), (\\d+) dirtied",
        engine: "Rust regex",
        url: "https://github.com/PostHog/posthog/blob/bb9b07e671770c3fca26b2f1cc52a7a9000be94d/rust/pgcollector/src/logs/parse.rs#L323",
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
        index: 14865usize,
        id: "9c00025c1b0507f9",
        pattern: "\\(lines (\\d+)-(\\d+|end)\\)",
        engine: "Rust regex",
        url: "https://github.com/cephalopod-ai/gosling/blob/3f15b84bd31e1bda9a868f24f001b8078155d623/crates/gosling/src/acp/server.rs#L837",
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
        index: 464usize,
        id: "424f71c0ca9195ff",
        pattern: "'(.+)': \\[(FAIL|SKIP)\\]",
        engine: "Rust regex",
        url: "https://github.com/oxc-project/oxc/blob/d5d3c76cf6ba69c197c3030aa7a18d5bf9f4066c/tasks/coverage/src/runtime/test262_status.rs#L27",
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
        index: 14079usize,
        id: "5ced074fa4e96453",
        pattern: "\\[((?:\\[.*\\])|.+)\\]",
        engine: "Rust regex",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/crates/next-core/src/next_edge/route_regex.rs#L86",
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
        index: 14353usize,
        id: "b83889236891590e",
        pattern: "(?m)@(use|import)\\s+['\"]([^'\"]+)['\"]",
        engine: "Rust regex",
        url: "https://github.com/pinoox/neuromesh/blob/0748fe05c36ffcd75d1c1490f68ee815f5f6d915/crates/neuromesh-parser/src/vue.rs#L190",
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
        index: 4538usize,
        id: "3b56c27f193e130b",
        pattern: "@(param|returns|type|typedef)\\s*\\{([^}]+)\\}",
        engine: "Rust regex",
        url: "https://github.com/biomejs/biome/blob/e2fc03669886732ac9c768aa00f3ffae46241848/crates/biome_js_analyze/src/lint/correctness/no_unused_imports.rs#L565",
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
        index: 6846usize,
        id: "149566d68bc9ce08",
        pattern: "\\/\\* RSTEST:(MOCK|UNMOCK|MOCKREQUIRE|HOISTED):([^:]+):(.*?):(HOIST_START|HOIST_END|PLACEHOLDER) \\*\\/",
        engine: "Rust regex",
        url: "https://github.com/web-infra-dev/rspack/blob/19f07b50cccabb05ec3eae47c79fb4d0a6889d11/crates/rspack_plugin_rstest/src/plugin.rs#L31",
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
        index: 14836usize,
        id: "c07cd6067cd847fc",
        pattern: "every\\s+(\\d+)\\s*(minute|min|hour|hr|day)s?",
        engine: "Rust regex",
        url: "https://github.com/knap-ai/knapsack_desktop/blob/56ce54e45ab0011dfa45474876abdcd1b61b0b90/src/src-tauri/src/clawd/browser.rs#L2818",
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
    fn setup_native_6477f1165969ca39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6477F1165969CA39,
        GROUP_NAME,
        "count_rust_i_unexpected_argument_unknow_6477f1165969ca39"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6477f1165969ca39)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6477f1165969ca39)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6477f1165969ca39)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6477f1165969ca39)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6477f1165969ca39)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6477f1165969ca39)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6477f1165969ca39)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6477f1165969ca39)]
    #[bench::space_run(args = (8usize), setup = setup_native_6477f1165969ca39)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6477f1165969ca39)]
    #[bench::alternating(args = (10usize), setup = setup_native_6477f1165969ca39)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6477f1165969ca39)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6477f1165969ca39)]
    fn native_6477f1165969ca39(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6477f1165969ca39"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6477f1165969ca39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6477F1165969CA39,
        GROUP_NAME,
        "count_rust_i_unexpected_argument_unknow_6477f1165969ca39"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6477f1165969ca39)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6477f1165969ca39)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6477f1165969ca39)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6477f1165969ca39)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6477f1165969ca39)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6477f1165969ca39)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6477f1165969ca39)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6477f1165969ca39)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6477f1165969ca39)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6477f1165969ca39)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6477f1165969ca39)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6477f1165969ca39)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6477f1165969ca39)]
    fn reference_6477f1165969ca39(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6477f1165969ca39"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e7e638a071ea2a80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E7E638A071EA2A80,
        GROUP_NAME,
        "count_rust_i_requires_a_value_e7e638a071ea2a80"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e7e638a071ea2a80)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e7e638a071ea2a80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e7e638a071ea2a80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e7e638a071ea2a80)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e7e638a071ea2a80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e7e638a071ea2a80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e7e638a071ea2a80)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e7e638a071ea2a80)]
    #[bench::space_run(args = (8usize), setup = setup_native_e7e638a071ea2a80)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e7e638a071ea2a80)]
    #[bench::alternating(args = (10usize), setup = setup_native_e7e638a071ea2a80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e7e638a071ea2a80)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e7e638a071ea2a80)]
    fn native_e7e638a071ea2a80(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e7e638a071ea2a80"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e7e638a071ea2a80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E7E638A071EA2A80,
        GROUP_NAME,
        "count_rust_i_requires_a_value_e7e638a071ea2a80"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e7e638a071ea2a80)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e7e638a071ea2a80)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e7e638a071ea2a80)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e7e638a071ea2a80)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e7e638a071ea2a80)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e7e638a071ea2a80)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e7e638a071ea2a80)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e7e638a071ea2a80)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e7e638a071ea2a80)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e7e638a071ea2a80)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e7e638a071ea2a80)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e7e638a071ea2a80)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e7e638a071ea2a80)]
    fn reference_e7e638a071ea2a80(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e7e638a071ea2a80"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c88ad3080f57d7e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C88AD3080F57D7E1,
        GROUP_NAME,
        "count_rust_i_command_not_found_c88ad3080f57d7e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c88ad3080f57d7e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c88ad3080f57d7e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c88ad3080f57d7e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c88ad3080f57d7e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c88ad3080f57d7e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c88ad3080f57d7e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c88ad3080f57d7e1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c88ad3080f57d7e1)]
    #[bench::space_run(args = (8usize), setup = setup_native_c88ad3080f57d7e1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c88ad3080f57d7e1)]
    #[bench::alternating(args = (10usize), setup = setup_native_c88ad3080f57d7e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c88ad3080f57d7e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c88ad3080f57d7e1)]
    fn native_c88ad3080f57d7e1(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c88ad3080f57d7e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c88ad3080f57d7e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C88AD3080F57D7E1,
        GROUP_NAME,
        "count_rust_i_command_not_found_c88ad3080f57d7e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c88ad3080f57d7e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c88ad3080f57d7e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c88ad3080f57d7e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c88ad3080f57d7e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c88ad3080f57d7e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c88ad3080f57d7e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c88ad3080f57d7e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c88ad3080f57d7e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c88ad3080f57d7e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c88ad3080f57d7e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c88ad3080f57d7e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c88ad3080f57d7e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c88ad3080f57d7e1)]
    fn reference_c88ad3080f57d7e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c88ad3080f57d7e1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_128bfc4609de797b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_128BFC4609DE797B,
        GROUP_NAME,
        "count_rust_i_permission_denied_access_128bfc4609de797b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_128bfc4609de797b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_128bfc4609de797b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_128bfc4609de797b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_128bfc4609de797b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_128bfc4609de797b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_128bfc4609de797b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_128bfc4609de797b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_128bfc4609de797b)]
    #[bench::space_run(args = (8usize), setup = setup_native_128bfc4609de797b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_128bfc4609de797b)]
    #[bench::alternating(args = (10usize), setup = setup_native_128bfc4609de797b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_128bfc4609de797b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_128bfc4609de797b)]
    fn native_128bfc4609de797b(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_128bfc4609de797b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_128bfc4609de797b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_128BFC4609DE797B,
        GROUP_NAME,
        "count_rust_i_permission_denied_access_128bfc4609de797b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_128bfc4609de797b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_128bfc4609de797b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_128bfc4609de797b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_128bfc4609de797b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_128bfc4609de797b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_128bfc4609de797b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_128bfc4609de797b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_128bfc4609de797b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_128bfc4609de797b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_128bfc4609de797b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_128bfc4609de797b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_128bfc4609de797b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_128bfc4609de797b)]
    fn reference_128bfc4609de797b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_128bfc4609de797b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a07b3078d490e176(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A07B3078D490E176,
        GROUP_NAME,
        "count_rust_i_no_such_file_a07b3078d490e176"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a07b3078d490e176)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a07b3078d490e176)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a07b3078d490e176)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a07b3078d490e176)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a07b3078d490e176)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a07b3078d490e176)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a07b3078d490e176)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a07b3078d490e176)]
    #[bench::space_run(args = (8usize), setup = setup_native_a07b3078d490e176)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a07b3078d490e176)]
    #[bench::alternating(args = (10usize), setup = setup_native_a07b3078d490e176)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a07b3078d490e176)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a07b3078d490e176)]
    fn native_a07b3078d490e176(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a07b3078d490e176"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a07b3078d490e176(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A07B3078D490E176,
        GROUP_NAME,
        "count_rust_i_no_such_file_a07b3078d490e176"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a07b3078d490e176)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a07b3078d490e176)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a07b3078d490e176)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a07b3078d490e176)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a07b3078d490e176)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a07b3078d490e176)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a07b3078d490e176)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a07b3078d490e176)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a07b3078d490e176)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a07b3078d490e176)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a07b3078d490e176)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a07b3078d490e176)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a07b3078d490e176)]
    fn reference_a07b3078d490e176(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a07b3078d490e176"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dee688fb30aa59e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DEE688FB30AA59E6,
        GROUP_NAME,
        "count_rust_i_user_doesn_t_dee688fb30aa59e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dee688fb30aa59e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dee688fb30aa59e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dee688fb30aa59e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dee688fb30aa59e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dee688fb30aa59e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dee688fb30aa59e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dee688fb30aa59e6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dee688fb30aa59e6)]
    #[bench::space_run(args = (8usize), setup = setup_native_dee688fb30aa59e6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dee688fb30aa59e6)]
    #[bench::alternating(args = (10usize), setup = setup_native_dee688fb30aa59e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dee688fb30aa59e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dee688fb30aa59e6)]
    fn native_dee688fb30aa59e6(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dee688fb30aa59e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dee688fb30aa59e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DEE688FB30AA59E6,
        GROUP_NAME,
        "count_rust_i_user_doesn_t_dee688fb30aa59e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dee688fb30aa59e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dee688fb30aa59e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dee688fb30aa59e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dee688fb30aa59e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dee688fb30aa59e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dee688fb30aa59e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dee688fb30aa59e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dee688fb30aa59e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dee688fb30aa59e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dee688fb30aa59e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dee688fb30aa59e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dee688fb30aa59e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dee688fb30aa59e6)]
    fn reference_dee688fb30aa59e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dee688fb30aa59e6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cb8a038b4fe44865(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CB8A038B4FE44865,
        GROUP_NAME,
        "count_rust_d_a_za_z_cb8a038b4fe44865"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cb8a038b4fe44865)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cb8a038b4fe44865)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cb8a038b4fe44865)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cb8a038b4fe44865)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cb8a038b4fe44865)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cb8a038b4fe44865)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cb8a038b4fe44865)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cb8a038b4fe44865)]
    #[bench::space_run(args = (8usize), setup = setup_native_cb8a038b4fe44865)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cb8a038b4fe44865)]
    #[bench::alternating(args = (10usize), setup = setup_native_cb8a038b4fe44865)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cb8a038b4fe44865)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cb8a038b4fe44865)]
    fn native_cb8a038b4fe44865(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cb8a038b4fe44865"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cb8a038b4fe44865(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CB8A038B4FE44865,
        GROUP_NAME,
        "count_rust_d_a_za_z_cb8a038b4fe44865"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cb8a038b4fe44865)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cb8a038b4fe44865)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cb8a038b4fe44865)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cb8a038b4fe44865)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cb8a038b4fe44865)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cb8a038b4fe44865)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cb8a038b4fe44865)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cb8a038b4fe44865)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cb8a038b4fe44865)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cb8a038b4fe44865)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cb8a038b4fe44865)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cb8a038b4fe44865)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cb8a038b4fe44865)]
    fn reference_cb8a038b4fe44865(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cb8a038b4fe44865"
        );
        std::hint::black_box(result)
    }
    fn setup_native_976834893e33ae15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_976834893E33AE15,
        GROUP_NAME,
        "count_rust_setenv_s_path_set_976834893e33ae15"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_976834893e33ae15)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_976834893e33ae15)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_976834893e33ae15)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_976834893e33ae15)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_976834893e33ae15)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_976834893e33ae15)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_976834893e33ae15)]
    #[bench::zero_run(args = (7usize), setup = setup_native_976834893e33ae15)]
    #[bench::space_run(args = (8usize), setup = setup_native_976834893e33ae15)]
    #[bench::newline_run(args = (9usize), setup = setup_native_976834893e33ae15)]
    #[bench::alternating(args = (10usize), setup = setup_native_976834893e33ae15)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_976834893e33ae15)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_976834893e33ae15)]
    fn native_976834893e33ae15(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_976834893e33ae15"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_976834893e33ae15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_976834893E33AE15,
        GROUP_NAME,
        "count_rust_setenv_s_path_set_976834893e33ae15"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_976834893e33ae15)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_976834893e33ae15)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_976834893e33ae15)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_976834893e33ae15)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_976834893e33ae15)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_976834893e33ae15)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_976834893e33ae15)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_976834893e33ae15)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_976834893e33ae15)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_976834893e33ae15)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_976834893e33ae15)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_976834893e33ae15)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_976834893e33ae15)]
    fn reference_976834893e33ae15(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_976834893e33ae15"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c9afaf2038ce0c4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C9AFAF2038CE0C4A,
        GROUP_NAME,
        "count_rust_d_d_d_a_c9afaf2038ce0c4a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c9afaf2038ce0c4a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c9afaf2038ce0c4a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c9afaf2038ce0c4a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c9afaf2038ce0c4a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c9afaf2038ce0c4a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c9afaf2038ce0c4a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c9afaf2038ce0c4a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c9afaf2038ce0c4a)]
    #[bench::space_run(args = (8usize), setup = setup_native_c9afaf2038ce0c4a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c9afaf2038ce0c4a)]
    #[bench::alternating(args = (10usize), setup = setup_native_c9afaf2038ce0c4a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c9afaf2038ce0c4a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c9afaf2038ce0c4a)]
    fn native_c9afaf2038ce0c4a(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c9afaf2038ce0c4a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c9afaf2038ce0c4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C9AFAF2038CE0C4A,
        GROUP_NAME,
        "count_rust_d_d_d_a_c9afaf2038ce0c4a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c9afaf2038ce0c4a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c9afaf2038ce0c4a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c9afaf2038ce0c4a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c9afaf2038ce0c4a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c9afaf2038ce0c4a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c9afaf2038ce0c4a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c9afaf2038ce0c4a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c9afaf2038ce0c4a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c9afaf2038ce0c4a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c9afaf2038ce0c4a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c9afaf2038ce0c4a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c9afaf2038ce0c4a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c9afaf2038ce0c4a)]
    fn reference_c9afaf2038ce0c4a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c9afaf2038ce0c4a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cd778e5837e20171(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CD778E5837E20171,
        GROUP_NAME,
        "count_rust_a_za_z_a_cd778e5837e20171"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cd778e5837e20171)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cd778e5837e20171)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cd778e5837e20171)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cd778e5837e20171)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cd778e5837e20171)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cd778e5837e20171)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cd778e5837e20171)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cd778e5837e20171)]
    #[bench::space_run(args = (8usize), setup = setup_native_cd778e5837e20171)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cd778e5837e20171)]
    #[bench::alternating(args = (10usize), setup = setup_native_cd778e5837e20171)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cd778e5837e20171)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cd778e5837e20171)]
    fn native_cd778e5837e20171(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cd778e5837e20171"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cd778e5837e20171(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CD778E5837E20171,
        GROUP_NAME,
        "count_rust_a_za_z_a_cd778e5837e20171"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cd778e5837e20171)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cd778e5837e20171)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cd778e5837e20171)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cd778e5837e20171)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cd778e5837e20171)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cd778e5837e20171)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cd778e5837e20171)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cd778e5837e20171)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cd778e5837e20171)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cd778e5837e20171)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cd778e5837e20171)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cd778e5837e20171)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cd778e5837e20171)]
    fn reference_cd778e5837e20171(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cd778e5837e20171"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ba880c05009c06f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BA880C05009C06F4,
        GROUP_NAME,
        "count_rust_u_r_d_s_ba880c05009c06f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ba880c05009c06f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ba880c05009c06f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ba880c05009c06f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ba880c05009c06f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ba880c05009c06f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ba880c05009c06f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ba880c05009c06f4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ba880c05009c06f4)]
    #[bench::space_run(args = (8usize), setup = setup_native_ba880c05009c06f4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ba880c05009c06f4)]
    #[bench::alternating(args = (10usize), setup = setup_native_ba880c05009c06f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ba880c05009c06f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ba880c05009c06f4)]
    fn native_ba880c05009c06f4(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ba880c05009c06f4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ba880c05009c06f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BA880C05009C06F4,
        GROUP_NAME,
        "count_rust_u_r_d_s_ba880c05009c06f4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ba880c05009c06f4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ba880c05009c06f4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ba880c05009c06f4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ba880c05009c06f4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ba880c05009c06f4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ba880c05009c06f4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ba880c05009c06f4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ba880c05009c06f4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ba880c05009c06f4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ba880c05009c06f4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ba880c05009c06f4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ba880c05009c06f4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ba880c05009c06f4)]
    fn reference_ba880c05009c06f4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ba880c05009c06f4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_da93ff1d948c4997(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DA93FF1D948C4997,
        GROUP_NAME,
        "count_rust_i_api_key_password_da93ff1d948c4997"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_da93ff1d948c4997)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_da93ff1d948c4997)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_da93ff1d948c4997)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_da93ff1d948c4997)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_da93ff1d948c4997)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_da93ff1d948c4997)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_da93ff1d948c4997)]
    #[bench::zero_run(args = (7usize), setup = setup_native_da93ff1d948c4997)]
    #[bench::space_run(args = (8usize), setup = setup_native_da93ff1d948c4997)]
    #[bench::newline_run(args = (9usize), setup = setup_native_da93ff1d948c4997)]
    #[bench::alternating(args = (10usize), setup = setup_native_da93ff1d948c4997)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_da93ff1d948c4997)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_da93ff1d948c4997)]
    fn native_da93ff1d948c4997(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_da93ff1d948c4997"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_da93ff1d948c4997(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DA93FF1D948C4997,
        GROUP_NAME,
        "count_rust_i_api_key_password_da93ff1d948c4997"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_da93ff1d948c4997)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_da93ff1d948c4997)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_da93ff1d948c4997)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_da93ff1d948c4997)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_da93ff1d948c4997)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_da93ff1d948c4997)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_da93ff1d948c4997)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_da93ff1d948c4997)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_da93ff1d948c4997)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_da93ff1d948c4997)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_da93ff1d948c4997)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_da93ff1d948c4997)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_da93ff1d948c4997)]
    fn reference_da93ff1d948c4997(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_da93ff1d948c4997"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e775a54995ebef20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E775A54995EBEF20,
        GROUP_NAME,
        "count_rust_i_https_ftp_s_e775a54995ebef20"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e775a54995ebef20)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e775a54995ebef20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e775a54995ebef20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e775a54995ebef20)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e775a54995ebef20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e775a54995ebef20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e775a54995ebef20)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e775a54995ebef20)]
    #[bench::space_run(args = (8usize), setup = setup_native_e775a54995ebef20)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e775a54995ebef20)]
    #[bench::alternating(args = (10usize), setup = setup_native_e775a54995ebef20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e775a54995ebef20)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e775a54995ebef20)]
    fn native_e775a54995ebef20(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e775a54995ebef20"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e775a54995ebef20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E775A54995EBEF20,
        GROUP_NAME,
        "count_rust_i_https_ftp_s_e775a54995ebef20"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e775a54995ebef20)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e775a54995ebef20)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e775a54995ebef20)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e775a54995ebef20)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e775a54995ebef20)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e775a54995ebef20)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e775a54995ebef20)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e775a54995ebef20)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e775a54995ebef20)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e775a54995ebef20)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e775a54995ebef20)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e775a54995ebef20)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e775a54995ebef20)]
    fn reference_e775a54995ebef20(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e775a54995ebef20"
        );
        std::hint::black_box(result)
    }
    fn setup_native_503ea48f3209b410(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_503EA48F3209B410,
        GROUP_NAME,
        "count_rust_d_r_s_503ea48f3209b410"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_503ea48f3209b410)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_503ea48f3209b410)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_503ea48f3209b410)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_503ea48f3209b410)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_503ea48f3209b410)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_503ea48f3209b410)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_503ea48f3209b410)]
    #[bench::zero_run(args = (7usize), setup = setup_native_503ea48f3209b410)]
    #[bench::space_run(args = (8usize), setup = setup_native_503ea48f3209b410)]
    #[bench::newline_run(args = (9usize), setup = setup_native_503ea48f3209b410)]
    #[bench::alternating(args = (10usize), setup = setup_native_503ea48f3209b410)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_503ea48f3209b410)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_503ea48f3209b410)]
    fn native_503ea48f3209b410(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_503ea48f3209b410"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_503ea48f3209b410(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_503EA48F3209B410,
        GROUP_NAME,
        "count_rust_d_r_s_503ea48f3209b410"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_503ea48f3209b410)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_503ea48f3209b410)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_503ea48f3209b410)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_503ea48f3209b410)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_503ea48f3209b410)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_503ea48f3209b410)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_503ea48f3209b410)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_503ea48f3209b410)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_503ea48f3209b410)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_503ea48f3209b410)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_503ea48f3209b410)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_503ea48f3209b410)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_503ea48f3209b410)]
    fn reference_503ea48f3209b410(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_503ea48f3209b410"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e353269161d9ecd4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E353269161D9ECD4,
        GROUP_NAME,
        "count_rust_version_version_s_s_e353269161d9ecd4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e353269161d9ecd4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e353269161d9ecd4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e353269161d9ecd4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e353269161d9ecd4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e353269161d9ecd4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e353269161d9ecd4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e353269161d9ecd4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e353269161d9ecd4)]
    #[bench::space_run(args = (8usize), setup = setup_native_e353269161d9ecd4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e353269161d9ecd4)]
    #[bench::alternating(args = (10usize), setup = setup_native_e353269161d9ecd4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e353269161d9ecd4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e353269161d9ecd4)]
    fn native_e353269161d9ecd4(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e353269161d9ecd4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e353269161d9ecd4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E353269161D9ECD4,
        GROUP_NAME,
        "count_rust_version_version_s_s_e353269161d9ecd4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e353269161d9ecd4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e353269161d9ecd4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e353269161d9ecd4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e353269161d9ecd4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e353269161d9ecd4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e353269161d9ecd4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e353269161d9ecd4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e353269161d9ecd4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e353269161d9ecd4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e353269161d9ecd4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e353269161d9ecd4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e353269161d9ecd4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e353269161d9ecd4)]
    fn reference_e353269161d9ecd4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e353269161d9ecd4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fc6a486e2a1078a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FC6A486E2A1078A6,
        GROUP_NAME,
        "count_rust_import_export_s_fc6a486e2a1078a6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fc6a486e2a1078a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fc6a486e2a1078a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fc6a486e2a1078a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fc6a486e2a1078a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fc6a486e2a1078a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fc6a486e2a1078a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fc6a486e2a1078a6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fc6a486e2a1078a6)]
    #[bench::space_run(args = (8usize), setup = setup_native_fc6a486e2a1078a6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fc6a486e2a1078a6)]
    #[bench::alternating(args = (10usize), setup = setup_native_fc6a486e2a1078a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fc6a486e2a1078a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fc6a486e2a1078a6)]
    fn native_fc6a486e2a1078a6(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fc6a486e2a1078a6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fc6a486e2a1078a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FC6A486E2A1078A6,
        GROUP_NAME,
        "count_rust_import_export_s_fc6a486e2a1078a6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fc6a486e2a1078a6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fc6a486e2a1078a6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fc6a486e2a1078a6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fc6a486e2a1078a6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fc6a486e2a1078a6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fc6a486e2a1078a6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fc6a486e2a1078a6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fc6a486e2a1078a6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fc6a486e2a1078a6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fc6a486e2a1078a6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fc6a486e2a1078a6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fc6a486e2a1078a6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fc6a486e2a1078a6)]
    fn reference_fc6a486e2a1078a6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fc6a486e2a1078a6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_36dae6908d9dd3b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_36DAE6908D9DD3B0,
        GROUP_NAME,
        "count_rust_asc_desc_w_36dae6908d9dd3b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_36dae6908d9dd3b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_36dae6908d9dd3b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_36dae6908d9dd3b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_36dae6908d9dd3b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_36dae6908d9dd3b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_36dae6908d9dd3b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_36dae6908d9dd3b0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_36dae6908d9dd3b0)]
    #[bench::space_run(args = (8usize), setup = setup_native_36dae6908d9dd3b0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_36dae6908d9dd3b0)]
    #[bench::alternating(args = (10usize), setup = setup_native_36dae6908d9dd3b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_36dae6908d9dd3b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_36dae6908d9dd3b0)]
    fn native_36dae6908d9dd3b0(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_36dae6908d9dd3b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_36dae6908d9dd3b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_36DAE6908D9DD3B0,
        GROUP_NAME,
        "count_rust_asc_desc_w_36dae6908d9dd3b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_36dae6908d9dd3b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_36dae6908d9dd3b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_36dae6908d9dd3b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_36dae6908d9dd3b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_36dae6908d9dd3b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_36dae6908d9dd3b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_36dae6908d9dd3b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_36dae6908d9dd3b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_36dae6908d9dd3b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_36dae6908d9dd3b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_36dae6908d9dd3b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_36dae6908d9dd3b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_36dae6908d9dd3b0)]
    fn reference_36dae6908d9dd3b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_36dae6908d9dd3b0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fc83d50c6440ac4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FC83D50C6440AC4F,
        GROUP_NAME,
        "count_rust_i_api_call_failed_fc83d50c6440ac4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fc83d50c6440ac4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fc83d50c6440ac4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fc83d50c6440ac4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fc83d50c6440ac4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fc83d50c6440ac4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fc83d50c6440ac4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fc83d50c6440ac4f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fc83d50c6440ac4f)]
    #[bench::space_run(args = (8usize), setup = setup_native_fc83d50c6440ac4f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fc83d50c6440ac4f)]
    #[bench::alternating(args = (10usize), setup = setup_native_fc83d50c6440ac4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fc83d50c6440ac4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fc83d50c6440ac4f)]
    fn native_fc83d50c6440ac4f(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fc83d50c6440ac4f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fc83d50c6440ac4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FC83D50C6440AC4F,
        GROUP_NAME,
        "count_rust_i_api_call_failed_fc83d50c6440ac4f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fc83d50c6440ac4f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fc83d50c6440ac4f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fc83d50c6440ac4f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fc83d50c6440ac4f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fc83d50c6440ac4f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fc83d50c6440ac4f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fc83d50c6440ac4f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fc83d50c6440ac4f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fc83d50c6440ac4f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fc83d50c6440ac4f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fc83d50c6440ac4f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fc83d50c6440ac4f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fc83d50c6440ac4f)]
    fn reference_fc83d50c6440ac4f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fc83d50c6440ac4f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2e15a1aab79a7afd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2E15A1AAB79A7AFD,
        GROUP_NAME,
        "count_rust_i_usage_limit_cap_2e15a1aab79a7afd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2e15a1aab79a7afd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2e15a1aab79a7afd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2e15a1aab79a7afd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2e15a1aab79a7afd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2e15a1aab79a7afd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2e15a1aab79a7afd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2e15a1aab79a7afd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2e15a1aab79a7afd)]
    #[bench::space_run(args = (8usize), setup = setup_native_2e15a1aab79a7afd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2e15a1aab79a7afd)]
    #[bench::alternating(args = (10usize), setup = setup_native_2e15a1aab79a7afd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2e15a1aab79a7afd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2e15a1aab79a7afd)]
    fn native_2e15a1aab79a7afd(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2e15a1aab79a7afd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2e15a1aab79a7afd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2E15A1AAB79A7AFD,
        GROUP_NAME,
        "count_rust_i_usage_limit_cap_2e15a1aab79a7afd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2e15a1aab79a7afd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2e15a1aab79a7afd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2e15a1aab79a7afd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2e15a1aab79a7afd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2e15a1aab79a7afd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2e15a1aab79a7afd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2e15a1aab79a7afd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2e15a1aab79a7afd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2e15a1aab79a7afd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2e15a1aab79a7afd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2e15a1aab79a7afd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2e15a1aab79a7afd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2e15a1aab79a7afd)]
    fn reference_2e15a1aab79a7afd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2e15a1aab79a7afd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7222ac37d3c3edb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7222AC37D3C3EDB0,
        GROUP_NAME,
        "count_rust_target_name_s_s_7222ac37d3c3edb0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7222ac37d3c3edb0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7222ac37d3c3edb0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7222ac37d3c3edb0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7222ac37d3c3edb0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7222ac37d3c3edb0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7222ac37d3c3edb0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7222ac37d3c3edb0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7222ac37d3c3edb0)]
    #[bench::space_run(args = (8usize), setup = setup_native_7222ac37d3c3edb0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7222ac37d3c3edb0)]
    #[bench::alternating(args = (10usize), setup = setup_native_7222ac37d3c3edb0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7222ac37d3c3edb0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7222ac37d3c3edb0)]
    fn native_7222ac37d3c3edb0(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7222ac37d3c3edb0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7222ac37d3c3edb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7222AC37D3C3EDB0,
        GROUP_NAME,
        "count_rust_target_name_s_s_7222ac37d3c3edb0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7222ac37d3c3edb0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7222ac37d3c3edb0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7222ac37d3c3edb0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7222ac37d3c3edb0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7222ac37d3c3edb0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7222ac37d3c3edb0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7222ac37d3c3edb0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7222ac37d3c3edb0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7222ac37d3c3edb0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7222ac37d3c3edb0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7222ac37d3c3edb0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7222ac37d3c3edb0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7222ac37d3c3edb0)]
    fn reference_7222ac37d3c3edb0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7222ac37d3c3edb0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f5d9a3dd5208b192(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_F5D9A3DD5208B192, GROUP_NAME, "count_rust_s_s_f5d9a3dd5208b192")]
    #[bench::empty(args = (0usize), setup = setup_native_f5d9a3dd5208b192)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f5d9a3dd5208b192)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f5d9a3dd5208b192)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f5d9a3dd5208b192)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f5d9a3dd5208b192)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f5d9a3dd5208b192)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f5d9a3dd5208b192)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f5d9a3dd5208b192)]
    #[bench::space_run(args = (8usize), setup = setup_native_f5d9a3dd5208b192)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f5d9a3dd5208b192)]
    #[bench::alternating(args = (10usize), setup = setup_native_f5d9a3dd5208b192)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f5d9a3dd5208b192)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f5d9a3dd5208b192)]
    fn native_f5d9a3dd5208b192(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f5d9a3dd5208b192"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f5d9a3dd5208b192(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F5D9A3DD5208B192,
        GROUP_NAME,
        "count_rust_s_s_f5d9a3dd5208b192"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f5d9a3dd5208b192)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f5d9a3dd5208b192)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f5d9a3dd5208b192)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f5d9a3dd5208b192)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f5d9a3dd5208b192)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f5d9a3dd5208b192)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f5d9a3dd5208b192)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f5d9a3dd5208b192)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f5d9a3dd5208b192)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f5d9a3dd5208b192)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f5d9a3dd5208b192)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f5d9a3dd5208b192)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f5d9a3dd5208b192)]
    fn reference_f5d9a3dd5208b192(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f5d9a3dd5208b192"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a56c9804a7c66811(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A56C9804A7C66811,
        GROUP_NAME,
        "count_rust_r_n_p_l_a56c9804a7c66811"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a56c9804a7c66811)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a56c9804a7c66811)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a56c9804a7c66811)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a56c9804a7c66811)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a56c9804a7c66811)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a56c9804a7c66811)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a56c9804a7c66811)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a56c9804a7c66811)]
    #[bench::space_run(args = (8usize), setup = setup_native_a56c9804a7c66811)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a56c9804a7c66811)]
    #[bench::alternating(args = (10usize), setup = setup_native_a56c9804a7c66811)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a56c9804a7c66811)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a56c9804a7c66811)]
    fn native_a56c9804a7c66811(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a56c9804a7c66811"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a56c9804a7c66811(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A56C9804A7C66811,
        GROUP_NAME,
        "count_rust_r_n_p_l_a56c9804a7c66811"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a56c9804a7c66811)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a56c9804a7c66811)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a56c9804a7c66811)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a56c9804a7c66811)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a56c9804a7c66811)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a56c9804a7c66811)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a56c9804a7c66811)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a56c9804a7c66811)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a56c9804a7c66811)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a56c9804a7c66811)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a56c9804a7c66811)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a56c9804a7c66811)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a56c9804a7c66811)]
    fn reference_a56c9804a7c66811(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a56c9804a7c66811"
        );
        std::hint::black_box(result)
    }
    fn setup_native_29e4a00a32c6ce68(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_29E4A00A32C6CE68,
        GROUP_NAME,
        "count_rust_a_za_z_a_29e4a00a32c6ce68"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_29e4a00a32c6ce68)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_29e4a00a32c6ce68)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_29e4a00a32c6ce68)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_29e4a00a32c6ce68)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_29e4a00a32c6ce68)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_29e4a00a32c6ce68)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_29e4a00a32c6ce68)]
    #[bench::zero_run(args = (7usize), setup = setup_native_29e4a00a32c6ce68)]
    #[bench::space_run(args = (8usize), setup = setup_native_29e4a00a32c6ce68)]
    #[bench::newline_run(args = (9usize), setup = setup_native_29e4a00a32c6ce68)]
    #[bench::alternating(args = (10usize), setup = setup_native_29e4a00a32c6ce68)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_29e4a00a32c6ce68)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_29e4a00a32c6ce68)]
    fn native_29e4a00a32c6ce68(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_29e4a00a32c6ce68"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_29e4a00a32c6ce68(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_29E4A00A32C6CE68,
        GROUP_NAME,
        "count_rust_a_za_z_a_29e4a00a32c6ce68"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_29e4a00a32c6ce68)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_29e4a00a32c6ce68)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_29e4a00a32c6ce68)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_29e4a00a32c6ce68)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_29e4a00a32c6ce68)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_29e4a00a32c6ce68)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_29e4a00a32c6ce68)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_29e4a00a32c6ce68)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_29e4a00a32c6ce68)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_29e4a00a32c6ce68)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_29e4a00a32c6ce68)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_29e4a00a32c6ce68)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_29e4a00a32c6ce68)]
    fn reference_29e4a00a32c6ce68(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_29e4a00a32c6ce68"
        );
        std::hint::black_box(result)
    }
    fn setup_native_66a6b0dc9902bd18(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_66A6B0DC9902BD18,
        GROUP_NAME,
        "count_rust_file_jsonl_json_66a6b0dc9902bd18"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_66a6b0dc9902bd18)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_66a6b0dc9902bd18)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_66a6b0dc9902bd18)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_66a6b0dc9902bd18)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_66a6b0dc9902bd18)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_66a6b0dc9902bd18)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_66a6b0dc9902bd18)]
    #[bench::zero_run(args = (7usize), setup = setup_native_66a6b0dc9902bd18)]
    #[bench::space_run(args = (8usize), setup = setup_native_66a6b0dc9902bd18)]
    #[bench::newline_run(args = (9usize), setup = setup_native_66a6b0dc9902bd18)]
    #[bench::alternating(args = (10usize), setup = setup_native_66a6b0dc9902bd18)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_66a6b0dc9902bd18)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_66a6b0dc9902bd18)]
    fn native_66a6b0dc9902bd18(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_66a6b0dc9902bd18"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_66a6b0dc9902bd18(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_66A6B0DC9902BD18,
        GROUP_NAME,
        "count_rust_file_jsonl_json_66a6b0dc9902bd18"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_66a6b0dc9902bd18)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_66a6b0dc9902bd18)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_66a6b0dc9902bd18)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_66a6b0dc9902bd18)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_66a6b0dc9902bd18)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_66a6b0dc9902bd18)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_66a6b0dc9902bd18)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_66a6b0dc9902bd18)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_66a6b0dc9902bd18)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_66a6b0dc9902bd18)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_66a6b0dc9902bd18)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_66a6b0dc9902bd18)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_66a6b0dc9902bd18)]
    fn reference_66a6b0dc9902bd18(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_66a6b0dc9902bd18"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fec6a3b093982f10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FEC6A3B093982F10,
        GROUP_NAME,
        "count_rust_buffer_usage_d_hits_fec6a3b093982f10"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fec6a3b093982f10)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fec6a3b093982f10)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fec6a3b093982f10)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fec6a3b093982f10)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fec6a3b093982f10)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fec6a3b093982f10)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fec6a3b093982f10)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fec6a3b093982f10)]
    #[bench::space_run(args = (8usize), setup = setup_native_fec6a3b093982f10)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fec6a3b093982f10)]
    #[bench::alternating(args = (10usize), setup = setup_native_fec6a3b093982f10)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fec6a3b093982f10)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fec6a3b093982f10)]
    fn native_fec6a3b093982f10(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fec6a3b093982f10"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fec6a3b093982f10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FEC6A3B093982F10,
        GROUP_NAME,
        "count_rust_buffer_usage_d_hits_fec6a3b093982f10"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fec6a3b093982f10)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fec6a3b093982f10)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fec6a3b093982f10)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fec6a3b093982f10)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fec6a3b093982f10)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fec6a3b093982f10)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fec6a3b093982f10)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fec6a3b093982f10)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fec6a3b093982f10)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fec6a3b093982f10)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fec6a3b093982f10)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fec6a3b093982f10)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fec6a3b093982f10)]
    fn reference_fec6a3b093982f10(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fec6a3b093982f10"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9c00025c1b0507f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9C00025C1B0507F9,
        GROUP_NAME,
        "count_rust_lines_d_d_end_9c00025c1b0507f9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9c00025c1b0507f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9c00025c1b0507f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9c00025c1b0507f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9c00025c1b0507f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9c00025c1b0507f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9c00025c1b0507f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9c00025c1b0507f9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9c00025c1b0507f9)]
    #[bench::space_run(args = (8usize), setup = setup_native_9c00025c1b0507f9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9c00025c1b0507f9)]
    #[bench::alternating(args = (10usize), setup = setup_native_9c00025c1b0507f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9c00025c1b0507f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9c00025c1b0507f9)]
    fn native_9c00025c1b0507f9(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9c00025c1b0507f9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9c00025c1b0507f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9C00025C1B0507F9,
        GROUP_NAME,
        "count_rust_lines_d_d_end_9c00025c1b0507f9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9c00025c1b0507f9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9c00025c1b0507f9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9c00025c1b0507f9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9c00025c1b0507f9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9c00025c1b0507f9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9c00025c1b0507f9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9c00025c1b0507f9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9c00025c1b0507f9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9c00025c1b0507f9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9c00025c1b0507f9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9c00025c1b0507f9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9c00025c1b0507f9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9c00025c1b0507f9)]
    fn reference_9c00025c1b0507f9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9c00025c1b0507f9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_424f71c0ca9195ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_424F71C0CA9195FF,
        GROUP_NAME,
        "count_rust_fail_skip_424f71c0ca9195ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_424f71c0ca9195ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_424f71c0ca9195ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_424f71c0ca9195ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_424f71c0ca9195ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_424f71c0ca9195ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_424f71c0ca9195ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_424f71c0ca9195ff)]
    #[bench::zero_run(args = (7usize), setup = setup_native_424f71c0ca9195ff)]
    #[bench::space_run(args = (8usize), setup = setup_native_424f71c0ca9195ff)]
    #[bench::newline_run(args = (9usize), setup = setup_native_424f71c0ca9195ff)]
    #[bench::alternating(args = (10usize), setup = setup_native_424f71c0ca9195ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_424f71c0ca9195ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_424f71c0ca9195ff)]
    fn native_424f71c0ca9195ff(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_424f71c0ca9195ff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_424f71c0ca9195ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_424F71C0CA9195FF,
        GROUP_NAME,
        "count_rust_fail_skip_424f71c0ca9195ff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_424f71c0ca9195ff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_424f71c0ca9195ff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_424f71c0ca9195ff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_424f71c0ca9195ff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_424f71c0ca9195ff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_424f71c0ca9195ff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_424f71c0ca9195ff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_424f71c0ca9195ff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_424f71c0ca9195ff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_424f71c0ca9195ff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_424f71c0ca9195ff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_424f71c0ca9195ff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_424f71c0ca9195ff)]
    fn reference_424f71c0ca9195ff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_424f71c0ca9195ff"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5ced074fa4e96453(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5CED074FA4E96453,
        GROUP_NAME,
        "count_rust_pattern_5ced074fa4e96453"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5ced074fa4e96453)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5ced074fa4e96453)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5ced074fa4e96453)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5ced074fa4e96453)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5ced074fa4e96453)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5ced074fa4e96453)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5ced074fa4e96453)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5ced074fa4e96453)]
    #[bench::space_run(args = (8usize), setup = setup_native_5ced074fa4e96453)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5ced074fa4e96453)]
    #[bench::alternating(args = (10usize), setup = setup_native_5ced074fa4e96453)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5ced074fa4e96453)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5ced074fa4e96453)]
    fn native_5ced074fa4e96453(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5ced074fa4e96453"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ced074fa4e96453(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5CED074FA4E96453,
        GROUP_NAME,
        "count_rust_pattern_5ced074fa4e96453"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ced074fa4e96453)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ced074fa4e96453)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ced074fa4e96453)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ced074fa4e96453)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ced074fa4e96453)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ced074fa4e96453)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ced074fa4e96453)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ced074fa4e96453)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ced074fa4e96453)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ced074fa4e96453)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ced074fa4e96453)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ced074fa4e96453)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ced074fa4e96453)]
    fn reference_5ced074fa4e96453(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ced074fa4e96453"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b83889236891590e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B83889236891590E,
        GROUP_NAME,
        "count_rust_m_use_import_s_b83889236891590e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b83889236891590e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b83889236891590e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b83889236891590e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b83889236891590e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b83889236891590e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b83889236891590e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b83889236891590e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b83889236891590e)]
    #[bench::space_run(args = (8usize), setup = setup_native_b83889236891590e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b83889236891590e)]
    #[bench::alternating(args = (10usize), setup = setup_native_b83889236891590e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b83889236891590e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b83889236891590e)]
    fn native_b83889236891590e(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b83889236891590e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b83889236891590e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B83889236891590E,
        GROUP_NAME,
        "count_rust_m_use_import_s_b83889236891590e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b83889236891590e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b83889236891590e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b83889236891590e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b83889236891590e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b83889236891590e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b83889236891590e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b83889236891590e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b83889236891590e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b83889236891590e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b83889236891590e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b83889236891590e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b83889236891590e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b83889236891590e)]
    fn reference_b83889236891590e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b83889236891590e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3b56c27f193e130b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3B56C27F193E130B,
        GROUP_NAME,
        "count_rust_param_returns_type_typedef_3b56c27f193e130b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3b56c27f193e130b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3b56c27f193e130b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3b56c27f193e130b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3b56c27f193e130b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3b56c27f193e130b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3b56c27f193e130b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3b56c27f193e130b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3b56c27f193e130b)]
    #[bench::space_run(args = (8usize), setup = setup_native_3b56c27f193e130b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3b56c27f193e130b)]
    #[bench::alternating(args = (10usize), setup = setup_native_3b56c27f193e130b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3b56c27f193e130b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3b56c27f193e130b)]
    fn native_3b56c27f193e130b(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3b56c27f193e130b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3b56c27f193e130b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3B56C27F193E130B,
        GROUP_NAME,
        "count_rust_param_returns_type_typedef_3b56c27f193e130b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3b56c27f193e130b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3b56c27f193e130b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3b56c27f193e130b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3b56c27f193e130b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3b56c27f193e130b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3b56c27f193e130b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3b56c27f193e130b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3b56c27f193e130b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3b56c27f193e130b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3b56c27f193e130b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3b56c27f193e130b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3b56c27f193e130b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3b56c27f193e130b)]
    fn reference_3b56c27f193e130b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3b56c27f193e130b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_149566d68bc9ce08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_149566D68BC9CE08,
        GROUP_NAME,
        "count_rust_rstest_mock_unmock_mockrequi_149566d68bc9ce08"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_149566d68bc9ce08)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_149566d68bc9ce08)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_149566d68bc9ce08)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_149566d68bc9ce08)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_149566d68bc9ce08)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_149566d68bc9ce08)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_149566d68bc9ce08)]
    #[bench::zero_run(args = (7usize), setup = setup_native_149566d68bc9ce08)]
    #[bench::space_run(args = (8usize), setup = setup_native_149566d68bc9ce08)]
    #[bench::newline_run(args = (9usize), setup = setup_native_149566d68bc9ce08)]
    #[bench::alternating(args = (10usize), setup = setup_native_149566d68bc9ce08)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_149566d68bc9ce08)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_149566d68bc9ce08)]
    fn native_149566d68bc9ce08(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_149566d68bc9ce08"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_149566d68bc9ce08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_149566D68BC9CE08,
        GROUP_NAME,
        "count_rust_rstest_mock_unmock_mockrequi_149566d68bc9ce08"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_149566d68bc9ce08)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_149566d68bc9ce08)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_149566d68bc9ce08)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_149566d68bc9ce08)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_149566d68bc9ce08)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_149566d68bc9ce08)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_149566d68bc9ce08)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_149566d68bc9ce08)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_149566d68bc9ce08)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_149566d68bc9ce08)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_149566d68bc9ce08)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_149566d68bc9ce08)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_149566d68bc9ce08)]
    fn reference_149566d68bc9ce08(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_149566d68bc9ce08"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c07cd6067cd847fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C07CD6067CD847FC,
        GROUP_NAME,
        "count_rust_every_s_d_s_c07cd6067cd847fc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c07cd6067cd847fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c07cd6067cd847fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c07cd6067cd847fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c07cd6067cd847fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c07cd6067cd847fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c07cd6067cd847fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c07cd6067cd847fc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c07cd6067cd847fc)]
    #[bench::space_run(args = (8usize), setup = setup_native_c07cd6067cd847fc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c07cd6067cd847fc)]
    #[bench::alternating(args = (10usize), setup = setup_native_c07cd6067cd847fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c07cd6067cd847fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c07cd6067cd847fc)]
    fn native_c07cd6067cd847fc(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c07cd6067cd847fc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c07cd6067cd847fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C07CD6067CD847FC,
        GROUP_NAME,
        "count_rust_every_s_d_s_c07cd6067cd847fc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c07cd6067cd847fc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c07cd6067cd847fc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c07cd6067cd847fc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c07cd6067cd847fc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c07cd6067cd847fc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c07cd6067cd847fc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c07cd6067cd847fc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c07cd6067cd847fc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c07cd6067cd847fc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c07cd6067cd847fc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c07cd6067cd847fc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c07cd6067cd847fc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c07cd6067cd847fc)]
    fn reference_c07cd6067cd847fc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c07cd6067cd847fc"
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
                criterion::BenchmarkId::new(NATIVE_6477F1165969CA39.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6477f1165969ca39(regime);
                    bencher.iter(|| native_6477f1165969ca39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6477F1165969CA39.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6477f1165969ca39(regime);
                    bencher.iter(|| reference_6477f1165969ca39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E7E638A071EA2A80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e7e638a071ea2a80(regime);
                    bencher.iter(|| native_e7e638a071ea2a80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E7E638A071EA2A80.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e7e638a071ea2a80(regime);
                    bencher.iter(|| reference_e7e638a071ea2a80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C88AD3080F57D7E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c88ad3080f57d7e1(regime);
                    bencher.iter(|| native_c88ad3080f57d7e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C88AD3080F57D7E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c88ad3080f57d7e1(regime);
                    bencher.iter(|| reference_c88ad3080f57d7e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_128BFC4609DE797B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_128bfc4609de797b(regime);
                    bencher.iter(|| native_128bfc4609de797b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_128BFC4609DE797B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_128bfc4609de797b(regime);
                    bencher.iter(|| reference_128bfc4609de797b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A07B3078D490E176.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a07b3078d490e176(regime);
                    bencher.iter(|| native_a07b3078d490e176(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A07B3078D490E176.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a07b3078d490e176(regime);
                    bencher.iter(|| reference_a07b3078d490e176(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DEE688FB30AA59E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dee688fb30aa59e6(regime);
                    bencher.iter(|| native_dee688fb30aa59e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DEE688FB30AA59E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dee688fb30aa59e6(regime);
                    bencher.iter(|| reference_dee688fb30aa59e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CB8A038B4FE44865.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cb8a038b4fe44865(regime);
                    bencher.iter(|| native_cb8a038b4fe44865(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CB8A038B4FE44865.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cb8a038b4fe44865(regime);
                    bencher.iter(|| reference_cb8a038b4fe44865(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_976834893E33AE15.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_976834893e33ae15(regime);
                    bencher.iter(|| native_976834893e33ae15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_976834893E33AE15.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_976834893e33ae15(regime);
                    bencher.iter(|| reference_976834893e33ae15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C9AFAF2038CE0C4A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c9afaf2038ce0c4a(regime);
                    bencher.iter(|| native_c9afaf2038ce0c4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C9AFAF2038CE0C4A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c9afaf2038ce0c4a(regime);
                    bencher.iter(|| reference_c9afaf2038ce0c4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CD778E5837E20171.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cd778e5837e20171(regime);
                    bencher.iter(|| native_cd778e5837e20171(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CD778E5837E20171.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cd778e5837e20171(regime);
                    bencher.iter(|| reference_cd778e5837e20171(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BA880C05009C06F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ba880c05009c06f4(regime);
                    bencher.iter(|| native_ba880c05009c06f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BA880C05009C06F4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ba880c05009c06f4(regime);
                    bencher.iter(|| reference_ba880c05009c06f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DA93FF1D948C4997.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_da93ff1d948c4997(regime);
                    bencher.iter(|| native_da93ff1d948c4997(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DA93FF1D948C4997.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_da93ff1d948c4997(regime);
                    bencher.iter(|| reference_da93ff1d948c4997(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E775A54995EBEF20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e775a54995ebef20(regime);
                    bencher.iter(|| native_e775a54995ebef20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E775A54995EBEF20.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e775a54995ebef20(regime);
                    bencher.iter(|| reference_e775a54995ebef20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_503EA48F3209B410.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_503ea48f3209b410(regime);
                    bencher.iter(|| native_503ea48f3209b410(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_503EA48F3209B410.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_503ea48f3209b410(regime);
                    bencher.iter(|| reference_503ea48f3209b410(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E353269161D9ECD4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e353269161d9ecd4(regime);
                    bencher.iter(|| native_e353269161d9ecd4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E353269161D9ECD4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e353269161d9ecd4(regime);
                    bencher.iter(|| reference_e353269161d9ecd4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FC6A486E2A1078A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fc6a486e2a1078a6(regime);
                    bencher.iter(|| native_fc6a486e2a1078a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FC6A486E2A1078A6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fc6a486e2a1078a6(regime);
                    bencher.iter(|| reference_fc6a486e2a1078a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_36DAE6908D9DD3B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_36dae6908d9dd3b0(regime);
                    bencher.iter(|| native_36dae6908d9dd3b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_36DAE6908D9DD3B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_36dae6908d9dd3b0(regime);
                    bencher.iter(|| reference_36dae6908d9dd3b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FC83D50C6440AC4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fc83d50c6440ac4f(regime);
                    bencher.iter(|| native_fc83d50c6440ac4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FC83D50C6440AC4F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fc83d50c6440ac4f(regime);
                    bencher.iter(|| reference_fc83d50c6440ac4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2E15A1AAB79A7AFD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2e15a1aab79a7afd(regime);
                    bencher.iter(|| native_2e15a1aab79a7afd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2E15A1AAB79A7AFD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2e15a1aab79a7afd(regime);
                    bencher.iter(|| reference_2e15a1aab79a7afd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7222AC37D3C3EDB0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7222ac37d3c3edb0(regime);
                    bencher.iter(|| native_7222ac37d3c3edb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7222AC37D3C3EDB0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7222ac37d3c3edb0(regime);
                    bencher.iter(|| reference_7222ac37d3c3edb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F5D9A3DD5208B192.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f5d9a3dd5208b192(regime);
                    bencher.iter(|| native_f5d9a3dd5208b192(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F5D9A3DD5208B192.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f5d9a3dd5208b192(regime);
                    bencher.iter(|| reference_f5d9a3dd5208b192(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A56C9804A7C66811.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a56c9804a7c66811(regime);
                    bencher.iter(|| native_a56c9804a7c66811(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A56C9804A7C66811.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a56c9804a7c66811(regime);
                    bencher.iter(|| reference_a56c9804a7c66811(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_29E4A00A32C6CE68.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_29e4a00a32c6ce68(regime);
                    bencher.iter(|| native_29e4a00a32c6ce68(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_29E4A00A32C6CE68.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_29e4a00a32c6ce68(regime);
                    bencher.iter(|| reference_29e4a00a32c6ce68(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_66A6B0DC9902BD18.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_66a6b0dc9902bd18(regime);
                    bencher.iter(|| native_66a6b0dc9902bd18(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_66A6B0DC9902BD18.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_66a6b0dc9902bd18(regime);
                    bencher.iter(|| reference_66a6b0dc9902bd18(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FEC6A3B093982F10.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fec6a3b093982f10(regime);
                    bencher.iter(|| native_fec6a3b093982f10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FEC6A3B093982F10.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fec6a3b093982f10(regime);
                    bencher.iter(|| reference_fec6a3b093982f10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9C00025C1B0507F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9c00025c1b0507f9(regime);
                    bencher.iter(|| native_9c00025c1b0507f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9C00025C1B0507F9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9c00025c1b0507f9(regime);
                    bencher.iter(|| reference_9c00025c1b0507f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_424F71C0CA9195FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_424f71c0ca9195ff(regime);
                    bencher.iter(|| native_424f71c0ca9195ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_424F71C0CA9195FF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_424f71c0ca9195ff(regime);
                    bencher.iter(|| reference_424f71c0ca9195ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5CED074FA4E96453.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5ced074fa4e96453(regime);
                    bencher.iter(|| native_5ced074fa4e96453(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5CED074FA4E96453.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ced074fa4e96453(regime);
                    bencher.iter(|| reference_5ced074fa4e96453(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B83889236891590E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b83889236891590e(regime);
                    bencher.iter(|| native_b83889236891590e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B83889236891590E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b83889236891590e(regime);
                    bencher.iter(|| reference_b83889236891590e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3B56C27F193E130B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3b56c27f193e130b(regime);
                    bencher.iter(|| native_3b56c27f193e130b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3B56C27F193E130B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3b56c27f193e130b(regime);
                    bencher.iter(|| reference_3b56c27f193e130b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_149566D68BC9CE08.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_149566d68bc9ce08(regime);
                    bencher.iter(|| native_149566d68bc9ce08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_149566D68BC9CE08.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_149566d68bc9ce08(regime);
                    bencher.iter(|| reference_149566d68bc9ce08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C07CD6067CD847FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c07cd6067cd847fc(regime);
                    bencher.iter(|| native_c07cd6067cd847fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C07CD6067CD847FC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c07cd6067cd847fc(regime);
                    bencher.iter(|| reference_c07cd6067cd847fc(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_6477F1165969CA39 , REFERENCE_6477F1165969CA39 , NATIVE_E7E638A071EA2A80 , REFERENCE_E7E638A071EA2A80 , NATIVE_C88AD3080F57D7E1 , REFERENCE_C88AD3080F57D7E1 , NATIVE_128BFC4609DE797B , REFERENCE_128BFC4609DE797B , NATIVE_A07B3078D490E176 , REFERENCE_A07B3078D490E176 , NATIVE_DEE688FB30AA59E6 , REFERENCE_DEE688FB30AA59E6 , NATIVE_CB8A038B4FE44865 , REFERENCE_CB8A038B4FE44865 , NATIVE_976834893E33AE15 , REFERENCE_976834893E33AE15 , NATIVE_C9AFAF2038CE0C4A , REFERENCE_C9AFAF2038CE0C4A , NATIVE_CD778E5837E20171 , REFERENCE_CD778E5837E20171 , NATIVE_BA880C05009C06F4 , REFERENCE_BA880C05009C06F4 , NATIVE_DA93FF1D948C4997 , REFERENCE_DA93FF1D948C4997 , NATIVE_E775A54995EBEF20 , REFERENCE_E775A54995EBEF20 , NATIVE_503EA48F3209B410 , REFERENCE_503EA48F3209B410 , NATIVE_E353269161D9ECD4 , REFERENCE_E353269161D9ECD4 , NATIVE_FC6A486E2A1078A6 , REFERENCE_FC6A486E2A1078A6 , NATIVE_36DAE6908D9DD3B0 , REFERENCE_36DAE6908D9DD3B0 , NATIVE_FC83D50C6440AC4F , REFERENCE_FC83D50C6440AC4F , NATIVE_2E15A1AAB79A7AFD , REFERENCE_2E15A1AAB79A7AFD , NATIVE_7222AC37D3C3EDB0 , REFERENCE_7222AC37D3C3EDB0 , NATIVE_F5D9A3DD5208B192 , REFERENCE_F5D9A3DD5208B192 , NATIVE_A56C9804A7C66811 , REFERENCE_A56C9804A7C66811 , NATIVE_29E4A00A32C6CE68 , REFERENCE_29E4A00A32C6CE68 , NATIVE_66A6B0DC9902BD18 , REFERENCE_66A6B0DC9902BD18 , NATIVE_FEC6A3B093982F10 , REFERENCE_FEC6A3B093982F10 , NATIVE_9C00025C1B0507F9 , REFERENCE_9C00025C1B0507F9 , NATIVE_424F71C0CA9195FF , REFERENCE_424F71C0CA9195FF , NATIVE_5CED074FA4E96453 , REFERENCE_5CED074FA4E96453 , NATIVE_B83889236891590E , REFERENCE_B83889236891590E , NATIVE_3B56C27F193E130B , REFERENCE_3B56C27F193E130B , NATIVE_149566D68BC9CE08 , REFERENCE_149566D68BC9CE08 , NATIVE_C07CD6067CD847FC , REFERENCE_C07CD6067CD847FC] , } , } ,);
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
