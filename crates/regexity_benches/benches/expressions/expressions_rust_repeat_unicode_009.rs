//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_repeat_unicode_009";
regexity::regex!(Native0, "todo\\((#|@)?\\S+\\)", dialect = Rust);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "<(?P<optional>\\?)?file:(?P<include>..*)>",
    dialect = Rust
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native2, "env::var(_os)?\\(\"([^\"]+)", dialect = Rust);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "url\\(['\"]?([^'\")]+)['\"]?\\)", dialect = Rust);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "\\(\\?P?<([[:word:]]+)>.+?\\)", dialect = Rust);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "https?://([^/]+)/browse/([A-Z]+-\\d+)",
    dialect = Rust
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "https?://[^\\s\\)\\]\\},\\\"'`<>]+",
    dialect = Rust
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native7, "https?://\\S+", dialect = Rust);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "https?://[^\\s<>\\\"'`\\]\\[\\)\\(\\}\\{]+",
    dialect = Rust
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "https?://[\\w\\d./\\?=%\\-&#:+@~!,;]+",
    dialect = Rust
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Native10, "https?://[^:]+:[^@]+@", dialect = Rust);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "(?s)<(?:codewhale:)?tool_call[^>]*>\\s*(.*?)\\s*</(?:codewhale:)?tool_call>",
    dialect = Rust
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "(?is)<script[^>]*>.*?</script>", dialect = Rust);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "(?is)<style[^>]*>.*?</style>", dialect = Rust);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Native14, "ya29\\\\.[0-9A-Za-z\\\\-_]+", dialect = Rust);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "(?i)\\.[a-zA-Z][\\w-]*\\s*\\{[^}]*\\}",
    dialect = Rust
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Native16,
    "https://biomejs.dev/schemas/([\\d.]+)/schema.json",
    dialect = Rust
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Native17,
    "\"logs_alias\".\"[a-zA-Z0-9_]{1,16}\" \"literal\"",
    dialect = Rust
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Native18,
    "\"logs_alias\".\"[a-zA-Z0-9_]{1,16}\" \"last_mod_month\"",
    dialect = Rust
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Native19,
    "\"logs_alias\".\"[a-zA-Z0-9_]{1,16}\" \"logs_content\"",
    dialect = Rust
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Native20,
    "\"logs_alias\".\"[a-zA-Z0-9_]{1,16}\" \"cube_user\"",
    dialect = Rust
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Native21,
    "CASE WHEN \\(\"logs_alias\".\"[a-zA-Z0-9_]{1,16}\" IS NOT NULL\\) THEN \"logs_alias\".\"[a-zA-Z0-9_]{1,16}\" ELSE 0 END \"sum_price\"",
    dialect = Rust
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Native22, "/\\\\.pnpm/[^/]*@([^/_]+)", dialect = Rust);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "\u{e200}cite\u{e202}([^\u{e201}]+)\u{e201}",
    dialect = Rust
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Native24,
    "[ \\t\\f\\v\\r\\xa0\\u{2000}-\\u{200b}\\u{2028}\\u{2029}\\u{3000}]+",
    dialect = Rust
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Native25,
    "[\\u{2500}-\\u{257F}\\u{2580}-\\u{259F}\\u{25A0}-\\u{25FF}\\u{27A0}-\\u{27BF}]+",
    dialect = Rust
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Native26, "[\\n\\s]+", dialect = Rust);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
static ENTRIES: [support::Entry; 27usize] = [
    support::Entry {
        local: 0usize,
        index: 13814usize,
        id: "e781ea2973007379",
        pattern: "todo\\((#|@)?\\S+\\)",
        engine: "Rust regex",
        url: "https://github.com/denoland/deno_lint/blob/2dd8ec6b3796d4ae3a455456fa63b22f123e5cab/src/rules/ban_untagged_todo.rs#L58",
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
        index: 4248usize,
        id: "2b6e92385d4c145d",
        pattern: "<(?P<optional>\\?)?file:(?P<include>..*)>",
        engine: "Rust regex",
        url: "https://github.com/facebook/buck2/blob/6200659522f23add84a9cd842e6689ba7556caca/app/buck2_common/src/legacy_configs/parser.rs#L107",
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
        index: 14118usize,
        id: "6b5dfdcaa7b7fdc8",
        pattern: "env::var(_os)?\\(\"([^\"]+)",
        engine: "Rust regex",
        url: "https://github.com/rust-lang/rust/blob/6bb812b714cce8e08864b7b569303f25ab08eaad/src/tools/tidy/src/features.rs#L606",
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
        index: 14251usize,
        id: "6bd5667ce683609f",
        pattern: "url\\(['\"]?([^'\")]+)['\"]?\\)",
        engine: "Rust regex",
        url: "https://github.com/firecrawl/firecrawl/blob/9bf1242b9562cfc710b85cd74127f2628561737a/apps/api/native/src/html.rs#L15",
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
        index: 6527usize,
        id: "dff8def89f178bb4",
        pattern: "\\(\\?P?<([[:word:]]+)>.+?\\)",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/pipeline/src/etl/processor/regex.rs#L41",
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
        index: 14362usize,
        id: "1cad20c9144661d4",
        pattern: "https?://([^/]+)/browse/([A-Z]+-\\d+)",
        engine: "Rust regex",
        url: "https://github.com/CortexLM/cortex-code/blob/7954d0218faf6f26aa84df0f6d8b09ea9f2e5ac9/src/cortex-engine/src/jira/client.rs#L38",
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
        index: 14681usize,
        id: "af21b4a00ffe7319",
        pattern: "https?://[^\\s\\)\\]\\},\\\"'`<>]+",
        engine: "Rust regex",
        url: "https://github.com/OGismatulin/zeroclaw-source/blob/1a5b7bf826c1834bd8de4bd8d414d16a0d225043/crates/zeroclaw-tools/src/browser_delegate.rs#L74",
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
        index: 13425usize,
        id: "bc5f658e099f7bf9",
        pattern: "https?://\\S+",
        engine: "Rust regex",
        url: "https://github.com/medialab/xan/blob/60a89e5e2644400dec0f227f0d75ef3962ef92ed/src/cmd/help.rs#L659",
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
        index: 14612usize,
        id: "cc0c9497b05b1311",
        pattern: "https?://[^\\s<>\\\"'`\\]\\[\\)\\(\\}\\{]+",
        engine: "Rust regex",
        url: "https://github.com/blissito/ghostycode/blob/955b860e146f8f78ad4215a4748b19d8354cde61/crates/tui/src/commands/groups/session/export.rs#L791",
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
        index: 14850usize,
        id: "db9bbb8f5c75ae84",
        pattern: "https?://[\\w\\d./\\?=%\\-&#:+@~!,;]+",
        engine: "Rust regex",
        url: "https://github.com/hostbill1/ii-openhuman/blob/f9de38d6f9bc252501ef79f772b96aedf3926a4d/src/openhuman/redirect_links/ops.rs#L21",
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
        index: 14073usize,
        id: "f1f480cf60a52d85",
        pattern: "https?://[^:]+:[^@]+@",
        engine: "Rust regex",
        url: "https://github.com/aaif-goose/goose/blob/8ae4e4ba02836529790f47109b8785e8b42843a7/crates/goose/src/posthog.rs#L524",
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
        index: 14219usize,
        id: "03f5783d7fd493e9",
        pattern: "(?s)<(?:codewhale:)?tool_call[^>]*>\\s*(.*?)\\s*</(?:codewhale:)?tool_call>",
        engine: "Rust regex",
        url: "https://github.com/Hmbown/CodeWhale/blob/53cfc37011c2e131c3e1dbd0f0845631b3634f37/crates/core/src/tool_parser.rs#L111",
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
        index: 14405usize,
        id: "086ac8e2d073ad65",
        pattern: "(?is)<script[^>]*>.*?</script>",
        engine: "Rust regex",
        url: "https://github.com/coohu/DeepSeek-TUI/blob/c7ed05a07ca2d78bcc13593e84cc2392db0e8038/crates/tui/src/tools/fetch_url.rs#L35",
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
        index: 14406usize,
        id: "e34cb56a64d2cdaf",
        pattern: "(?is)<style[^>]*>.*?</style>",
        engine: "Rust regex",
        url: "https://github.com/coohu/DeepSeek-TUI/blob/c7ed05a07ca2d78bcc13593e84cc2392db0e8038/crates/tui/src/tools/fetch_url.rs#L38",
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
        index: 13928usize,
        id: "f9a1df38ed4756cd",
        pattern: "ya29\\\\.[0-9A-Za-z\\\\-_]+",
        engine: "Rust regex",
        url: "https://github.com/biomejs/biome/blob/e2fc03669886732ac9c768aa00f3ffae46241848/crates/biome_js_analyze/src/lint/security/no_secrets.rs#L234",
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
        index: 14279usize,
        id: "755fd202e2b44d40",
        pattern: "(?i)\\.[a-zA-Z][\\w-]*\\s*\\{[^}]*\\}",
        engine: "Rust regex",
        url: "https://github.com/xberg-io/xberg/blob/3025e8cbb22bd653443428a4ac352489a7f9b831/crates/xberg/src/text/quality.rs#L48",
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
        index: 13389usize,
        id: "0e017fc36b555322",
        pattern: "https://biomejs.dev/schemas/([\\d.]+)/schema.json",
        engine: "Rust regex",
        url: "https://github.com/biomejs/biome/blob/e2fc03669886732ac9c768aa00f3ffae46241848/crates/biome_configuration/src/lib.rs#L540",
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
        index: 14454usize,
        id: "3fa953f891597c19",
        pattern: "\"logs_alias\".\"[a-zA-Z0-9_]{1,16}\" \"literal\"",
        engine: "Rust regex",
        url: "https://github.com/ezeslucky/axis/blob/6a0ae89cf5171140e9009ff7ffa93e28361c75a8/rust/cubesql/cubesql/src/compile/test/test_wrapper.rs#L1192",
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
        index: 14451usize,
        id: "615220a761cc60b2",
        pattern: "\"logs_alias\".\"[a-zA-Z0-9_]{1,16}\" \"last_mod_month\"",
        engine: "Rust regex",
        url: "https://github.com/ezeslucky/axis/blob/6a0ae89cf5171140e9009ff7ffa93e28361c75a8/rust/cubesql/cubesql/src/compile/test/test_wrapper.rs#L1185",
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
        index: 14450usize,
        id: "8af4f6a8693b6d63",
        pattern: "\"logs_alias\".\"[a-zA-Z0-9_]{1,16}\" \"logs_content\"",
        engine: "Rust regex",
        url: "https://github.com/ezeslucky/axis/blob/6a0ae89cf5171140e9009ff7ffa93e28361c75a8/rust/cubesql/cubesql/src/compile/test/test_wrapper.rs#L1182",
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
        index: 14453usize,
        id: "add764a07b564143",
        pattern: "\"logs_alias\".\"[a-zA-Z0-9_]{1,16}\" \"cube_user\"",
        engine: "Rust regex",
        url: "https://github.com/ezeslucky/axis/blob/6a0ae89cf5171140e9009ff7ffa93e28361c75a8/rust/cubesql/cubesql/src/compile/test/test_wrapper.rs#L1190",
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
        index: 14452usize,
        id: "b749fa8c30caa6a2",
        pattern: "CASE WHEN \\(\"logs_alias\".\"[a-zA-Z0-9_]{1,16}\" IS NOT NULL\\) THEN \"logs_alias\".\"[a-zA-Z0-9_]{1,16}\" ELSE 0 END \"sum_price\"",
        engine: "Rust regex",
        url: "https://github.com/ezeslucky/axis/blob/6a0ae89cf5171140e9009ff7ffa93e28361c75a8/rust/cubesql/cubesql/src/compile/test/test_wrapper.rs#L1187",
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
        index: 3610usize,
        id: "ab072e4898d2e84b",
        pattern: "/\\\\.pnpm/[^/]*@([^/_]+)",
        engine: "Rust regex",
        url: "https://github.com/web-infra-dev/rspack/blob/19f07b50cccabb05ec3eae47c79fb4d0a6889d11/crates/rspack_plugin_mf/src/sharing/collect_shared_entry_plugin.rs#L50",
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
        index: 14424usize,
        id: "94740652f876f3a4",
        pattern: "\u{e200}cite\u{e202}([^\u{e201}]+)\u{e201}",
        engine: "Rust regex",
        url: "https://github.com/hanzoai/dev/blob/04d0cc4b3064a38580c06d532061a7b87fa8ecc7/code-rs/tui/src/markdown.rs#L186",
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
        index: 14285usize,
        id: "465ec7fd015231f7",
        pattern: "[ \\t\\f\\v\\r\\xa0\\u{2000}-\\u{200b}\\u{2028}\\u{2029}\\u{3000}]+",
        engine: "Rust regex",
        url: "https://github.com/xberg-io/xberg/blob/3025e8cbb22bd653443428a4ac352489a7f9b831/crates/xberg/src/text/quality.rs#L313",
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
        index: 14061usize,
        id: "7f15e7b60f21a930",
        pattern: "[\\u{2500}-\\u{257F}\\u{2580}-\\u{259F}\\u{25A0}-\\u{25FF}\\u{27A0}-\\u{27BF}]+",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/php/artisan_cmd.rs#L9",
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
        index: 14691usize,
        id: "b239b5569cd8cd7d",
        pattern: "[\\n\\s]+",
        engine: "Rust regex",
        url: "https://github.com/Dylanmurzello/zed-android-port/blob/1755a0d45865f985bbfa27f65350a840c7df52d2/crates/language/src/buffer_tests.rs#L896",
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
];
mod measurements {
    use super::*;
    fn setup_native_e781ea2973007379(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E781EA2973007379,
        GROUP_NAME,
        "count_rust_todo_s_e781ea2973007379"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e781ea2973007379)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e781ea2973007379)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e781ea2973007379)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e781ea2973007379)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e781ea2973007379)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e781ea2973007379)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e781ea2973007379)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e781ea2973007379)]
    #[bench::space_run(args = (8usize), setup = setup_native_e781ea2973007379)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e781ea2973007379)]
    #[bench::alternating(args = (10usize), setup = setup_native_e781ea2973007379)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e781ea2973007379)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e781ea2973007379)]
    fn native_e781ea2973007379(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e781ea2973007379"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e781ea2973007379(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E781EA2973007379,
        GROUP_NAME,
        "count_rust_todo_s_e781ea2973007379"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e781ea2973007379)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e781ea2973007379)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e781ea2973007379)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e781ea2973007379)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e781ea2973007379)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e781ea2973007379)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e781ea2973007379)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e781ea2973007379)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e781ea2973007379)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e781ea2973007379)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e781ea2973007379)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e781ea2973007379)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e781ea2973007379)]
    fn reference_e781ea2973007379(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e781ea2973007379"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2b6e92385d4c145d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2B6E92385D4C145D,
        GROUP_NAME,
        "count_rust_p_optional_file_p_2b6e92385d4c145d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2b6e92385d4c145d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2b6e92385d4c145d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2b6e92385d4c145d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2b6e92385d4c145d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2b6e92385d4c145d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2b6e92385d4c145d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2b6e92385d4c145d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2b6e92385d4c145d)]
    #[bench::space_run(args = (8usize), setup = setup_native_2b6e92385d4c145d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2b6e92385d4c145d)]
    #[bench::alternating(args = (10usize), setup = setup_native_2b6e92385d4c145d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2b6e92385d4c145d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2b6e92385d4c145d)]
    fn native_2b6e92385d4c145d(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2b6e92385d4c145d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2b6e92385d4c145d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2B6E92385D4C145D,
        GROUP_NAME,
        "count_rust_p_optional_file_p_2b6e92385d4c145d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2b6e92385d4c145d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2b6e92385d4c145d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2b6e92385d4c145d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2b6e92385d4c145d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2b6e92385d4c145d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2b6e92385d4c145d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2b6e92385d4c145d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2b6e92385d4c145d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2b6e92385d4c145d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2b6e92385d4c145d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2b6e92385d4c145d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2b6e92385d4c145d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2b6e92385d4c145d)]
    fn reference_2b6e92385d4c145d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2b6e92385d4c145d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6b5dfdcaa7b7fdc8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6B5DFDCAA7B7FDC8,
        GROUP_NAME,
        "count_rust_env_var_os_6b5dfdcaa7b7fdc8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6b5dfdcaa7b7fdc8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6b5dfdcaa7b7fdc8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6b5dfdcaa7b7fdc8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6b5dfdcaa7b7fdc8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6b5dfdcaa7b7fdc8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6b5dfdcaa7b7fdc8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6b5dfdcaa7b7fdc8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6b5dfdcaa7b7fdc8)]
    #[bench::space_run(args = (8usize), setup = setup_native_6b5dfdcaa7b7fdc8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6b5dfdcaa7b7fdc8)]
    #[bench::alternating(args = (10usize), setup = setup_native_6b5dfdcaa7b7fdc8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6b5dfdcaa7b7fdc8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6b5dfdcaa7b7fdc8)]
    fn native_6b5dfdcaa7b7fdc8(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6b5dfdcaa7b7fdc8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6b5dfdcaa7b7fdc8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6B5DFDCAA7B7FDC8,
        GROUP_NAME,
        "count_rust_env_var_os_6b5dfdcaa7b7fdc8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6b5dfdcaa7b7fdc8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6b5dfdcaa7b7fdc8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6b5dfdcaa7b7fdc8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6b5dfdcaa7b7fdc8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6b5dfdcaa7b7fdc8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6b5dfdcaa7b7fdc8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6b5dfdcaa7b7fdc8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6b5dfdcaa7b7fdc8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6b5dfdcaa7b7fdc8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6b5dfdcaa7b7fdc8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6b5dfdcaa7b7fdc8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6b5dfdcaa7b7fdc8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6b5dfdcaa7b7fdc8)]
    fn reference_6b5dfdcaa7b7fdc8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6b5dfdcaa7b7fdc8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6bd5667ce683609f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_6BD5667CE683609F, GROUP_NAME, "count_rust_url_6bd5667ce683609f")]
    #[bench::empty(args = (0usize), setup = setup_native_6bd5667ce683609f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6bd5667ce683609f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6bd5667ce683609f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6bd5667ce683609f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6bd5667ce683609f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6bd5667ce683609f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6bd5667ce683609f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6bd5667ce683609f)]
    #[bench::space_run(args = (8usize), setup = setup_native_6bd5667ce683609f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6bd5667ce683609f)]
    #[bench::alternating(args = (10usize), setup = setup_native_6bd5667ce683609f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6bd5667ce683609f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6bd5667ce683609f)]
    fn native_6bd5667ce683609f(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6bd5667ce683609f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6bd5667ce683609f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6BD5667CE683609F,
        GROUP_NAME,
        "count_rust_url_6bd5667ce683609f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6bd5667ce683609f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6bd5667ce683609f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6bd5667ce683609f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6bd5667ce683609f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6bd5667ce683609f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6bd5667ce683609f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6bd5667ce683609f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6bd5667ce683609f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6bd5667ce683609f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6bd5667ce683609f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6bd5667ce683609f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6bd5667ce683609f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6bd5667ce683609f)]
    fn reference_6bd5667ce683609f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6bd5667ce683609f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dff8def89f178bb4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DFF8DEF89F178BB4,
        GROUP_NAME,
        "count_rust_p_word_dff8def89f178bb4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dff8def89f178bb4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dff8def89f178bb4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dff8def89f178bb4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dff8def89f178bb4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dff8def89f178bb4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dff8def89f178bb4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dff8def89f178bb4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dff8def89f178bb4)]
    #[bench::space_run(args = (8usize), setup = setup_native_dff8def89f178bb4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dff8def89f178bb4)]
    #[bench::alternating(args = (10usize), setup = setup_native_dff8def89f178bb4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dff8def89f178bb4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dff8def89f178bb4)]
    fn native_dff8def89f178bb4(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dff8def89f178bb4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dff8def89f178bb4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DFF8DEF89F178BB4,
        GROUP_NAME,
        "count_rust_p_word_dff8def89f178bb4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dff8def89f178bb4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dff8def89f178bb4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dff8def89f178bb4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dff8def89f178bb4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dff8def89f178bb4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dff8def89f178bb4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dff8def89f178bb4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dff8def89f178bb4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dff8def89f178bb4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dff8def89f178bb4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dff8def89f178bb4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dff8def89f178bb4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dff8def89f178bb4)]
    fn reference_dff8def89f178bb4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dff8def89f178bb4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1cad20c9144661d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1CAD20C9144661D4,
        GROUP_NAME,
        "count_rust_https_browse_a_z_1cad20c9144661d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1cad20c9144661d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1cad20c9144661d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1cad20c9144661d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1cad20c9144661d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1cad20c9144661d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1cad20c9144661d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1cad20c9144661d4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1cad20c9144661d4)]
    #[bench::space_run(args = (8usize), setup = setup_native_1cad20c9144661d4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1cad20c9144661d4)]
    #[bench::alternating(args = (10usize), setup = setup_native_1cad20c9144661d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1cad20c9144661d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1cad20c9144661d4)]
    fn native_1cad20c9144661d4(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1cad20c9144661d4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1cad20c9144661d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1CAD20C9144661D4,
        GROUP_NAME,
        "count_rust_https_browse_a_z_1cad20c9144661d4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1cad20c9144661d4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1cad20c9144661d4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1cad20c9144661d4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1cad20c9144661d4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1cad20c9144661d4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1cad20c9144661d4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1cad20c9144661d4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1cad20c9144661d4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1cad20c9144661d4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1cad20c9144661d4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1cad20c9144661d4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1cad20c9144661d4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1cad20c9144661d4)]
    fn reference_1cad20c9144661d4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1cad20c9144661d4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_af21b4a00ffe7319(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AF21B4A00FFE7319,
        GROUP_NAME,
        "count_rust_https_s_af21b4a00ffe7319"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_af21b4a00ffe7319)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_af21b4a00ffe7319)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_af21b4a00ffe7319)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_af21b4a00ffe7319)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_af21b4a00ffe7319)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_af21b4a00ffe7319)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_af21b4a00ffe7319)]
    #[bench::zero_run(args = (7usize), setup = setup_native_af21b4a00ffe7319)]
    #[bench::space_run(args = (8usize), setup = setup_native_af21b4a00ffe7319)]
    #[bench::newline_run(args = (9usize), setup = setup_native_af21b4a00ffe7319)]
    #[bench::alternating(args = (10usize), setup = setup_native_af21b4a00ffe7319)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_af21b4a00ffe7319)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_af21b4a00ffe7319)]
    fn native_af21b4a00ffe7319(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_af21b4a00ffe7319"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af21b4a00ffe7319(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF21B4A00FFE7319,
        GROUP_NAME,
        "count_rust_https_s_af21b4a00ffe7319"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af21b4a00ffe7319)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af21b4a00ffe7319)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af21b4a00ffe7319)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af21b4a00ffe7319)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af21b4a00ffe7319)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af21b4a00ffe7319)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af21b4a00ffe7319)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af21b4a00ffe7319)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af21b4a00ffe7319)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af21b4a00ffe7319)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af21b4a00ffe7319)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af21b4a00ffe7319)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af21b4a00ffe7319)]
    fn reference_af21b4a00ffe7319(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af21b4a00ffe7319"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bc5f658e099f7bf9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BC5F658E099F7BF9,
        GROUP_NAME,
        "count_rust_https_s_bc5f658e099f7bf9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bc5f658e099f7bf9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bc5f658e099f7bf9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bc5f658e099f7bf9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bc5f658e099f7bf9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bc5f658e099f7bf9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bc5f658e099f7bf9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bc5f658e099f7bf9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bc5f658e099f7bf9)]
    #[bench::space_run(args = (8usize), setup = setup_native_bc5f658e099f7bf9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bc5f658e099f7bf9)]
    #[bench::alternating(args = (10usize), setup = setup_native_bc5f658e099f7bf9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bc5f658e099f7bf9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bc5f658e099f7bf9)]
    fn native_bc5f658e099f7bf9(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bc5f658e099f7bf9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bc5f658e099f7bf9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BC5F658E099F7BF9,
        GROUP_NAME,
        "count_rust_https_s_bc5f658e099f7bf9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bc5f658e099f7bf9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bc5f658e099f7bf9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bc5f658e099f7bf9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bc5f658e099f7bf9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bc5f658e099f7bf9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bc5f658e099f7bf9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bc5f658e099f7bf9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bc5f658e099f7bf9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bc5f658e099f7bf9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bc5f658e099f7bf9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bc5f658e099f7bf9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bc5f658e099f7bf9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bc5f658e099f7bf9)]
    fn reference_bc5f658e099f7bf9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bc5f658e099f7bf9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cc0c9497b05b1311(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CC0C9497B05B1311,
        GROUP_NAME,
        "count_rust_https_s_cc0c9497b05b1311"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cc0c9497b05b1311)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cc0c9497b05b1311)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cc0c9497b05b1311)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cc0c9497b05b1311)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cc0c9497b05b1311)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cc0c9497b05b1311)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cc0c9497b05b1311)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cc0c9497b05b1311)]
    #[bench::space_run(args = (8usize), setup = setup_native_cc0c9497b05b1311)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cc0c9497b05b1311)]
    #[bench::alternating(args = (10usize), setup = setup_native_cc0c9497b05b1311)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cc0c9497b05b1311)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cc0c9497b05b1311)]
    fn native_cc0c9497b05b1311(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cc0c9497b05b1311"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc0c9497b05b1311(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC0C9497B05B1311,
        GROUP_NAME,
        "count_rust_https_s_cc0c9497b05b1311"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc0c9497b05b1311)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc0c9497b05b1311)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc0c9497b05b1311)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc0c9497b05b1311)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc0c9497b05b1311)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc0c9497b05b1311)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc0c9497b05b1311)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc0c9497b05b1311)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc0c9497b05b1311)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc0c9497b05b1311)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc0c9497b05b1311)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc0c9497b05b1311)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc0c9497b05b1311)]
    fn reference_cc0c9497b05b1311(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc0c9497b05b1311"
        );
        std::hint::black_box(result)
    }
    fn setup_native_db9bbb8f5c75ae84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DB9BBB8F5C75AE84,
        GROUP_NAME,
        "count_rust_https_w_d_db9bbb8f5c75ae84"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_db9bbb8f5c75ae84)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_db9bbb8f5c75ae84)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_db9bbb8f5c75ae84)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_db9bbb8f5c75ae84)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_db9bbb8f5c75ae84)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_db9bbb8f5c75ae84)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_db9bbb8f5c75ae84)]
    #[bench::zero_run(args = (7usize), setup = setup_native_db9bbb8f5c75ae84)]
    #[bench::space_run(args = (8usize), setup = setup_native_db9bbb8f5c75ae84)]
    #[bench::newline_run(args = (9usize), setup = setup_native_db9bbb8f5c75ae84)]
    #[bench::alternating(args = (10usize), setup = setup_native_db9bbb8f5c75ae84)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_db9bbb8f5c75ae84)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_db9bbb8f5c75ae84)]
    fn native_db9bbb8f5c75ae84(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_db9bbb8f5c75ae84"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_db9bbb8f5c75ae84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DB9BBB8F5C75AE84,
        GROUP_NAME,
        "count_rust_https_w_d_db9bbb8f5c75ae84"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_db9bbb8f5c75ae84)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_db9bbb8f5c75ae84)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_db9bbb8f5c75ae84)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_db9bbb8f5c75ae84)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_db9bbb8f5c75ae84)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_db9bbb8f5c75ae84)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_db9bbb8f5c75ae84)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_db9bbb8f5c75ae84)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_db9bbb8f5c75ae84)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_db9bbb8f5c75ae84)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_db9bbb8f5c75ae84)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_db9bbb8f5c75ae84)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_db9bbb8f5c75ae84)]
    fn reference_db9bbb8f5c75ae84(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_db9bbb8f5c75ae84"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f1f480cf60a52d85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F1F480CF60A52D85,
        GROUP_NAME,
        "count_rust_https_f1f480cf60a52d85"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f1f480cf60a52d85)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f1f480cf60a52d85)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f1f480cf60a52d85)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f1f480cf60a52d85)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f1f480cf60a52d85)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f1f480cf60a52d85)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f1f480cf60a52d85)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f1f480cf60a52d85)]
    #[bench::space_run(args = (8usize), setup = setup_native_f1f480cf60a52d85)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f1f480cf60a52d85)]
    #[bench::alternating(args = (10usize), setup = setup_native_f1f480cf60a52d85)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f1f480cf60a52d85)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f1f480cf60a52d85)]
    fn native_f1f480cf60a52d85(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f1f480cf60a52d85"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f1f480cf60a52d85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F1F480CF60A52D85,
        GROUP_NAME,
        "count_rust_https_f1f480cf60a52d85"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f1f480cf60a52d85)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f1f480cf60a52d85)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f1f480cf60a52d85)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f1f480cf60a52d85)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f1f480cf60a52d85)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f1f480cf60a52d85)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f1f480cf60a52d85)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f1f480cf60a52d85)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f1f480cf60a52d85)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f1f480cf60a52d85)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f1f480cf60a52d85)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f1f480cf60a52d85)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f1f480cf60a52d85)]
    fn reference_f1f480cf60a52d85(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f1f480cf60a52d85"
        );
        std::hint::black_box(result)
    }
    fn setup_native_03f5783d7fd493e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_03F5783D7FD493E9,
        GROUP_NAME,
        "count_rust_s_codewhale_tool_call_03f5783d7fd493e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_03f5783d7fd493e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_03f5783d7fd493e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_03f5783d7fd493e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_03f5783d7fd493e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_03f5783d7fd493e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_03f5783d7fd493e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_03f5783d7fd493e9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_03f5783d7fd493e9)]
    #[bench::space_run(args = (8usize), setup = setup_native_03f5783d7fd493e9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_03f5783d7fd493e9)]
    #[bench::alternating(args = (10usize), setup = setup_native_03f5783d7fd493e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_03f5783d7fd493e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_03f5783d7fd493e9)]
    fn native_03f5783d7fd493e9(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_03f5783d7fd493e9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_03f5783d7fd493e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_03F5783D7FD493E9,
        GROUP_NAME,
        "count_rust_s_codewhale_tool_call_03f5783d7fd493e9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_03f5783d7fd493e9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_03f5783d7fd493e9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_03f5783d7fd493e9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_03f5783d7fd493e9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_03f5783d7fd493e9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_03f5783d7fd493e9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_03f5783d7fd493e9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_03f5783d7fd493e9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_03f5783d7fd493e9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_03f5783d7fd493e9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_03f5783d7fd493e9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_03f5783d7fd493e9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_03f5783d7fd493e9)]
    fn reference_03f5783d7fd493e9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_03f5783d7fd493e9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_086ac8e2d073ad65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_086AC8E2D073AD65,
        GROUP_NAME,
        "count_rust_is_script_script_086ac8e2d073ad65"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_086ac8e2d073ad65)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_086ac8e2d073ad65)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_086ac8e2d073ad65)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_086ac8e2d073ad65)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_086ac8e2d073ad65)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_086ac8e2d073ad65)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_086ac8e2d073ad65)]
    #[bench::zero_run(args = (7usize), setup = setup_native_086ac8e2d073ad65)]
    #[bench::space_run(args = (8usize), setup = setup_native_086ac8e2d073ad65)]
    #[bench::newline_run(args = (9usize), setup = setup_native_086ac8e2d073ad65)]
    #[bench::alternating(args = (10usize), setup = setup_native_086ac8e2d073ad65)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_086ac8e2d073ad65)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_086ac8e2d073ad65)]
    fn native_086ac8e2d073ad65(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_086ac8e2d073ad65"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_086ac8e2d073ad65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_086AC8E2D073AD65,
        GROUP_NAME,
        "count_rust_is_script_script_086ac8e2d073ad65"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_086ac8e2d073ad65)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_086ac8e2d073ad65)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_086ac8e2d073ad65)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_086ac8e2d073ad65)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_086ac8e2d073ad65)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_086ac8e2d073ad65)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_086ac8e2d073ad65)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_086ac8e2d073ad65)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_086ac8e2d073ad65)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_086ac8e2d073ad65)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_086ac8e2d073ad65)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_086ac8e2d073ad65)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_086ac8e2d073ad65)]
    fn reference_086ac8e2d073ad65(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_086ac8e2d073ad65"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e34cb56a64d2cdaf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E34CB56A64D2CDAF,
        GROUP_NAME,
        "count_rust_is_style_style_e34cb56a64d2cdaf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e34cb56a64d2cdaf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e34cb56a64d2cdaf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e34cb56a64d2cdaf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e34cb56a64d2cdaf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e34cb56a64d2cdaf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e34cb56a64d2cdaf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e34cb56a64d2cdaf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e34cb56a64d2cdaf)]
    #[bench::space_run(args = (8usize), setup = setup_native_e34cb56a64d2cdaf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e34cb56a64d2cdaf)]
    #[bench::alternating(args = (10usize), setup = setup_native_e34cb56a64d2cdaf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e34cb56a64d2cdaf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e34cb56a64d2cdaf)]
    fn native_e34cb56a64d2cdaf(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e34cb56a64d2cdaf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e34cb56a64d2cdaf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E34CB56A64D2CDAF,
        GROUP_NAME,
        "count_rust_is_style_style_e34cb56a64d2cdaf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e34cb56a64d2cdaf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e34cb56a64d2cdaf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e34cb56a64d2cdaf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e34cb56a64d2cdaf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e34cb56a64d2cdaf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e34cb56a64d2cdaf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e34cb56a64d2cdaf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e34cb56a64d2cdaf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e34cb56a64d2cdaf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e34cb56a64d2cdaf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e34cb56a64d2cdaf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e34cb56a64d2cdaf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e34cb56a64d2cdaf)]
    fn reference_e34cb56a64d2cdaf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e34cb56a64d2cdaf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f9a1df38ed4756cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F9A1DF38ED4756CD,
        GROUP_NAME,
        "count_rust_ya29_0_9a_za_f9a1df38ed4756cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f9a1df38ed4756cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f9a1df38ed4756cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f9a1df38ed4756cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f9a1df38ed4756cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f9a1df38ed4756cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f9a1df38ed4756cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f9a1df38ed4756cd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f9a1df38ed4756cd)]
    #[bench::space_run(args = (8usize), setup = setup_native_f9a1df38ed4756cd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f9a1df38ed4756cd)]
    #[bench::alternating(args = (10usize), setup = setup_native_f9a1df38ed4756cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f9a1df38ed4756cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f9a1df38ed4756cd)]
    fn native_f9a1df38ed4756cd(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f9a1df38ed4756cd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f9a1df38ed4756cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F9A1DF38ED4756CD,
        GROUP_NAME,
        "count_rust_ya29_0_9a_za_f9a1df38ed4756cd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f9a1df38ed4756cd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f9a1df38ed4756cd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f9a1df38ed4756cd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f9a1df38ed4756cd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f9a1df38ed4756cd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f9a1df38ed4756cd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f9a1df38ed4756cd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f9a1df38ed4756cd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f9a1df38ed4756cd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f9a1df38ed4756cd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f9a1df38ed4756cd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f9a1df38ed4756cd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f9a1df38ed4756cd)]
    fn reference_f9a1df38ed4756cd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f9a1df38ed4756cd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_755fd202e2b44d40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_755FD202E2B44D40,
        GROUP_NAME,
        "count_rust_i_a_za_z_755fd202e2b44d40"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_755fd202e2b44d40)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_755fd202e2b44d40)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_755fd202e2b44d40)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_755fd202e2b44d40)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_755fd202e2b44d40)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_755fd202e2b44d40)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_755fd202e2b44d40)]
    #[bench::zero_run(args = (7usize), setup = setup_native_755fd202e2b44d40)]
    #[bench::space_run(args = (8usize), setup = setup_native_755fd202e2b44d40)]
    #[bench::newline_run(args = (9usize), setup = setup_native_755fd202e2b44d40)]
    #[bench::alternating(args = (10usize), setup = setup_native_755fd202e2b44d40)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_755fd202e2b44d40)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_755fd202e2b44d40)]
    fn native_755fd202e2b44d40(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_755fd202e2b44d40"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_755fd202e2b44d40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_755FD202E2B44D40,
        GROUP_NAME,
        "count_rust_i_a_za_z_755fd202e2b44d40"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_755fd202e2b44d40)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_755fd202e2b44d40)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_755fd202e2b44d40)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_755fd202e2b44d40)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_755fd202e2b44d40)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_755fd202e2b44d40)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_755fd202e2b44d40)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_755fd202e2b44d40)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_755fd202e2b44d40)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_755fd202e2b44d40)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_755fd202e2b44d40)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_755fd202e2b44d40)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_755fd202e2b44d40)]
    fn reference_755fd202e2b44d40(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_755fd202e2b44d40"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0e017fc36b555322(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0E017FC36B555322,
        GROUP_NAME,
        "count_rust_https_biomejs_dev_schemas_0e017fc36b555322"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0e017fc36b555322)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0e017fc36b555322)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0e017fc36b555322)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0e017fc36b555322)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0e017fc36b555322)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0e017fc36b555322)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0e017fc36b555322)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0e017fc36b555322)]
    #[bench::space_run(args = (8usize), setup = setup_native_0e017fc36b555322)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0e017fc36b555322)]
    #[bench::alternating(args = (10usize), setup = setup_native_0e017fc36b555322)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0e017fc36b555322)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0e017fc36b555322)]
    fn native_0e017fc36b555322(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0e017fc36b555322"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0e017fc36b555322(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0E017FC36B555322,
        GROUP_NAME,
        "count_rust_https_biomejs_dev_schemas_0e017fc36b555322"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0e017fc36b555322)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0e017fc36b555322)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0e017fc36b555322)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0e017fc36b555322)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0e017fc36b555322)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0e017fc36b555322)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0e017fc36b555322)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0e017fc36b555322)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0e017fc36b555322)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0e017fc36b555322)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0e017fc36b555322)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0e017fc36b555322)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0e017fc36b555322)]
    fn reference_0e017fc36b555322(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0e017fc36b555322"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3fa953f891597c19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3FA953F891597C19,
        GROUP_NAME,
        "count_rust_logs_alias_a_za_3fa953f891597c19"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3fa953f891597c19)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3fa953f891597c19)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3fa953f891597c19)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3fa953f891597c19)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3fa953f891597c19)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3fa953f891597c19)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3fa953f891597c19)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3fa953f891597c19)]
    #[bench::space_run(args = (8usize), setup = setup_native_3fa953f891597c19)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3fa953f891597c19)]
    #[bench::alternating(args = (10usize), setup = setup_native_3fa953f891597c19)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3fa953f891597c19)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3fa953f891597c19)]
    fn native_3fa953f891597c19(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3fa953f891597c19"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3fa953f891597c19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3FA953F891597C19,
        GROUP_NAME,
        "count_rust_logs_alias_a_za_3fa953f891597c19"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3fa953f891597c19)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3fa953f891597c19)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3fa953f891597c19)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3fa953f891597c19)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3fa953f891597c19)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3fa953f891597c19)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3fa953f891597c19)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3fa953f891597c19)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3fa953f891597c19)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3fa953f891597c19)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3fa953f891597c19)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3fa953f891597c19)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3fa953f891597c19)]
    fn reference_3fa953f891597c19(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3fa953f891597c19"
        );
        std::hint::black_box(result)
    }
    fn setup_native_615220a761cc60b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_615220A761CC60B2,
        GROUP_NAME,
        "count_rust_logs_alias_a_za_615220a761cc60b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_615220a761cc60b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_615220a761cc60b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_615220a761cc60b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_615220a761cc60b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_615220a761cc60b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_615220a761cc60b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_615220a761cc60b2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_615220a761cc60b2)]
    #[bench::space_run(args = (8usize), setup = setup_native_615220a761cc60b2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_615220a761cc60b2)]
    #[bench::alternating(args = (10usize), setup = setup_native_615220a761cc60b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_615220a761cc60b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_615220a761cc60b2)]
    fn native_615220a761cc60b2(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_615220a761cc60b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_615220a761cc60b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_615220A761CC60B2,
        GROUP_NAME,
        "count_rust_logs_alias_a_za_615220a761cc60b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_615220a761cc60b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_615220a761cc60b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_615220a761cc60b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_615220a761cc60b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_615220a761cc60b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_615220a761cc60b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_615220a761cc60b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_615220a761cc60b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_615220a761cc60b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_615220a761cc60b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_615220a761cc60b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_615220a761cc60b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_615220a761cc60b2)]
    fn reference_615220a761cc60b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_615220a761cc60b2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8af4f6a8693b6d63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8AF4F6A8693B6D63,
        GROUP_NAME,
        "count_rust_logs_alias_a_za_8af4f6a8693b6d63"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8af4f6a8693b6d63)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8af4f6a8693b6d63)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8af4f6a8693b6d63)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8af4f6a8693b6d63)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8af4f6a8693b6d63)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8af4f6a8693b6d63)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8af4f6a8693b6d63)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8af4f6a8693b6d63)]
    #[bench::space_run(args = (8usize), setup = setup_native_8af4f6a8693b6d63)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8af4f6a8693b6d63)]
    #[bench::alternating(args = (10usize), setup = setup_native_8af4f6a8693b6d63)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8af4f6a8693b6d63)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8af4f6a8693b6d63)]
    fn native_8af4f6a8693b6d63(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8af4f6a8693b6d63"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8af4f6a8693b6d63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8AF4F6A8693B6D63,
        GROUP_NAME,
        "count_rust_logs_alias_a_za_8af4f6a8693b6d63"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8af4f6a8693b6d63)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8af4f6a8693b6d63)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8af4f6a8693b6d63)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8af4f6a8693b6d63)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8af4f6a8693b6d63)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8af4f6a8693b6d63)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8af4f6a8693b6d63)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8af4f6a8693b6d63)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8af4f6a8693b6d63)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8af4f6a8693b6d63)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8af4f6a8693b6d63)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8af4f6a8693b6d63)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8af4f6a8693b6d63)]
    fn reference_8af4f6a8693b6d63(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8af4f6a8693b6d63"
        );
        std::hint::black_box(result)
    }
    fn setup_native_add764a07b564143(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ADD764A07B564143,
        GROUP_NAME,
        "count_rust_logs_alias_a_za_add764a07b564143"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_add764a07b564143)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_add764a07b564143)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_add764a07b564143)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_add764a07b564143)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_add764a07b564143)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_add764a07b564143)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_add764a07b564143)]
    #[bench::zero_run(args = (7usize), setup = setup_native_add764a07b564143)]
    #[bench::space_run(args = (8usize), setup = setup_native_add764a07b564143)]
    #[bench::newline_run(args = (9usize), setup = setup_native_add764a07b564143)]
    #[bench::alternating(args = (10usize), setup = setup_native_add764a07b564143)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_add764a07b564143)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_add764a07b564143)]
    fn native_add764a07b564143(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_add764a07b564143"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_add764a07b564143(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ADD764A07B564143,
        GROUP_NAME,
        "count_rust_logs_alias_a_za_add764a07b564143"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_add764a07b564143)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_add764a07b564143)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_add764a07b564143)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_add764a07b564143)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_add764a07b564143)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_add764a07b564143)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_add764a07b564143)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_add764a07b564143)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_add764a07b564143)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_add764a07b564143)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_add764a07b564143)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_add764a07b564143)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_add764a07b564143)]
    fn reference_add764a07b564143(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_add764a07b564143"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b749fa8c30caa6a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B749FA8C30CAA6A2,
        GROUP_NAME,
        "count_rust_case_when_logs_alias_b749fa8c30caa6a2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b749fa8c30caa6a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b749fa8c30caa6a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b749fa8c30caa6a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b749fa8c30caa6a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b749fa8c30caa6a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b749fa8c30caa6a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b749fa8c30caa6a2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b749fa8c30caa6a2)]
    #[bench::space_run(args = (8usize), setup = setup_native_b749fa8c30caa6a2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b749fa8c30caa6a2)]
    #[bench::alternating(args = (10usize), setup = setup_native_b749fa8c30caa6a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b749fa8c30caa6a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b749fa8c30caa6a2)]
    fn native_b749fa8c30caa6a2(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b749fa8c30caa6a2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b749fa8c30caa6a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B749FA8C30CAA6A2,
        GROUP_NAME,
        "count_rust_case_when_logs_alias_b749fa8c30caa6a2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b749fa8c30caa6a2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b749fa8c30caa6a2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b749fa8c30caa6a2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b749fa8c30caa6a2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b749fa8c30caa6a2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b749fa8c30caa6a2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b749fa8c30caa6a2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b749fa8c30caa6a2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b749fa8c30caa6a2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b749fa8c30caa6a2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b749fa8c30caa6a2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b749fa8c30caa6a2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b749fa8c30caa6a2)]
    fn reference_b749fa8c30caa6a2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b749fa8c30caa6a2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ab072e4898d2e84b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AB072E4898D2E84B,
        GROUP_NAME,
        "count_rust_pnpm_ab072e4898d2e84b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ab072e4898d2e84b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ab072e4898d2e84b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ab072e4898d2e84b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ab072e4898d2e84b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ab072e4898d2e84b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ab072e4898d2e84b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ab072e4898d2e84b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ab072e4898d2e84b)]
    #[bench::space_run(args = (8usize), setup = setup_native_ab072e4898d2e84b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ab072e4898d2e84b)]
    #[bench::alternating(args = (10usize), setup = setup_native_ab072e4898d2e84b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ab072e4898d2e84b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ab072e4898d2e84b)]
    fn native_ab072e4898d2e84b(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ab072e4898d2e84b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ab072e4898d2e84b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AB072E4898D2E84B,
        GROUP_NAME,
        "count_rust_pnpm_ab072e4898d2e84b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ab072e4898d2e84b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ab072e4898d2e84b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ab072e4898d2e84b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ab072e4898d2e84b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ab072e4898d2e84b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ab072e4898d2e84b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ab072e4898d2e84b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ab072e4898d2e84b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ab072e4898d2e84b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ab072e4898d2e84b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ab072e4898d2e84b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ab072e4898d2e84b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ab072e4898d2e84b)]
    fn reference_ab072e4898d2e84b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ab072e4898d2e84b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_94740652f876f3a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_94740652F876F3A4,
        GROUP_NAME,
        "count_rust_cite_94740652f876f3a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_94740652f876f3a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_94740652f876f3a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_94740652f876f3a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_94740652f876f3a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_94740652f876f3a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_94740652f876f3a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_94740652f876f3a4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_94740652f876f3a4)]
    #[bench::space_run(args = (8usize), setup = setup_native_94740652f876f3a4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_94740652f876f3a4)]
    #[bench::alternating(args = (10usize), setup = setup_native_94740652f876f3a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_94740652f876f3a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_94740652f876f3a4)]
    fn native_94740652f876f3a4(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_94740652f876f3a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_94740652f876f3a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_94740652F876F3A4,
        GROUP_NAME,
        "count_rust_cite_94740652f876f3a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_94740652f876f3a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_94740652f876f3a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_94740652f876f3a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_94740652f876f3a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_94740652f876f3a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_94740652f876f3a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_94740652f876f3a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_94740652f876f3a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_94740652f876f3a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_94740652f876f3a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_94740652f876f3a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_94740652f876f3a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_94740652f876f3a4)]
    fn reference_94740652f876f3a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_94740652f876f3a4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_465ec7fd015231f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_465EC7FD015231F7,
        GROUP_NAME,
        "count_rust_t_f_v_r_465ec7fd015231f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_465ec7fd015231f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_465ec7fd015231f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_465ec7fd015231f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_465ec7fd015231f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_465ec7fd015231f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_465ec7fd015231f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_465ec7fd015231f7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_465ec7fd015231f7)]
    #[bench::space_run(args = (8usize), setup = setup_native_465ec7fd015231f7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_465ec7fd015231f7)]
    #[bench::alternating(args = (10usize), setup = setup_native_465ec7fd015231f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_465ec7fd015231f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_465ec7fd015231f7)]
    fn native_465ec7fd015231f7(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_465ec7fd015231f7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_465ec7fd015231f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_465EC7FD015231F7,
        GROUP_NAME,
        "count_rust_t_f_v_r_465ec7fd015231f7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_465ec7fd015231f7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_465ec7fd015231f7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_465ec7fd015231f7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_465ec7fd015231f7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_465ec7fd015231f7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_465ec7fd015231f7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_465ec7fd015231f7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_465ec7fd015231f7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_465ec7fd015231f7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_465ec7fd015231f7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_465ec7fd015231f7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_465ec7fd015231f7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_465ec7fd015231f7)]
    fn reference_465ec7fd015231f7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_465ec7fd015231f7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7f15e7b60f21a930(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7F15E7B60F21A930,
        GROUP_NAME,
        "count_rust_u_2500_u_257f_7f15e7b60f21a930"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7f15e7b60f21a930)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7f15e7b60f21a930)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7f15e7b60f21a930)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7f15e7b60f21a930)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7f15e7b60f21a930)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7f15e7b60f21a930)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7f15e7b60f21a930)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7f15e7b60f21a930)]
    #[bench::space_run(args = (8usize), setup = setup_native_7f15e7b60f21a930)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7f15e7b60f21a930)]
    #[bench::alternating(args = (10usize), setup = setup_native_7f15e7b60f21a930)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7f15e7b60f21a930)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7f15e7b60f21a930)]
    fn native_7f15e7b60f21a930(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7f15e7b60f21a930"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7f15e7b60f21a930(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7F15E7B60F21A930,
        GROUP_NAME,
        "count_rust_u_2500_u_257f_7f15e7b60f21a930"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7f15e7b60f21a930)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7f15e7b60f21a930)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7f15e7b60f21a930)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7f15e7b60f21a930)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7f15e7b60f21a930)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7f15e7b60f21a930)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7f15e7b60f21a930)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7f15e7b60f21a930)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7f15e7b60f21a930)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7f15e7b60f21a930)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7f15e7b60f21a930)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7f15e7b60f21a930)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7f15e7b60f21a930)]
    fn reference_7f15e7b60f21a930(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7f15e7b60f21a930"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b239b5569cd8cd7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_B239B5569CD8CD7D, GROUP_NAME, "count_rust_n_s_b239b5569cd8cd7d")]
    #[bench::empty(args = (0usize), setup = setup_native_b239b5569cd8cd7d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b239b5569cd8cd7d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b239b5569cd8cd7d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b239b5569cd8cd7d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b239b5569cd8cd7d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b239b5569cd8cd7d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b239b5569cd8cd7d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b239b5569cd8cd7d)]
    #[bench::space_run(args = (8usize), setup = setup_native_b239b5569cd8cd7d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b239b5569cd8cd7d)]
    #[bench::alternating(args = (10usize), setup = setup_native_b239b5569cd8cd7d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b239b5569cd8cd7d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b239b5569cd8cd7d)]
    fn native_b239b5569cd8cd7d(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b239b5569cd8cd7d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b239b5569cd8cd7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B239B5569CD8CD7D,
        GROUP_NAME,
        "count_rust_n_s_b239b5569cd8cd7d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b239b5569cd8cd7d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b239b5569cd8cd7d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b239b5569cd8cd7d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b239b5569cd8cd7d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b239b5569cd8cd7d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b239b5569cd8cd7d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b239b5569cd8cd7d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b239b5569cd8cd7d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b239b5569cd8cd7d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b239b5569cd8cd7d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b239b5569cd8cd7d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b239b5569cd8cd7d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b239b5569cd8cd7d)]
    fn reference_b239b5569cd8cd7d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b239b5569cd8cd7d"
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
                criterion::BenchmarkId::new(NATIVE_E781EA2973007379.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e781ea2973007379(regime);
                    bencher.iter(|| native_e781ea2973007379(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E781EA2973007379.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e781ea2973007379(regime);
                    bencher.iter(|| reference_e781ea2973007379(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2B6E92385D4C145D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2b6e92385d4c145d(regime);
                    bencher.iter(|| native_2b6e92385d4c145d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2B6E92385D4C145D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2b6e92385d4c145d(regime);
                    bencher.iter(|| reference_2b6e92385d4c145d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6B5DFDCAA7B7FDC8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6b5dfdcaa7b7fdc8(regime);
                    bencher.iter(|| native_6b5dfdcaa7b7fdc8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6B5DFDCAA7B7FDC8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6b5dfdcaa7b7fdc8(regime);
                    bencher.iter(|| reference_6b5dfdcaa7b7fdc8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6BD5667CE683609F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6bd5667ce683609f(regime);
                    bencher.iter(|| native_6bd5667ce683609f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6BD5667CE683609F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6bd5667ce683609f(regime);
                    bencher.iter(|| reference_6bd5667ce683609f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DFF8DEF89F178BB4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dff8def89f178bb4(regime);
                    bencher.iter(|| native_dff8def89f178bb4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DFF8DEF89F178BB4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dff8def89f178bb4(regime);
                    bencher.iter(|| reference_dff8def89f178bb4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1CAD20C9144661D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1cad20c9144661d4(regime);
                    bencher.iter(|| native_1cad20c9144661d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1CAD20C9144661D4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1cad20c9144661d4(regime);
                    bencher.iter(|| reference_1cad20c9144661d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AF21B4A00FFE7319.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_af21b4a00ffe7319(regime);
                    bencher.iter(|| native_af21b4a00ffe7319(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF21B4A00FFE7319.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af21b4a00ffe7319(regime);
                    bencher.iter(|| reference_af21b4a00ffe7319(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BC5F658E099F7BF9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bc5f658e099f7bf9(regime);
                    bencher.iter(|| native_bc5f658e099f7bf9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BC5F658E099F7BF9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bc5f658e099f7bf9(regime);
                    bencher.iter(|| reference_bc5f658e099f7bf9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CC0C9497B05B1311.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cc0c9497b05b1311(regime);
                    bencher.iter(|| native_cc0c9497b05b1311(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC0C9497B05B1311.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc0c9497b05b1311(regime);
                    bencher.iter(|| reference_cc0c9497b05b1311(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DB9BBB8F5C75AE84.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_db9bbb8f5c75ae84(regime);
                    bencher.iter(|| native_db9bbb8f5c75ae84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DB9BBB8F5C75AE84.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_db9bbb8f5c75ae84(regime);
                    bencher.iter(|| reference_db9bbb8f5c75ae84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F1F480CF60A52D85.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f1f480cf60a52d85(regime);
                    bencher.iter(|| native_f1f480cf60a52d85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F1F480CF60A52D85.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f1f480cf60a52d85(regime);
                    bencher.iter(|| reference_f1f480cf60a52d85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_03F5783D7FD493E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_03f5783d7fd493e9(regime);
                    bencher.iter(|| native_03f5783d7fd493e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_03F5783D7FD493E9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_03f5783d7fd493e9(regime);
                    bencher.iter(|| reference_03f5783d7fd493e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_086AC8E2D073AD65.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_086ac8e2d073ad65(regime);
                    bencher.iter(|| native_086ac8e2d073ad65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_086AC8E2D073AD65.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_086ac8e2d073ad65(regime);
                    bencher.iter(|| reference_086ac8e2d073ad65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E34CB56A64D2CDAF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e34cb56a64d2cdaf(regime);
                    bencher.iter(|| native_e34cb56a64d2cdaf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E34CB56A64D2CDAF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e34cb56a64d2cdaf(regime);
                    bencher.iter(|| reference_e34cb56a64d2cdaf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F9A1DF38ED4756CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f9a1df38ed4756cd(regime);
                    bencher.iter(|| native_f9a1df38ed4756cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F9A1DF38ED4756CD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f9a1df38ed4756cd(regime);
                    bencher.iter(|| reference_f9a1df38ed4756cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_755FD202E2B44D40.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_755fd202e2b44d40(regime);
                    bencher.iter(|| native_755fd202e2b44d40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_755FD202E2B44D40.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_755fd202e2b44d40(regime);
                    bencher.iter(|| reference_755fd202e2b44d40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0E017FC36B555322.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0e017fc36b555322(regime);
                    bencher.iter(|| native_0e017fc36b555322(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0E017FC36B555322.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0e017fc36b555322(regime);
                    bencher.iter(|| reference_0e017fc36b555322(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3FA953F891597C19.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3fa953f891597c19(regime);
                    bencher.iter(|| native_3fa953f891597c19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3FA953F891597C19.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3fa953f891597c19(regime);
                    bencher.iter(|| reference_3fa953f891597c19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_615220A761CC60B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_615220a761cc60b2(regime);
                    bencher.iter(|| native_615220a761cc60b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_615220A761CC60B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_615220a761cc60b2(regime);
                    bencher.iter(|| reference_615220a761cc60b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8AF4F6A8693B6D63.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8af4f6a8693b6d63(regime);
                    bencher.iter(|| native_8af4f6a8693b6d63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8AF4F6A8693B6D63.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8af4f6a8693b6d63(regime);
                    bencher.iter(|| reference_8af4f6a8693b6d63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ADD764A07B564143.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_add764a07b564143(regime);
                    bencher.iter(|| native_add764a07b564143(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ADD764A07B564143.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_add764a07b564143(regime);
                    bencher.iter(|| reference_add764a07b564143(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B749FA8C30CAA6A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b749fa8c30caa6a2(regime);
                    bencher.iter(|| native_b749fa8c30caa6a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B749FA8C30CAA6A2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b749fa8c30caa6a2(regime);
                    bencher.iter(|| reference_b749fa8c30caa6a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AB072E4898D2E84B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ab072e4898d2e84b(regime);
                    bencher.iter(|| native_ab072e4898d2e84b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AB072E4898D2E84B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ab072e4898d2e84b(regime);
                    bencher.iter(|| reference_ab072e4898d2e84b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_94740652F876F3A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_94740652f876f3a4(regime);
                    bencher.iter(|| native_94740652f876f3a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_94740652F876F3A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_94740652f876f3a4(regime);
                    bencher.iter(|| reference_94740652f876f3a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_465EC7FD015231F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_465ec7fd015231f7(regime);
                    bencher.iter(|| native_465ec7fd015231f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_465EC7FD015231F7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_465ec7fd015231f7(regime);
                    bencher.iter(|| reference_465ec7fd015231f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7F15E7B60F21A930.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7f15e7b60f21a930(regime);
                    bencher.iter(|| native_7f15e7b60f21a930(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7F15E7B60F21A930.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7f15e7b60f21a930(regime);
                    bencher.iter(|| reference_7f15e7b60f21a930(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B239B5569CD8CD7D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b239b5569cd8cd7d(regime);
                    bencher.iter(|| native_b239b5569cd8cd7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B239B5569CD8CD7D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b239b5569cd8cd7d(regime);
                    bencher.iter(|| reference_b239b5569cd8cd7d(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_E781EA2973007379 , REFERENCE_E781EA2973007379 , NATIVE_2B6E92385D4C145D , REFERENCE_2B6E92385D4C145D , NATIVE_6B5DFDCAA7B7FDC8 , REFERENCE_6B5DFDCAA7B7FDC8 , NATIVE_6BD5667CE683609F , REFERENCE_6BD5667CE683609F , NATIVE_DFF8DEF89F178BB4 , REFERENCE_DFF8DEF89F178BB4 , NATIVE_1CAD20C9144661D4 , REFERENCE_1CAD20C9144661D4 , NATIVE_AF21B4A00FFE7319 , REFERENCE_AF21B4A00FFE7319 , NATIVE_BC5F658E099F7BF9 , REFERENCE_BC5F658E099F7BF9 , NATIVE_CC0C9497B05B1311 , REFERENCE_CC0C9497B05B1311 , NATIVE_DB9BBB8F5C75AE84 , REFERENCE_DB9BBB8F5C75AE84 , NATIVE_F1F480CF60A52D85 , REFERENCE_F1F480CF60A52D85 , NATIVE_03F5783D7FD493E9 , REFERENCE_03F5783D7FD493E9 , NATIVE_086AC8E2D073AD65 , REFERENCE_086AC8E2D073AD65 , NATIVE_E34CB56A64D2CDAF , REFERENCE_E34CB56A64D2CDAF , NATIVE_F9A1DF38ED4756CD , REFERENCE_F9A1DF38ED4756CD , NATIVE_755FD202E2B44D40 , REFERENCE_755FD202E2B44D40 , NATIVE_0E017FC36B555322 , REFERENCE_0E017FC36B555322 , NATIVE_3FA953F891597C19 , REFERENCE_3FA953F891597C19 , NATIVE_615220A761CC60B2 , REFERENCE_615220A761CC60B2 , NATIVE_8AF4F6A8693B6D63 , REFERENCE_8AF4F6A8693B6D63 , NATIVE_ADD764A07B564143 , REFERENCE_ADD764A07B564143 , NATIVE_B749FA8C30CAA6A2 , REFERENCE_B749FA8C30CAA6A2 , NATIVE_AB072E4898D2E84B , REFERENCE_AB072E4898D2E84B , NATIVE_94740652F876F3A4 , REFERENCE_94740652F876F3A4 , NATIVE_465EC7FD015231F7 , REFERENCE_465EC7FD015231F7 , NATIVE_7F15E7B60F21A930 , REFERENCE_7F15E7B60F21A930 , NATIVE_B239B5569CD8CD7D , REFERENCE_B239B5569CD8CD7D] , } , } ,);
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
