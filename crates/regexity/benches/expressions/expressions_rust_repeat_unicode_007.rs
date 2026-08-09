//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_repeat_unicode_007";
regexity::regex!(Native0, "<[^>]+>", dialect = Rust);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native1, "gzip_static\\s+on", dialect = Rust);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native2, "http://127\\.0\\.0\\.1:\\d+/v1", dialect = Rust);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "(?is)<[^>]+>", dialect = Rust);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "setenv\\s+PATH\\s+([^#\\n]+)", dialect = Rust);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "\"start_time\": \\d+\\.\\d+", dialect = Rust);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "\\(\\d+:\\d+:\\d+\\)", dialect = Rust);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "(?s)<script\\s+id=\"runtara-runtime-config\"[^>]*>(.*?)</script>",
    dialect = Rust
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, "<param\\s+name\\s*=", dialect = Rust);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "error_log\\s+off\\s*;", dialect = Rust);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Native10, "<base\\s+href=\"[^\"]*\"\\s*/?>", dialect = Rust);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "(?s)<invoke\\s+name\\s*=\\s*\"([^\"]+)\"[^>]*>(.*?)</invoke>",
    dialect = Rust
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "set\\s+path\\s*=\\s*\\((.*?)\\)", dialect = Rust);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "<iframe[^>]+src=\\\\?[\"']([^\"'\\\\]+)\\\\?[\"']",
    dialect = Rust
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Native14, "\\n#{1,6}\\s", dialect = Rust);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Native15, "\\[.*?[^\\\\]\\]", dialect = Rust);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, "(?s)```.*?```", dialect = Rust);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Native17, "(?is)<!--.*?-->", dialect = Rust);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Native18, "```[\\s\\S]*?```", dialect = Rust);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Native19, "(?s)/\\*.*?\\*/", dialect = Rust);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Native20, "<%\\-\\s*([A-Z][A-Z0-9_]*)\\s*%>", dialect = Rust);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Native21,
    "Peak RSS:\\s*([\\d.]+\\s*[A-Z]+),\\s*Peak Commit:\\s*([\\d.]+\\s*[A-Z]+),\\s*Page Faults:\\s*([\\d.]+)",
    dialect = Rust
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Native22, "__webpack_require__\\s*(!?\\.)", dialect = Rust);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Native23, "Job ID:\\s*([^\\n]+)", dialect = Rust);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Native24, "Item ID:\\s*([^\\n]+)", dialect = Rust);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Native25,
    "(?s)\\[TOOL_CALL\\]\\s*(.*?)\\s*\\[/TOOL_CALL\\]",
    dialect = Rust
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Native26, "::(?s:.*)", dialect = Rust);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Native27, "ban.*", dialect = Rust);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Native28, "app.*", dialect = Rust);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Native29,
    "url\\(\\s*['\\\"]?([^)'\\\"]+)['\\\"]?\\s*\\)",
    dialect = Rust
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Native30, "-\\*-.*mode:([^;]+?);.*-\\*-", dialect = Rust);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Native31,
    "/[^)\\n]*/skills/\\.system/([^/\\n]+)/SKILL\\.md",
    dialect = Rust
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 14407usize,
        id: "6036712be4281d32",
        pattern: "<[^>]+>",
        engine: "Rust regex",
        url: "https://github.com/coohu/DeepSeek-TUI/blob/c7ed05a07ca2d78bcc13593e84cc2392db0e8038/crates/tui/src/tools/fetch_url.rs#L41",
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
        index: 14890usize,
        id: "a6dd8d8a8a70034f",
        pattern: "gzip_static\\s+on",
        engine: "Rust regex",
        url: "https://github.com/nitra/7n-rules/blob/40af57694a1eba7dde1dd324e48cebd4a0aade45/crates/rules-core/src/concerns/nginx_default_tpl_template.rs#L158",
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
        index: 14314usize,
        id: "cec6799300bc35e3",
        pattern: "http://127\\.0\\.0\\.1:\\d+/v1",
        engine: "Rust regex",
        url: "https://github.com/Dicklesworthstone/pi_agent_rust/blob/b7b5988b3a4ee83cb2baae24c6a44fb182c68e58/src/bin/pi_legacy_capture.rs#L1622",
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
        index: 14568usize,
        id: "fa43fe8ad415c090",
        pattern: "(?is)<[^>]+>",
        engine: "Rust regex",
        url: "https://github.com/alexncode/CYOA-Manager/blob/627ec29e5ebed41723adcc87cc986ed61a4205c9/src-tauri/src/commands.rs#L4293",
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
        index: 14751usize,
        id: "ad5546be0e31180e",
        pattern: "setenv\\s+PATH\\s+([^#\\n]+)",
        engine: "Rust regex",
        url: "https://github.com/jwliles/pathmaster/blob/7d3e2bafe27594b603888194a2da580a30c371d7/src/utils/shell/handlers/tcsh.rs#L32",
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
        index: 288usize,
        id: "ba43f3080b75d977",
        pattern: "\"start_time\": \\d+\\.\\d+",
        engine: "Rust regex",
        url: "https://github.com/oxc-project/oxc/blob/d5d3c76cf6ba69c197c3030aa7a18d5bf9f4066c/apps/oxlint/src/tester.rs#L131",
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
        index: 14443usize,
        id: "d4bb447cab382611",
        pattern: "\\(\\d+:\\d+:\\d+\\)",
        engine: "Rust regex",
        url: "https://github.com/aaronmallen/doing/blob/0d21357969268714c6db18d5b22879a885dabdc6/tests/integration/behavior/template/when_multiple_placeholders_combine.rs#L120",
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
        index: 14813usize,
        id: "a09997b8a99f1d20",
        pattern: "(?s)<script\\s+id=\"runtara-runtime-config\"[^>]*>(.*?)</script>",
        engine: "Rust regex",
        url: "https://github.com/runtarahq/runtara/blob/45680867bb7cd636bbd16691222d27aff7d3e082/crates/runtara-server/src/api/handlers/ui.rs#L209",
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
        index: 14532usize,
        id: "652ed273f49db275",
        pattern: "<param\\s+name\\s*=",
        engine: "Rust regex",
        url: "https://github.com/AAswordman/Operit2/blob/ab7c8e048eb4b29296bd673e4af8de1e184e5ef1/core/crates/provider/services/src/chat/EnhancedAIService.rs#L2847",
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
        index: 14892usize,
        id: "d296d1810791405d",
        pattern: "error_log\\s+off\\s*;",
        engine: "Rust regex",
        url: "https://github.com/nitra/7n-rules/blob/40af57694a1eba7dde1dd324e48cebd4a0aade45/crates/rules-core/src/concerns/nginx_default_tpl_template.rs#L164",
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
        index: 14812usize,
        id: "f9cd1c4b973219ed",
        pattern: "<base\\s+href=\"[^\"]*\"\\s*/?>",
        engine: "Rust regex",
        url: "https://github.com/runtarahq/runtara/blob/45680867bb7cd636bbd16691222d27aff7d3e082/crates/runtara-server/src/api/handlers/ui.rs#L202",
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
        index: 14220usize,
        id: "f446453f907acb63",
        pattern: "(?s)<invoke\\s+name\\s*=\\s*\"([^\"]+)\"[^>]*>(.*?)</invoke>",
        engine: "Rust regex",
        url: "https://github.com/Hmbown/CodeWhale/blob/53cfc37011c2e131c3e1dbd0f0845631b3634f37/crates/core/src/tool_parser.rs#L119",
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
        index: 14752usize,
        id: "926118e92a954900",
        pattern: "set\\s+path\\s*=\\s*\\((.*?)\\)",
        engine: "Rust regex",
        url: "https://github.com/jwliles/pathmaster/blob/7d3e2bafe27594b603888194a2da580a30c371d7/src/utils/shell/handlers/tcsh.rs#L33",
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
        index: 14870usize,
        id: "43be7173f98982e6",
        pattern: "<iframe[^>]+src=\\\\?[\"']([^\"'\\\\]+)\\\\?[\"']",
        engine: "Rust regex",
        url: "https://github.com/SteveenR-A/AniCS/blob/cbd2f4b392bc4b9a2ccd7b7058caf829b5d3e0e5/src-tauri/src/scrapers/mundodonghua.rs#L12",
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
        index: 14617usize,
        id: "1be121cca8622858",
        pattern: "\\n#{1,6}\\s",
        engine: "Rust regex",
        url: "https://github.com/byteowlz/ingestr/blob/a403bfe1b3b1fd5f408d6b21a22b4da38eb7c60a/ingestr-cli/src/main.rs#L1412",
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
        index: 7373usize,
        id: "a8fa37368ba94310",
        pattern: "\\[.*?[^\\\\]\\]",
        engine: "Rust regex",
        url: "https://github.com/denoland/deno_lint/blob/2dd8ec6b3796d4ae3a455456fa63b22f123e5cab/src/rules/no_regex_spaces.rs#L43",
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
        index: 14842usize,
        id: "1f159cd782cbac37",
        pattern: "(?s)```.*?```",
        engine: "Rust regex",
        url: "https://github.com/kawagami/api-server-axum/blob/998c94075871ed5b1d02b8c294ef5ee67f4087fa/backend/src/services/blogs.rs#L64",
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
        index: 14578usize,
        id: "8b4d35938866f475",
        pattern: "(?is)<!--.*?-->",
        engine: "Rust regex",
        url: "https://github.com/whatzhang/mdgo/blob/45e45543178ef442056d6297f7ec9b36e20c5b0b/tauri/src-tauri/src/core/document/html_clean.rs#L117",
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
        index: 14606usize,
        id: "b89f6eed6b28b4a4",
        pattern: "```[\\s\\S]*?```",
        engine: "Rust regex",
        url: "https://github.com/microsoft/ox-tools/blob/95089c509ae50e028cb16406b07809f084150a42/crates/cargo-aprz-lib/src/facts/docs/calc_metrics.rs#L24",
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
        index: 14534usize,
        id: "e42c1cde05993e57",
        pattern: "(?s)/\\*.*?\\*/",
        engine: "Rust regex",
        url: "https://github.com/airscripts/agentskill/blob/973574a22e51b5fce8b05e98acda14c53b86a1fd/agentskill-analyzers/src/symbols.rs#L593",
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
        index: 4234usize,
        id: "59299c030c9e8a94",
        pattern: "<%\\-\\s*([A-Z][A-Z0-9_]*)\\s*%>",
        engine: "Rust regex",
        url: "https://github.com/web-infra-dev/rspack/blob/19f07b50cccabb05ec3eae47c79fb4d0a6889d11/crates/rspack_plugin_runtime/src/helpers.rs#L402",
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
        index: 14371usize,
        id: "56d89856d8f5208d",
        pattern: "Peak RSS:\\s*([\\d.]+\\s*[A-Z]+),\\s*Peak Commit:\\s*([\\d.]+\\s*[A-Z]+),\\s*Page Faults:\\s*([\\d.]+)",
        engine: "Rust regex",
        url: "https://github.com/apache/datafusion-sandbox/blob/5b4507c1bb0b711f150351d34e184ad7dd64f9e6/benchmarks/src/bin/mem_profile.rs#L241",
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
        index: 13021usize,
        id: "2da0b8fb0bafeaf8",
        pattern: "__webpack_require__\\s*(!?\\.)",
        engine: "Rust regex",
        url: "https://github.com/web-infra-dev/rspack/blob/19f07b50cccabb05ec3eae47c79fb4d0a6889d11/crates/rspack_plugin_javascript/src/parser_and_generator/mod.rs#L53",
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
        index: 14446usize,
        id: "4caf0309c952e35c",
        pattern: "Job ID:\\s*([^\\n]+)",
        engine: "Rust regex",
        url: "https://github.com/yukimaru77/codex-switch/blob/548fe330ad2228194fb8fb7346d5c12ee14e8f83/codex-rs/core/tests/suite/agent_jobs.rs#L185",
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
        index: 14447usize,
        id: "b34a01c60adc9826",
        pattern: "Item ID:\\s*([^\\n]+)",
        engine: "Rust regex",
        url: "https://github.com/yukimaru77/codex-switch/blob/548fe330ad2228194fb8fb7346d5c12ee14e8f83/codex-rs/core/tests/suite/agent_jobs.rs#L190",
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
        index: 14218usize,
        id: "62a5a74cb576f5ef",
        pattern: "(?s)\\[TOOL_CALL\\]\\s*(.*?)\\s*\\[/TOOL_CALL\\]",
        engine: "Rust regex",
        url: "https://github.com/Hmbown/CodeWhale/blob/53cfc37011c2e131c3e1dbd0f0845631b3634f37/crates/core/src/tool_parser.rs#L103",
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
        index: 14879usize,
        id: "d8c2a39e9d6b5794",
        pattern: "::(?s:.*)",
        engine: "Rust regex",
        url: "https://github.com/pexip/os-ruff/blob/0f2c8280925262924ac4ad72c3b4c25b120c965f/crates/ruff_python_formatter/tests/normalizer.rs#L238",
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
        index: 14294usize,
        id: "dcb40881e08b5856",
        pattern: "ban.*",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/9cfbc42126704c2cc8c358e85d89cec9482c9a9f/src/common/recordbatch/src/filter.rs#L776",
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
        index: 14293usize,
        id: "f677afa4580bfb84",
        pattern: "app.*",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/9cfbc42126704c2cc8c358e85d89cec9482c9a9f/src/common/recordbatch/src/filter.rs#L765",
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
        index: 14563usize,
        id: "11ffc1866b916d45",
        pattern: "url\\(\\s*['\\\"]?([^)'\\\"]+)['\\\"]?\\s*\\)",
        engine: "Rust regex",
        url: "https://github.com/alexncode/CYOA-Manager/blob/627ec29e5ebed41723adcc87cc986ed61a4205c9/src-tauri/src/commands.rs#L1301",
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
        index: 3375usize,
        id: "99cc5a3c51f36de7",
        pattern: "-\\*-.*mode:([^;]+?);.*-\\*-",
        engine: "Rust regex",
        url: "https://github.com/Wilfred/difftastic/blob/ae8c26ba16c1cd42899c4ebec0cd9cdbc8b5a5eb/src/parse/guess_language.rs#L525",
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
        index: 14449usize,
        id: "5fb94730e51b0019",
        pattern: "/[^)\\n]*/skills/\\.system/([^/\\n]+)/SKILL\\.md",
        engine: "Rust regex",
        url: "https://github.com/hk-vk/codexpilot/blob/64a15f525cf054b8ceb37f55ad31a2e432707ede/codex-rs/core/tests/common/context_snapshot.rs#L337",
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
    fn setup_native_6036712be4281d32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6036712BE4281D32,
        GROUP_NAME,
        "count_rust_pattern_6036712be4281d32"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6036712be4281d32)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6036712be4281d32)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6036712be4281d32)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6036712be4281d32)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6036712be4281d32)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6036712be4281d32)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6036712be4281d32)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6036712be4281d32)]
    #[bench::space_run(args = (8usize), setup = setup_native_6036712be4281d32)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6036712be4281d32)]
    #[bench::alternating(args = (10usize), setup = setup_native_6036712be4281d32)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6036712be4281d32)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6036712be4281d32)]
    fn native_6036712be4281d32(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6036712be4281d32"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6036712be4281d32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6036712BE4281D32,
        GROUP_NAME,
        "count_rust_pattern_6036712be4281d32"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6036712be4281d32)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6036712be4281d32)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6036712be4281d32)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6036712be4281d32)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6036712be4281d32)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6036712be4281d32)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6036712be4281d32)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6036712be4281d32)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6036712be4281d32)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6036712be4281d32)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6036712be4281d32)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6036712be4281d32)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6036712be4281d32)]
    fn reference_6036712be4281d32(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6036712be4281d32"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a6dd8d8a8a70034f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A6DD8D8A8A70034F,
        GROUP_NAME,
        "count_rust_gzip_static_s_on_a6dd8d8a8a70034f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a6dd8d8a8a70034f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a6dd8d8a8a70034f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a6dd8d8a8a70034f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a6dd8d8a8a70034f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a6dd8d8a8a70034f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a6dd8d8a8a70034f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a6dd8d8a8a70034f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a6dd8d8a8a70034f)]
    #[bench::space_run(args = (8usize), setup = setup_native_a6dd8d8a8a70034f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a6dd8d8a8a70034f)]
    #[bench::alternating(args = (10usize), setup = setup_native_a6dd8d8a8a70034f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a6dd8d8a8a70034f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a6dd8d8a8a70034f)]
    fn native_a6dd8d8a8a70034f(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a6dd8d8a8a70034f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a6dd8d8a8a70034f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A6DD8D8A8A70034F,
        GROUP_NAME,
        "count_rust_gzip_static_s_on_a6dd8d8a8a70034f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a6dd8d8a8a70034f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a6dd8d8a8a70034f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a6dd8d8a8a70034f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a6dd8d8a8a70034f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a6dd8d8a8a70034f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a6dd8d8a8a70034f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a6dd8d8a8a70034f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a6dd8d8a8a70034f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a6dd8d8a8a70034f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a6dd8d8a8a70034f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a6dd8d8a8a70034f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a6dd8d8a8a70034f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a6dd8d8a8a70034f)]
    fn reference_a6dd8d8a8a70034f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a6dd8d8a8a70034f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cec6799300bc35e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CEC6799300BC35E3,
        GROUP_NAME,
        "count_rust_http_127_0_0_cec6799300bc35e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cec6799300bc35e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cec6799300bc35e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cec6799300bc35e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cec6799300bc35e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cec6799300bc35e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cec6799300bc35e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cec6799300bc35e3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cec6799300bc35e3)]
    #[bench::space_run(args = (8usize), setup = setup_native_cec6799300bc35e3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cec6799300bc35e3)]
    #[bench::alternating(args = (10usize), setup = setup_native_cec6799300bc35e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cec6799300bc35e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cec6799300bc35e3)]
    fn native_cec6799300bc35e3(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cec6799300bc35e3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cec6799300bc35e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CEC6799300BC35E3,
        GROUP_NAME,
        "count_rust_http_127_0_0_cec6799300bc35e3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cec6799300bc35e3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cec6799300bc35e3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cec6799300bc35e3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cec6799300bc35e3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cec6799300bc35e3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cec6799300bc35e3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cec6799300bc35e3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cec6799300bc35e3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cec6799300bc35e3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cec6799300bc35e3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cec6799300bc35e3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cec6799300bc35e3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cec6799300bc35e3)]
    fn reference_cec6799300bc35e3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cec6799300bc35e3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fa43fe8ad415c090(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_FA43FE8AD415C090, GROUP_NAME, "count_rust_is_fa43fe8ad415c090")]
    #[bench::empty(args = (0usize), setup = setup_native_fa43fe8ad415c090)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fa43fe8ad415c090)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fa43fe8ad415c090)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fa43fe8ad415c090)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fa43fe8ad415c090)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fa43fe8ad415c090)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fa43fe8ad415c090)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fa43fe8ad415c090)]
    #[bench::space_run(args = (8usize), setup = setup_native_fa43fe8ad415c090)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fa43fe8ad415c090)]
    #[bench::alternating(args = (10usize), setup = setup_native_fa43fe8ad415c090)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fa43fe8ad415c090)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fa43fe8ad415c090)]
    fn native_fa43fe8ad415c090(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fa43fe8ad415c090"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa43fe8ad415c090(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA43FE8AD415C090,
        GROUP_NAME,
        "count_rust_is_fa43fe8ad415c090"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa43fe8ad415c090)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa43fe8ad415c090)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa43fe8ad415c090)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa43fe8ad415c090)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa43fe8ad415c090)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa43fe8ad415c090)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa43fe8ad415c090)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa43fe8ad415c090)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa43fe8ad415c090)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa43fe8ad415c090)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa43fe8ad415c090)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa43fe8ad415c090)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa43fe8ad415c090)]
    fn reference_fa43fe8ad415c090(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa43fe8ad415c090"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ad5546be0e31180e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AD5546BE0E31180E,
        GROUP_NAME,
        "count_rust_setenv_s_path_s_ad5546be0e31180e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ad5546be0e31180e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ad5546be0e31180e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ad5546be0e31180e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ad5546be0e31180e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ad5546be0e31180e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ad5546be0e31180e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ad5546be0e31180e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ad5546be0e31180e)]
    #[bench::space_run(args = (8usize), setup = setup_native_ad5546be0e31180e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ad5546be0e31180e)]
    #[bench::alternating(args = (10usize), setup = setup_native_ad5546be0e31180e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ad5546be0e31180e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ad5546be0e31180e)]
    fn native_ad5546be0e31180e(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ad5546be0e31180e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad5546be0e31180e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD5546BE0E31180E,
        GROUP_NAME,
        "count_rust_setenv_s_path_s_ad5546be0e31180e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad5546be0e31180e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad5546be0e31180e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad5546be0e31180e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad5546be0e31180e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad5546be0e31180e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad5546be0e31180e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad5546be0e31180e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad5546be0e31180e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad5546be0e31180e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad5546be0e31180e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad5546be0e31180e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad5546be0e31180e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad5546be0e31180e)]
    fn reference_ad5546be0e31180e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad5546be0e31180e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ba43f3080b75d977(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BA43F3080B75D977,
        GROUP_NAME,
        "count_rust_start_time_d_d_ba43f3080b75d977"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ba43f3080b75d977)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ba43f3080b75d977)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ba43f3080b75d977)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ba43f3080b75d977)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ba43f3080b75d977)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ba43f3080b75d977)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ba43f3080b75d977)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ba43f3080b75d977)]
    #[bench::space_run(args = (8usize), setup = setup_native_ba43f3080b75d977)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ba43f3080b75d977)]
    #[bench::alternating(args = (10usize), setup = setup_native_ba43f3080b75d977)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ba43f3080b75d977)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ba43f3080b75d977)]
    fn native_ba43f3080b75d977(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ba43f3080b75d977"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ba43f3080b75d977(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BA43F3080B75D977,
        GROUP_NAME,
        "count_rust_start_time_d_d_ba43f3080b75d977"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ba43f3080b75d977)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ba43f3080b75d977)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ba43f3080b75d977)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ba43f3080b75d977)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ba43f3080b75d977)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ba43f3080b75d977)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ba43f3080b75d977)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ba43f3080b75d977)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ba43f3080b75d977)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ba43f3080b75d977)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ba43f3080b75d977)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ba43f3080b75d977)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ba43f3080b75d977)]
    fn reference_ba43f3080b75d977(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ba43f3080b75d977"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d4bb447cab382611(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D4BB447CAB382611,
        GROUP_NAME,
        "count_rust_d_d_d_d4bb447cab382611"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d4bb447cab382611)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d4bb447cab382611)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d4bb447cab382611)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d4bb447cab382611)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d4bb447cab382611)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d4bb447cab382611)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d4bb447cab382611)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d4bb447cab382611)]
    #[bench::space_run(args = (8usize), setup = setup_native_d4bb447cab382611)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d4bb447cab382611)]
    #[bench::alternating(args = (10usize), setup = setup_native_d4bb447cab382611)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d4bb447cab382611)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d4bb447cab382611)]
    fn native_d4bb447cab382611(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d4bb447cab382611"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d4bb447cab382611(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D4BB447CAB382611,
        GROUP_NAME,
        "count_rust_d_d_d_d4bb447cab382611"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d4bb447cab382611)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d4bb447cab382611)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d4bb447cab382611)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d4bb447cab382611)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d4bb447cab382611)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d4bb447cab382611)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d4bb447cab382611)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d4bb447cab382611)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d4bb447cab382611)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d4bb447cab382611)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d4bb447cab382611)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d4bb447cab382611)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d4bb447cab382611)]
    fn reference_d4bb447cab382611(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d4bb447cab382611"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a09997b8a99f1d20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A09997B8A99F1D20,
        GROUP_NAME,
        "count_rust_s_script_s_id_a09997b8a99f1d20"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a09997b8a99f1d20)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a09997b8a99f1d20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a09997b8a99f1d20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a09997b8a99f1d20)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a09997b8a99f1d20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a09997b8a99f1d20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a09997b8a99f1d20)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a09997b8a99f1d20)]
    #[bench::space_run(args = (8usize), setup = setup_native_a09997b8a99f1d20)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a09997b8a99f1d20)]
    #[bench::alternating(args = (10usize), setup = setup_native_a09997b8a99f1d20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a09997b8a99f1d20)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a09997b8a99f1d20)]
    fn native_a09997b8a99f1d20(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a09997b8a99f1d20"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a09997b8a99f1d20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A09997B8A99F1D20,
        GROUP_NAME,
        "count_rust_s_script_s_id_a09997b8a99f1d20"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a09997b8a99f1d20)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a09997b8a99f1d20)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a09997b8a99f1d20)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a09997b8a99f1d20)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a09997b8a99f1d20)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a09997b8a99f1d20)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a09997b8a99f1d20)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a09997b8a99f1d20)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a09997b8a99f1d20)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a09997b8a99f1d20)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a09997b8a99f1d20)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a09997b8a99f1d20)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a09997b8a99f1d20)]
    fn reference_a09997b8a99f1d20(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a09997b8a99f1d20"
        );
        std::hint::black_box(result)
    }
    fn setup_native_652ed273f49db275(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_652ED273F49DB275,
        GROUP_NAME,
        "count_rust_param_s_name_s_652ed273f49db275"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_652ed273f49db275)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_652ed273f49db275)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_652ed273f49db275)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_652ed273f49db275)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_652ed273f49db275)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_652ed273f49db275)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_652ed273f49db275)]
    #[bench::zero_run(args = (7usize), setup = setup_native_652ed273f49db275)]
    #[bench::space_run(args = (8usize), setup = setup_native_652ed273f49db275)]
    #[bench::newline_run(args = (9usize), setup = setup_native_652ed273f49db275)]
    #[bench::alternating(args = (10usize), setup = setup_native_652ed273f49db275)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_652ed273f49db275)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_652ed273f49db275)]
    fn native_652ed273f49db275(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_652ed273f49db275"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_652ed273f49db275(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_652ED273F49DB275,
        GROUP_NAME,
        "count_rust_param_s_name_s_652ed273f49db275"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_652ed273f49db275)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_652ed273f49db275)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_652ed273f49db275)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_652ed273f49db275)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_652ed273f49db275)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_652ed273f49db275)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_652ed273f49db275)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_652ed273f49db275)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_652ed273f49db275)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_652ed273f49db275)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_652ed273f49db275)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_652ed273f49db275)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_652ed273f49db275)]
    fn reference_652ed273f49db275(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_652ed273f49db275"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d296d1810791405d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D296D1810791405D,
        GROUP_NAME,
        "count_rust_error_log_s_off_d296d1810791405d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d296d1810791405d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d296d1810791405d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d296d1810791405d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d296d1810791405d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d296d1810791405d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d296d1810791405d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d296d1810791405d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d296d1810791405d)]
    #[bench::space_run(args = (8usize), setup = setup_native_d296d1810791405d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d296d1810791405d)]
    #[bench::alternating(args = (10usize), setup = setup_native_d296d1810791405d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d296d1810791405d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d296d1810791405d)]
    fn native_d296d1810791405d(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d296d1810791405d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d296d1810791405d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D296D1810791405D,
        GROUP_NAME,
        "count_rust_error_log_s_off_d296d1810791405d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d296d1810791405d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d296d1810791405d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d296d1810791405d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d296d1810791405d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d296d1810791405d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d296d1810791405d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d296d1810791405d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d296d1810791405d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d296d1810791405d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d296d1810791405d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d296d1810791405d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d296d1810791405d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d296d1810791405d)]
    fn reference_d296d1810791405d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d296d1810791405d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f9cd1c4b973219ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F9CD1C4B973219ED,
        GROUP_NAME,
        "count_rust_base_s_href_s_f9cd1c4b973219ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f9cd1c4b973219ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f9cd1c4b973219ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f9cd1c4b973219ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f9cd1c4b973219ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f9cd1c4b973219ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f9cd1c4b973219ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f9cd1c4b973219ed)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f9cd1c4b973219ed)]
    #[bench::space_run(args = (8usize), setup = setup_native_f9cd1c4b973219ed)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f9cd1c4b973219ed)]
    #[bench::alternating(args = (10usize), setup = setup_native_f9cd1c4b973219ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f9cd1c4b973219ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f9cd1c4b973219ed)]
    fn native_f9cd1c4b973219ed(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f9cd1c4b973219ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f9cd1c4b973219ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F9CD1C4B973219ED,
        GROUP_NAME,
        "count_rust_base_s_href_s_f9cd1c4b973219ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f9cd1c4b973219ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f9cd1c4b973219ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f9cd1c4b973219ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f9cd1c4b973219ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f9cd1c4b973219ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f9cd1c4b973219ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f9cd1c4b973219ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f9cd1c4b973219ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f9cd1c4b973219ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f9cd1c4b973219ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f9cd1c4b973219ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f9cd1c4b973219ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f9cd1c4b973219ed)]
    fn reference_f9cd1c4b973219ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f9cd1c4b973219ed"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f446453f907acb63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F446453F907ACB63,
        GROUP_NAME,
        "count_rust_s_invoke_s_name_f446453f907acb63"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f446453f907acb63)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f446453f907acb63)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f446453f907acb63)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f446453f907acb63)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f446453f907acb63)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f446453f907acb63)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f446453f907acb63)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f446453f907acb63)]
    #[bench::space_run(args = (8usize), setup = setup_native_f446453f907acb63)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f446453f907acb63)]
    #[bench::alternating(args = (10usize), setup = setup_native_f446453f907acb63)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f446453f907acb63)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f446453f907acb63)]
    fn native_f446453f907acb63(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f446453f907acb63"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f446453f907acb63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F446453F907ACB63,
        GROUP_NAME,
        "count_rust_s_invoke_s_name_f446453f907acb63"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f446453f907acb63)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f446453f907acb63)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f446453f907acb63)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f446453f907acb63)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f446453f907acb63)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f446453f907acb63)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f446453f907acb63)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f446453f907acb63)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f446453f907acb63)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f446453f907acb63)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f446453f907acb63)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f446453f907acb63)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f446453f907acb63)]
    fn reference_f446453f907acb63(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f446453f907acb63"
        );
        std::hint::black_box(result)
    }
    fn setup_native_926118e92a954900(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_926118E92A954900,
        GROUP_NAME,
        "count_rust_set_s_path_s_926118e92a954900"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_926118e92a954900)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_926118e92a954900)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_926118e92a954900)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_926118e92a954900)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_926118e92a954900)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_926118e92a954900)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_926118e92a954900)]
    #[bench::zero_run(args = (7usize), setup = setup_native_926118e92a954900)]
    #[bench::space_run(args = (8usize), setup = setup_native_926118e92a954900)]
    #[bench::newline_run(args = (9usize), setup = setup_native_926118e92a954900)]
    #[bench::alternating(args = (10usize), setup = setup_native_926118e92a954900)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_926118e92a954900)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_926118e92a954900)]
    fn native_926118e92a954900(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_926118e92a954900"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_926118e92a954900(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_926118E92A954900,
        GROUP_NAME,
        "count_rust_set_s_path_s_926118e92a954900"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_926118e92a954900)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_926118e92a954900)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_926118e92a954900)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_926118e92a954900)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_926118e92a954900)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_926118e92a954900)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_926118e92a954900)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_926118e92a954900)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_926118e92a954900)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_926118e92a954900)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_926118e92a954900)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_926118e92a954900)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_926118e92a954900)]
    fn reference_926118e92a954900(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_926118e92a954900"
        );
        std::hint::black_box(result)
    }
    fn setup_native_43be7173f98982e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_43BE7173F98982E6,
        GROUP_NAME,
        "count_rust_iframe_src_43be7173f98982e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_43be7173f98982e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_43be7173f98982e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_43be7173f98982e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_43be7173f98982e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_43be7173f98982e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_43be7173f98982e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_43be7173f98982e6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_43be7173f98982e6)]
    #[bench::space_run(args = (8usize), setup = setup_native_43be7173f98982e6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_43be7173f98982e6)]
    #[bench::alternating(args = (10usize), setup = setup_native_43be7173f98982e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_43be7173f98982e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_43be7173f98982e6)]
    fn native_43be7173f98982e6(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_43be7173f98982e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_43be7173f98982e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_43BE7173F98982E6,
        GROUP_NAME,
        "count_rust_iframe_src_43be7173f98982e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_43be7173f98982e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_43be7173f98982e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_43be7173f98982e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_43be7173f98982e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_43be7173f98982e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_43be7173f98982e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_43be7173f98982e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_43be7173f98982e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_43be7173f98982e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_43be7173f98982e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_43be7173f98982e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_43be7173f98982e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_43be7173f98982e6)]
    fn reference_43be7173f98982e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_43be7173f98982e6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1be121cca8622858(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1BE121CCA8622858,
        GROUP_NAME,
        "count_rust_n_1_6_s_1be121cca8622858"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1be121cca8622858)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1be121cca8622858)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1be121cca8622858)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1be121cca8622858)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1be121cca8622858)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1be121cca8622858)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1be121cca8622858)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1be121cca8622858)]
    #[bench::space_run(args = (8usize), setup = setup_native_1be121cca8622858)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1be121cca8622858)]
    #[bench::alternating(args = (10usize), setup = setup_native_1be121cca8622858)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1be121cca8622858)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1be121cca8622858)]
    fn native_1be121cca8622858(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1be121cca8622858"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1be121cca8622858(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1BE121CCA8622858,
        GROUP_NAME,
        "count_rust_n_1_6_s_1be121cca8622858"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1be121cca8622858)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1be121cca8622858)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1be121cca8622858)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1be121cca8622858)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1be121cca8622858)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1be121cca8622858)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1be121cca8622858)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1be121cca8622858)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1be121cca8622858)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1be121cca8622858)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1be121cca8622858)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1be121cca8622858)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1be121cca8622858)]
    fn reference_1be121cca8622858(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1be121cca8622858"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a8fa37368ba94310(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A8FA37368BA94310,
        GROUP_NAME,
        "count_rust_pattern_a8fa37368ba94310"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a8fa37368ba94310)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a8fa37368ba94310)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a8fa37368ba94310)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a8fa37368ba94310)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a8fa37368ba94310)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a8fa37368ba94310)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a8fa37368ba94310)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a8fa37368ba94310)]
    #[bench::space_run(args = (8usize), setup = setup_native_a8fa37368ba94310)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a8fa37368ba94310)]
    #[bench::alternating(args = (10usize), setup = setup_native_a8fa37368ba94310)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a8fa37368ba94310)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a8fa37368ba94310)]
    fn native_a8fa37368ba94310(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a8fa37368ba94310"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a8fa37368ba94310(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A8FA37368BA94310,
        GROUP_NAME,
        "count_rust_pattern_a8fa37368ba94310"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a8fa37368ba94310)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a8fa37368ba94310)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a8fa37368ba94310)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a8fa37368ba94310)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a8fa37368ba94310)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a8fa37368ba94310)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a8fa37368ba94310)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a8fa37368ba94310)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a8fa37368ba94310)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a8fa37368ba94310)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a8fa37368ba94310)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a8fa37368ba94310)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a8fa37368ba94310)]
    fn reference_a8fa37368ba94310(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a8fa37368ba94310"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1f159cd782cbac37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_1F159CD782CBAC37, GROUP_NAME, "count_rust_s_1f159cd782cbac37")]
    #[bench::empty(args = (0usize), setup = setup_native_1f159cd782cbac37)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1f159cd782cbac37)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1f159cd782cbac37)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1f159cd782cbac37)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1f159cd782cbac37)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1f159cd782cbac37)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1f159cd782cbac37)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1f159cd782cbac37)]
    #[bench::space_run(args = (8usize), setup = setup_native_1f159cd782cbac37)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1f159cd782cbac37)]
    #[bench::alternating(args = (10usize), setup = setup_native_1f159cd782cbac37)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1f159cd782cbac37)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1f159cd782cbac37)]
    fn native_1f159cd782cbac37(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1f159cd782cbac37"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1f159cd782cbac37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1F159CD782CBAC37,
        GROUP_NAME,
        "count_rust_s_1f159cd782cbac37"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1f159cd782cbac37)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1f159cd782cbac37)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1f159cd782cbac37)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1f159cd782cbac37)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1f159cd782cbac37)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1f159cd782cbac37)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1f159cd782cbac37)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1f159cd782cbac37)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1f159cd782cbac37)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1f159cd782cbac37)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1f159cd782cbac37)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1f159cd782cbac37)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1f159cd782cbac37)]
    fn reference_1f159cd782cbac37(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1f159cd782cbac37"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8b4d35938866f475(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_8B4D35938866F475, GROUP_NAME, "count_rust_is_8b4d35938866f475")]
    #[bench::empty(args = (0usize), setup = setup_native_8b4d35938866f475)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8b4d35938866f475)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8b4d35938866f475)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8b4d35938866f475)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8b4d35938866f475)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8b4d35938866f475)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8b4d35938866f475)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8b4d35938866f475)]
    #[bench::space_run(args = (8usize), setup = setup_native_8b4d35938866f475)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8b4d35938866f475)]
    #[bench::alternating(args = (10usize), setup = setup_native_8b4d35938866f475)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8b4d35938866f475)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8b4d35938866f475)]
    fn native_8b4d35938866f475(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8b4d35938866f475"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8b4d35938866f475(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8B4D35938866F475,
        GROUP_NAME,
        "count_rust_is_8b4d35938866f475"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8b4d35938866f475)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8b4d35938866f475)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8b4d35938866f475)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8b4d35938866f475)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8b4d35938866f475)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8b4d35938866f475)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8b4d35938866f475)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8b4d35938866f475)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8b4d35938866f475)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8b4d35938866f475)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8b4d35938866f475)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8b4d35938866f475)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8b4d35938866f475)]
    fn reference_8b4d35938866f475(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8b4d35938866f475"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b89f6eed6b28b4a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_B89F6EED6B28B4A4, GROUP_NAME, "count_rust_s_s_b89f6eed6b28b4a4")]
    #[bench::empty(args = (0usize), setup = setup_native_b89f6eed6b28b4a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b89f6eed6b28b4a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b89f6eed6b28b4a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b89f6eed6b28b4a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b89f6eed6b28b4a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b89f6eed6b28b4a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b89f6eed6b28b4a4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b89f6eed6b28b4a4)]
    #[bench::space_run(args = (8usize), setup = setup_native_b89f6eed6b28b4a4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b89f6eed6b28b4a4)]
    #[bench::alternating(args = (10usize), setup = setup_native_b89f6eed6b28b4a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b89f6eed6b28b4a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b89f6eed6b28b4a4)]
    fn native_b89f6eed6b28b4a4(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b89f6eed6b28b4a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b89f6eed6b28b4a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B89F6EED6B28B4A4,
        GROUP_NAME,
        "count_rust_s_s_b89f6eed6b28b4a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b89f6eed6b28b4a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b89f6eed6b28b4a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b89f6eed6b28b4a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b89f6eed6b28b4a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b89f6eed6b28b4a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b89f6eed6b28b4a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b89f6eed6b28b4a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b89f6eed6b28b4a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b89f6eed6b28b4a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b89f6eed6b28b4a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b89f6eed6b28b4a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b89f6eed6b28b4a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b89f6eed6b28b4a4)]
    fn reference_b89f6eed6b28b4a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b89f6eed6b28b4a4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e42c1cde05993e57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_E42C1CDE05993E57, GROUP_NAME, "count_rust_s_e42c1cde05993e57")]
    #[bench::empty(args = (0usize), setup = setup_native_e42c1cde05993e57)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e42c1cde05993e57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e42c1cde05993e57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e42c1cde05993e57)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e42c1cde05993e57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e42c1cde05993e57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e42c1cde05993e57)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e42c1cde05993e57)]
    #[bench::space_run(args = (8usize), setup = setup_native_e42c1cde05993e57)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e42c1cde05993e57)]
    #[bench::alternating(args = (10usize), setup = setup_native_e42c1cde05993e57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e42c1cde05993e57)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e42c1cde05993e57)]
    fn native_e42c1cde05993e57(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e42c1cde05993e57"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e42c1cde05993e57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E42C1CDE05993E57,
        GROUP_NAME,
        "count_rust_s_e42c1cde05993e57"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e42c1cde05993e57)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e42c1cde05993e57)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e42c1cde05993e57)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e42c1cde05993e57)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e42c1cde05993e57)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e42c1cde05993e57)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e42c1cde05993e57)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e42c1cde05993e57)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e42c1cde05993e57)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e42c1cde05993e57)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e42c1cde05993e57)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e42c1cde05993e57)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e42c1cde05993e57)]
    fn reference_e42c1cde05993e57(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e42c1cde05993e57"
        );
        std::hint::black_box(result)
    }
    fn setup_native_59299c030c9e8a94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_59299C030C9E8A94,
        GROUP_NAME,
        "count_rust_s_a_z_a_59299c030c9e8a94"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_59299c030c9e8a94)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_59299c030c9e8a94)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_59299c030c9e8a94)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_59299c030c9e8a94)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_59299c030c9e8a94)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_59299c030c9e8a94)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_59299c030c9e8a94)]
    #[bench::zero_run(args = (7usize), setup = setup_native_59299c030c9e8a94)]
    #[bench::space_run(args = (8usize), setup = setup_native_59299c030c9e8a94)]
    #[bench::newline_run(args = (9usize), setup = setup_native_59299c030c9e8a94)]
    #[bench::alternating(args = (10usize), setup = setup_native_59299c030c9e8a94)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_59299c030c9e8a94)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_59299c030c9e8a94)]
    fn native_59299c030c9e8a94(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_59299c030c9e8a94"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_59299c030c9e8a94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_59299C030C9E8A94,
        GROUP_NAME,
        "count_rust_s_a_z_a_59299c030c9e8a94"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_59299c030c9e8a94)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_59299c030c9e8a94)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_59299c030c9e8a94)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_59299c030c9e8a94)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_59299c030c9e8a94)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_59299c030c9e8a94)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_59299c030c9e8a94)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_59299c030c9e8a94)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_59299c030c9e8a94)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_59299c030c9e8a94)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_59299c030c9e8a94)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_59299c030c9e8a94)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_59299c030c9e8a94)]
    fn reference_59299c030c9e8a94(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_59299c030c9e8a94"
        );
        std::hint::black_box(result)
    }
    fn setup_native_56d89856d8f5208d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_56D89856D8F5208D,
        GROUP_NAME,
        "count_rust_peak_rss_s_d_56d89856d8f5208d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_56d89856d8f5208d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_56d89856d8f5208d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_56d89856d8f5208d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_56d89856d8f5208d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_56d89856d8f5208d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_56d89856d8f5208d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_56d89856d8f5208d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_56d89856d8f5208d)]
    #[bench::space_run(args = (8usize), setup = setup_native_56d89856d8f5208d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_56d89856d8f5208d)]
    #[bench::alternating(args = (10usize), setup = setup_native_56d89856d8f5208d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_56d89856d8f5208d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_56d89856d8f5208d)]
    fn native_56d89856d8f5208d(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_56d89856d8f5208d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_56d89856d8f5208d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_56D89856D8F5208D,
        GROUP_NAME,
        "count_rust_peak_rss_s_d_56d89856d8f5208d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_56d89856d8f5208d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_56d89856d8f5208d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_56d89856d8f5208d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_56d89856d8f5208d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_56d89856d8f5208d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_56d89856d8f5208d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_56d89856d8f5208d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_56d89856d8f5208d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_56d89856d8f5208d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_56d89856d8f5208d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_56d89856d8f5208d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_56d89856d8f5208d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_56d89856d8f5208d)]
    fn reference_56d89856d8f5208d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_56d89856d8f5208d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2da0b8fb0bafeaf8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2DA0B8FB0BAFEAF8,
        GROUP_NAME,
        "count_rust_webpack_require_s_2da0b8fb0bafeaf8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2da0b8fb0bafeaf8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2da0b8fb0bafeaf8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2da0b8fb0bafeaf8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2da0b8fb0bafeaf8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2da0b8fb0bafeaf8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2da0b8fb0bafeaf8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2da0b8fb0bafeaf8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2da0b8fb0bafeaf8)]
    #[bench::space_run(args = (8usize), setup = setup_native_2da0b8fb0bafeaf8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2da0b8fb0bafeaf8)]
    #[bench::alternating(args = (10usize), setup = setup_native_2da0b8fb0bafeaf8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2da0b8fb0bafeaf8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2da0b8fb0bafeaf8)]
    fn native_2da0b8fb0bafeaf8(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2da0b8fb0bafeaf8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2da0b8fb0bafeaf8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2DA0B8FB0BAFEAF8,
        GROUP_NAME,
        "count_rust_webpack_require_s_2da0b8fb0bafeaf8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2da0b8fb0bafeaf8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2da0b8fb0bafeaf8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2da0b8fb0bafeaf8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2da0b8fb0bafeaf8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2da0b8fb0bafeaf8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2da0b8fb0bafeaf8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2da0b8fb0bafeaf8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2da0b8fb0bafeaf8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2da0b8fb0bafeaf8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2da0b8fb0bafeaf8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2da0b8fb0bafeaf8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2da0b8fb0bafeaf8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2da0b8fb0bafeaf8)]
    fn reference_2da0b8fb0bafeaf8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2da0b8fb0bafeaf8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4caf0309c952e35c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4CAF0309C952E35C,
        GROUP_NAME,
        "count_rust_job_id_s_n_4caf0309c952e35c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4caf0309c952e35c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4caf0309c952e35c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4caf0309c952e35c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4caf0309c952e35c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4caf0309c952e35c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4caf0309c952e35c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4caf0309c952e35c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4caf0309c952e35c)]
    #[bench::space_run(args = (8usize), setup = setup_native_4caf0309c952e35c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4caf0309c952e35c)]
    #[bench::alternating(args = (10usize), setup = setup_native_4caf0309c952e35c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4caf0309c952e35c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4caf0309c952e35c)]
    fn native_4caf0309c952e35c(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4caf0309c952e35c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4caf0309c952e35c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4CAF0309C952E35C,
        GROUP_NAME,
        "count_rust_job_id_s_n_4caf0309c952e35c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4caf0309c952e35c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4caf0309c952e35c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4caf0309c952e35c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4caf0309c952e35c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4caf0309c952e35c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4caf0309c952e35c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4caf0309c952e35c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4caf0309c952e35c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4caf0309c952e35c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4caf0309c952e35c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4caf0309c952e35c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4caf0309c952e35c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4caf0309c952e35c)]
    fn reference_4caf0309c952e35c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4caf0309c952e35c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b34a01c60adc9826(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B34A01C60ADC9826,
        GROUP_NAME,
        "count_rust_item_id_s_n_b34a01c60adc9826"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b34a01c60adc9826)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b34a01c60adc9826)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b34a01c60adc9826)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b34a01c60adc9826)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b34a01c60adc9826)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b34a01c60adc9826)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b34a01c60adc9826)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b34a01c60adc9826)]
    #[bench::space_run(args = (8usize), setup = setup_native_b34a01c60adc9826)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b34a01c60adc9826)]
    #[bench::alternating(args = (10usize), setup = setup_native_b34a01c60adc9826)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b34a01c60adc9826)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b34a01c60adc9826)]
    fn native_b34a01c60adc9826(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b34a01c60adc9826"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b34a01c60adc9826(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B34A01C60ADC9826,
        GROUP_NAME,
        "count_rust_item_id_s_n_b34a01c60adc9826"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b34a01c60adc9826)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b34a01c60adc9826)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b34a01c60adc9826)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b34a01c60adc9826)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b34a01c60adc9826)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b34a01c60adc9826)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b34a01c60adc9826)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b34a01c60adc9826)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b34a01c60adc9826)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b34a01c60adc9826)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b34a01c60adc9826)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b34a01c60adc9826)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b34a01c60adc9826)]
    fn reference_b34a01c60adc9826(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b34a01c60adc9826"
        );
        std::hint::black_box(result)
    }
    fn setup_native_62a5a74cb576f5ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_62A5A74CB576F5EF,
        GROUP_NAME,
        "count_rust_s_tool_call_s_62a5a74cb576f5ef"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_62a5a74cb576f5ef)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_62a5a74cb576f5ef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_62a5a74cb576f5ef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_62a5a74cb576f5ef)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_62a5a74cb576f5ef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_62a5a74cb576f5ef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_62a5a74cb576f5ef)]
    #[bench::zero_run(args = (7usize), setup = setup_native_62a5a74cb576f5ef)]
    #[bench::space_run(args = (8usize), setup = setup_native_62a5a74cb576f5ef)]
    #[bench::newline_run(args = (9usize), setup = setup_native_62a5a74cb576f5ef)]
    #[bench::alternating(args = (10usize), setup = setup_native_62a5a74cb576f5ef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_62a5a74cb576f5ef)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_62a5a74cb576f5ef)]
    fn native_62a5a74cb576f5ef(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_62a5a74cb576f5ef"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_62a5a74cb576f5ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_62A5A74CB576F5EF,
        GROUP_NAME,
        "count_rust_s_tool_call_s_62a5a74cb576f5ef"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_62a5a74cb576f5ef)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_62a5a74cb576f5ef)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_62a5a74cb576f5ef)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_62a5a74cb576f5ef)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_62a5a74cb576f5ef)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_62a5a74cb576f5ef)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_62a5a74cb576f5ef)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_62a5a74cb576f5ef)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_62a5a74cb576f5ef)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_62a5a74cb576f5ef)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_62a5a74cb576f5ef)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_62a5a74cb576f5ef)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_62a5a74cb576f5ef)]
    fn reference_62a5a74cb576f5ef(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_62a5a74cb576f5ef"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d8c2a39e9d6b5794(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_D8C2A39E9D6B5794, GROUP_NAME, "count_rust_s_d8c2a39e9d6b5794")]
    #[bench::empty(args = (0usize), setup = setup_native_d8c2a39e9d6b5794)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d8c2a39e9d6b5794)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d8c2a39e9d6b5794)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d8c2a39e9d6b5794)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d8c2a39e9d6b5794)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d8c2a39e9d6b5794)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d8c2a39e9d6b5794)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d8c2a39e9d6b5794)]
    #[bench::space_run(args = (8usize), setup = setup_native_d8c2a39e9d6b5794)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d8c2a39e9d6b5794)]
    #[bench::alternating(args = (10usize), setup = setup_native_d8c2a39e9d6b5794)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d8c2a39e9d6b5794)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d8c2a39e9d6b5794)]
    fn native_d8c2a39e9d6b5794(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d8c2a39e9d6b5794"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d8c2a39e9d6b5794(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D8C2A39E9D6B5794,
        GROUP_NAME,
        "count_rust_s_d8c2a39e9d6b5794"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d8c2a39e9d6b5794)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d8c2a39e9d6b5794)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d8c2a39e9d6b5794)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d8c2a39e9d6b5794)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d8c2a39e9d6b5794)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d8c2a39e9d6b5794)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d8c2a39e9d6b5794)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d8c2a39e9d6b5794)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d8c2a39e9d6b5794)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d8c2a39e9d6b5794)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d8c2a39e9d6b5794)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d8c2a39e9d6b5794)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d8c2a39e9d6b5794)]
    fn reference_d8c2a39e9d6b5794(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d8c2a39e9d6b5794"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dcb40881e08b5856(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_DCB40881E08B5856, GROUP_NAME, "count_rust_ban_dcb40881e08b5856")]
    #[bench::empty(args = (0usize), setup = setup_native_dcb40881e08b5856)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dcb40881e08b5856)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dcb40881e08b5856)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dcb40881e08b5856)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dcb40881e08b5856)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dcb40881e08b5856)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dcb40881e08b5856)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dcb40881e08b5856)]
    #[bench::space_run(args = (8usize), setup = setup_native_dcb40881e08b5856)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dcb40881e08b5856)]
    #[bench::alternating(args = (10usize), setup = setup_native_dcb40881e08b5856)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dcb40881e08b5856)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dcb40881e08b5856)]
    fn native_dcb40881e08b5856(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dcb40881e08b5856"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dcb40881e08b5856(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DCB40881E08B5856,
        GROUP_NAME,
        "count_rust_ban_dcb40881e08b5856"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dcb40881e08b5856)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dcb40881e08b5856)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dcb40881e08b5856)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dcb40881e08b5856)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dcb40881e08b5856)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dcb40881e08b5856)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dcb40881e08b5856)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dcb40881e08b5856)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dcb40881e08b5856)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dcb40881e08b5856)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dcb40881e08b5856)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dcb40881e08b5856)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dcb40881e08b5856)]
    fn reference_dcb40881e08b5856(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dcb40881e08b5856"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f677afa4580bfb84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_F677AFA4580BFB84, GROUP_NAME, "count_rust_app_f677afa4580bfb84")]
    #[bench::empty(args = (0usize), setup = setup_native_f677afa4580bfb84)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f677afa4580bfb84)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f677afa4580bfb84)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f677afa4580bfb84)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f677afa4580bfb84)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f677afa4580bfb84)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f677afa4580bfb84)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f677afa4580bfb84)]
    #[bench::space_run(args = (8usize), setup = setup_native_f677afa4580bfb84)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f677afa4580bfb84)]
    #[bench::alternating(args = (10usize), setup = setup_native_f677afa4580bfb84)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f677afa4580bfb84)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f677afa4580bfb84)]
    fn native_f677afa4580bfb84(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f677afa4580bfb84"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f677afa4580bfb84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F677AFA4580BFB84,
        GROUP_NAME,
        "count_rust_app_f677afa4580bfb84"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f677afa4580bfb84)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f677afa4580bfb84)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f677afa4580bfb84)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f677afa4580bfb84)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f677afa4580bfb84)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f677afa4580bfb84)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f677afa4580bfb84)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f677afa4580bfb84)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f677afa4580bfb84)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f677afa4580bfb84)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f677afa4580bfb84)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f677afa4580bfb84)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f677afa4580bfb84)]
    fn reference_f677afa4580bfb84(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f677afa4580bfb84"
        );
        std::hint::black_box(result)
    }
    fn setup_native_11ffc1866b916d45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_11FFC1866B916D45,
        GROUP_NAME,
        "count_rust_url_s_s_11ffc1866b916d45"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_11ffc1866b916d45)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_11ffc1866b916d45)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_11ffc1866b916d45)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_11ffc1866b916d45)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_11ffc1866b916d45)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_11ffc1866b916d45)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_11ffc1866b916d45)]
    #[bench::zero_run(args = (7usize), setup = setup_native_11ffc1866b916d45)]
    #[bench::space_run(args = (8usize), setup = setup_native_11ffc1866b916d45)]
    #[bench::newline_run(args = (9usize), setup = setup_native_11ffc1866b916d45)]
    #[bench::alternating(args = (10usize), setup = setup_native_11ffc1866b916d45)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_11ffc1866b916d45)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_11ffc1866b916d45)]
    fn native_11ffc1866b916d45(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_11ffc1866b916d45"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_11ffc1866b916d45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_11FFC1866B916D45,
        GROUP_NAME,
        "count_rust_url_s_s_11ffc1866b916d45"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_11ffc1866b916d45)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_11ffc1866b916d45)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_11ffc1866b916d45)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_11ffc1866b916d45)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_11ffc1866b916d45)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_11ffc1866b916d45)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_11ffc1866b916d45)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_11ffc1866b916d45)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_11ffc1866b916d45)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_11ffc1866b916d45)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_11ffc1866b916d45)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_11ffc1866b916d45)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_11ffc1866b916d45)]
    fn reference_11ffc1866b916d45(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_11ffc1866b916d45"
        );
        std::hint::black_box(result)
    }
    fn setup_native_99cc5a3c51f36de7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_99CC5A3C51F36DE7,
        GROUP_NAME,
        "count_rust_mode_99cc5a3c51f36de7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_99cc5a3c51f36de7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_99cc5a3c51f36de7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_99cc5a3c51f36de7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_99cc5a3c51f36de7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_99cc5a3c51f36de7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_99cc5a3c51f36de7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_99cc5a3c51f36de7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_99cc5a3c51f36de7)]
    #[bench::space_run(args = (8usize), setup = setup_native_99cc5a3c51f36de7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_99cc5a3c51f36de7)]
    #[bench::alternating(args = (10usize), setup = setup_native_99cc5a3c51f36de7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_99cc5a3c51f36de7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_99cc5a3c51f36de7)]
    fn native_99cc5a3c51f36de7(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_99cc5a3c51f36de7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_99cc5a3c51f36de7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_99CC5A3C51F36DE7,
        GROUP_NAME,
        "count_rust_mode_99cc5a3c51f36de7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_99cc5a3c51f36de7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_99cc5a3c51f36de7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_99cc5a3c51f36de7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_99cc5a3c51f36de7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_99cc5a3c51f36de7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_99cc5a3c51f36de7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_99cc5a3c51f36de7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_99cc5a3c51f36de7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_99cc5a3c51f36de7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_99cc5a3c51f36de7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_99cc5a3c51f36de7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_99cc5a3c51f36de7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_99cc5a3c51f36de7)]
    fn reference_99cc5a3c51f36de7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_99cc5a3c51f36de7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5fb94730e51b0019(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5FB94730E51B0019,
        GROUP_NAME,
        "count_rust_n_skills_system_n_5fb94730e51b0019"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5fb94730e51b0019)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5fb94730e51b0019)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5fb94730e51b0019)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5fb94730e51b0019)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5fb94730e51b0019)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5fb94730e51b0019)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5fb94730e51b0019)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5fb94730e51b0019)]
    #[bench::space_run(args = (8usize), setup = setup_native_5fb94730e51b0019)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5fb94730e51b0019)]
    #[bench::alternating(args = (10usize), setup = setup_native_5fb94730e51b0019)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5fb94730e51b0019)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5fb94730e51b0019)]
    fn native_5fb94730e51b0019(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5fb94730e51b0019"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5fb94730e51b0019(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5FB94730E51B0019,
        GROUP_NAME,
        "count_rust_n_skills_system_n_5fb94730e51b0019"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5fb94730e51b0019)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5fb94730e51b0019)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5fb94730e51b0019)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5fb94730e51b0019)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5fb94730e51b0019)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5fb94730e51b0019)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5fb94730e51b0019)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5fb94730e51b0019)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5fb94730e51b0019)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5fb94730e51b0019)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5fb94730e51b0019)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5fb94730e51b0019)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5fb94730e51b0019)]
    fn reference_5fb94730e51b0019(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5fb94730e51b0019"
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
                criterion::BenchmarkId::new(NATIVE_6036712BE4281D32.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6036712be4281d32(regime);
                    bencher.iter(|| native_6036712be4281d32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6036712BE4281D32.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6036712be4281d32(regime);
                    bencher.iter(|| reference_6036712be4281d32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A6DD8D8A8A70034F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a6dd8d8a8a70034f(regime);
                    bencher.iter(|| native_a6dd8d8a8a70034f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A6DD8D8A8A70034F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a6dd8d8a8a70034f(regime);
                    bencher.iter(|| reference_a6dd8d8a8a70034f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CEC6799300BC35E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cec6799300bc35e3(regime);
                    bencher.iter(|| native_cec6799300bc35e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CEC6799300BC35E3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cec6799300bc35e3(regime);
                    bencher.iter(|| reference_cec6799300bc35e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FA43FE8AD415C090.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fa43fe8ad415c090(regime);
                    bencher.iter(|| native_fa43fe8ad415c090(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA43FE8AD415C090.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa43fe8ad415c090(regime);
                    bencher.iter(|| reference_fa43fe8ad415c090(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AD5546BE0E31180E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ad5546be0e31180e(regime);
                    bencher.iter(|| native_ad5546be0e31180e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD5546BE0E31180E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad5546be0e31180e(regime);
                    bencher.iter(|| reference_ad5546be0e31180e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BA43F3080B75D977.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ba43f3080b75d977(regime);
                    bencher.iter(|| native_ba43f3080b75d977(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BA43F3080B75D977.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ba43f3080b75d977(regime);
                    bencher.iter(|| reference_ba43f3080b75d977(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D4BB447CAB382611.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d4bb447cab382611(regime);
                    bencher.iter(|| native_d4bb447cab382611(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D4BB447CAB382611.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d4bb447cab382611(regime);
                    bencher.iter(|| reference_d4bb447cab382611(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A09997B8A99F1D20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a09997b8a99f1d20(regime);
                    bencher.iter(|| native_a09997b8a99f1d20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A09997B8A99F1D20.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a09997b8a99f1d20(regime);
                    bencher.iter(|| reference_a09997b8a99f1d20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_652ED273F49DB275.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_652ed273f49db275(regime);
                    bencher.iter(|| native_652ed273f49db275(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_652ED273F49DB275.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_652ed273f49db275(regime);
                    bencher.iter(|| reference_652ed273f49db275(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D296D1810791405D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d296d1810791405d(regime);
                    bencher.iter(|| native_d296d1810791405d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D296D1810791405D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d296d1810791405d(regime);
                    bencher.iter(|| reference_d296d1810791405d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F9CD1C4B973219ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f9cd1c4b973219ed(regime);
                    bencher.iter(|| native_f9cd1c4b973219ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F9CD1C4B973219ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f9cd1c4b973219ed(regime);
                    bencher.iter(|| reference_f9cd1c4b973219ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F446453F907ACB63.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f446453f907acb63(regime);
                    bencher.iter(|| native_f446453f907acb63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F446453F907ACB63.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f446453f907acb63(regime);
                    bencher.iter(|| reference_f446453f907acb63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_926118E92A954900.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_926118e92a954900(regime);
                    bencher.iter(|| native_926118e92a954900(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_926118E92A954900.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_926118e92a954900(regime);
                    bencher.iter(|| reference_926118e92a954900(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_43BE7173F98982E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_43be7173f98982e6(regime);
                    bencher.iter(|| native_43be7173f98982e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_43BE7173F98982E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_43be7173f98982e6(regime);
                    bencher.iter(|| reference_43be7173f98982e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1BE121CCA8622858.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1be121cca8622858(regime);
                    bencher.iter(|| native_1be121cca8622858(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1BE121CCA8622858.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1be121cca8622858(regime);
                    bencher.iter(|| reference_1be121cca8622858(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A8FA37368BA94310.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a8fa37368ba94310(regime);
                    bencher.iter(|| native_a8fa37368ba94310(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A8FA37368BA94310.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a8fa37368ba94310(regime);
                    bencher.iter(|| reference_a8fa37368ba94310(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1F159CD782CBAC37.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1f159cd782cbac37(regime);
                    bencher.iter(|| native_1f159cd782cbac37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1F159CD782CBAC37.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1f159cd782cbac37(regime);
                    bencher.iter(|| reference_1f159cd782cbac37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8B4D35938866F475.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8b4d35938866f475(regime);
                    bencher.iter(|| native_8b4d35938866f475(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8B4D35938866F475.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8b4d35938866f475(regime);
                    bencher.iter(|| reference_8b4d35938866f475(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B89F6EED6B28B4A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b89f6eed6b28b4a4(regime);
                    bencher.iter(|| native_b89f6eed6b28b4a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B89F6EED6B28B4A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b89f6eed6b28b4a4(regime);
                    bencher.iter(|| reference_b89f6eed6b28b4a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E42C1CDE05993E57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e42c1cde05993e57(regime);
                    bencher.iter(|| native_e42c1cde05993e57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E42C1CDE05993E57.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e42c1cde05993e57(regime);
                    bencher.iter(|| reference_e42c1cde05993e57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_59299C030C9E8A94.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_59299c030c9e8a94(regime);
                    bencher.iter(|| native_59299c030c9e8a94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_59299C030C9E8A94.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_59299c030c9e8a94(regime);
                    bencher.iter(|| reference_59299c030c9e8a94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_56D89856D8F5208D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_56d89856d8f5208d(regime);
                    bencher.iter(|| native_56d89856d8f5208d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_56D89856D8F5208D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_56d89856d8f5208d(regime);
                    bencher.iter(|| reference_56d89856d8f5208d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2DA0B8FB0BAFEAF8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2da0b8fb0bafeaf8(regime);
                    bencher.iter(|| native_2da0b8fb0bafeaf8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2DA0B8FB0BAFEAF8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2da0b8fb0bafeaf8(regime);
                    bencher.iter(|| reference_2da0b8fb0bafeaf8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4CAF0309C952E35C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4caf0309c952e35c(regime);
                    bencher.iter(|| native_4caf0309c952e35c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4CAF0309C952E35C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4caf0309c952e35c(regime);
                    bencher.iter(|| reference_4caf0309c952e35c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B34A01C60ADC9826.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b34a01c60adc9826(regime);
                    bencher.iter(|| native_b34a01c60adc9826(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B34A01C60ADC9826.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b34a01c60adc9826(regime);
                    bencher.iter(|| reference_b34a01c60adc9826(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_62A5A74CB576F5EF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_62a5a74cb576f5ef(regime);
                    bencher.iter(|| native_62a5a74cb576f5ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_62A5A74CB576F5EF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_62a5a74cb576f5ef(regime);
                    bencher.iter(|| reference_62a5a74cb576f5ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D8C2A39E9D6B5794.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d8c2a39e9d6b5794(regime);
                    bencher.iter(|| native_d8c2a39e9d6b5794(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D8C2A39E9D6B5794.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d8c2a39e9d6b5794(regime);
                    bencher.iter(|| reference_d8c2a39e9d6b5794(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DCB40881E08B5856.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dcb40881e08b5856(regime);
                    bencher.iter(|| native_dcb40881e08b5856(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DCB40881E08B5856.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dcb40881e08b5856(regime);
                    bencher.iter(|| reference_dcb40881e08b5856(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F677AFA4580BFB84.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f677afa4580bfb84(regime);
                    bencher.iter(|| native_f677afa4580bfb84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F677AFA4580BFB84.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f677afa4580bfb84(regime);
                    bencher.iter(|| reference_f677afa4580bfb84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_11FFC1866B916D45.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_11ffc1866b916d45(regime);
                    bencher.iter(|| native_11ffc1866b916d45(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_11FFC1866B916D45.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_11ffc1866b916d45(regime);
                    bencher.iter(|| reference_11ffc1866b916d45(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_99CC5A3C51F36DE7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_99cc5a3c51f36de7(regime);
                    bencher.iter(|| native_99cc5a3c51f36de7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_99CC5A3C51F36DE7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_99cc5a3c51f36de7(regime);
                    bencher.iter(|| reference_99cc5a3c51f36de7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5FB94730E51B0019.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5fb94730e51b0019(regime);
                    bencher.iter(|| native_5fb94730e51b0019(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5FB94730E51B0019.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5fb94730e51b0019(regime);
                    bencher.iter(|| reference_5fb94730e51b0019(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_6036712BE4281D32 , REFERENCE_6036712BE4281D32 , NATIVE_A6DD8D8A8A70034F , REFERENCE_A6DD8D8A8A70034F , NATIVE_CEC6799300BC35E3 , REFERENCE_CEC6799300BC35E3 , NATIVE_FA43FE8AD415C090 , REFERENCE_FA43FE8AD415C090 , NATIVE_AD5546BE0E31180E , REFERENCE_AD5546BE0E31180E , NATIVE_BA43F3080B75D977 , REFERENCE_BA43F3080B75D977 , NATIVE_D4BB447CAB382611 , REFERENCE_D4BB447CAB382611 , NATIVE_A09997B8A99F1D20 , REFERENCE_A09997B8A99F1D20 , NATIVE_652ED273F49DB275 , REFERENCE_652ED273F49DB275 , NATIVE_D296D1810791405D , REFERENCE_D296D1810791405D , NATIVE_F9CD1C4B973219ED , REFERENCE_F9CD1C4B973219ED , NATIVE_F446453F907ACB63 , REFERENCE_F446453F907ACB63 , NATIVE_926118E92A954900 , REFERENCE_926118E92A954900 , NATIVE_43BE7173F98982E6 , REFERENCE_43BE7173F98982E6 , NATIVE_1BE121CCA8622858 , REFERENCE_1BE121CCA8622858 , NATIVE_A8FA37368BA94310 , REFERENCE_A8FA37368BA94310 , NATIVE_1F159CD782CBAC37 , REFERENCE_1F159CD782CBAC37 , NATIVE_8B4D35938866F475 , REFERENCE_8B4D35938866F475 , NATIVE_B89F6EED6B28B4A4 , REFERENCE_B89F6EED6B28B4A4 , NATIVE_E42C1CDE05993E57 , REFERENCE_E42C1CDE05993E57 , NATIVE_59299C030C9E8A94 , REFERENCE_59299C030C9E8A94 , NATIVE_56D89856D8F5208D , REFERENCE_56D89856D8F5208D , NATIVE_2DA0B8FB0BAFEAF8 , REFERENCE_2DA0B8FB0BAFEAF8 , NATIVE_4CAF0309C952E35C , REFERENCE_4CAF0309C952E35C , NATIVE_B34A01C60ADC9826 , REFERENCE_B34A01C60ADC9826 , NATIVE_62A5A74CB576F5EF , REFERENCE_62A5A74CB576F5EF , NATIVE_D8C2A39E9D6B5794 , REFERENCE_D8C2A39E9D6B5794 , NATIVE_DCB40881E08B5856 , REFERENCE_DCB40881E08B5856 , NATIVE_F677AFA4580BFB84 , REFERENCE_F677AFA4580BFB84 , NATIVE_11FFC1866B916D45 , REFERENCE_11FFC1866B916D45 , NATIVE_99CC5A3C51F36DE7 , REFERENCE_99CC5A3C51F36DE7 , NATIVE_5FB94730E51B0019 , REFERENCE_5FB94730E51B0019] , } , } ,);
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
