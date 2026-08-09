//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_repeat_unicode_008";
regexity::regex!(Native0, "```[^\\n]*\\n(\\d+):", dialect = Rust);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native1, "!\\[[^\\]]*\\]\\(([^)]+)\\)", dialect = Rust);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "project\\([^())]*,version:'(?P<version>[^']+)'[^())]*\\)",
    dialect = Rust
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "<ContentKind[^>]*>([^<]*)<", dialect = Rust);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "&[^;]*;", dialect = Rust);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "sections\"[\\s\\n]*:", dialect = Rust);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "\"uid\":\"[^\"]*\"", dialect = Rust);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native7, "\\\\\\([^)]*\\)", dialect = Rust);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, "&[^;&]*;", dialect = Rust);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "/\\w*\\.sst", dialect = Rust);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Native10, "//\\s*FILE-CONTEXT", dialect = Rust);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "\"version\":\\s*\"[^\"]+\",(\\s+)\"semanticVersion\":\\s*\"[^\"]+\"",
    dialect = Rust
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "<script[^>]*>.*?</script>", dialect = Rust);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "<%\\-\\s*define\\(\\s*([A-Z][A-Z0-9_]*)\\s*\\)\\s*%>",
    dialect = Rust
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "<%\\-\\s*weak\\(\\s*([A-Z][A-Z0-9_]*)\\s*\\)\\s*%>",
    dialect = Rust
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Native15, "//\\s*ZWECK:\\s*(.+)", dialect = Rust);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, "//\\s*STAND:\\s*(.+)", dialect = Rust);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Native17,
    "basePath\\s*\\+\\s*[\"']([^\"']+)[\"']",
    dialect = Rust
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Native18,
    "logoFile\\s*=\\s*(?:\"|')([^\"']+)(?:\"|')",
    dialect = Rust
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Native19, "tool\\s*=>\\s*\"([^\"]+)\"", dialect = Rust);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Native20, "path\\s*:\\s*\\\"([^\\\"]+)\\\"", dialect = Rust);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Native21, "TimeCodeRate\\s*=\\s*\"(\\d+)\"", dialect = Rust);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Native22, "\"path\"\\s*:\\s*\"([^\"]*)\"", dialect = Rust);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Native23, "TimeIn\\s*=\\s*\"([^\"]*)\"", dialect = Rust);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Native24, "scope\\s*=\\s*\"([^\"]*)\"", dialect = Rust);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Native25, "TimeOut\\s*=\\s*\"([^\"]*)\"", dialect = Rust);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Native26, "#\\s*bibliography\\s*\\(", dialect = Rust);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Native27, "<!--\\s*more\\s*-->", dialect = Rust);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Native28,
    "\\([^()]*,\\s*true,\\s*\\[\\('([^']+)'",
    dialect = Rust
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Native29,
    "\\\"version\\\"\\s*:\\s*\\\"[^\\\"]*\\\"",
    dialect = Rust
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Native30,
    "#\\s*cite\\s*\\(\\s*<\\s*([^>]+)\\s*>",
    dialect = Rust
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Native31, "#! *(?:/usr/bin/env )?([^ ]+)", dialect = Rust);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 14866usize,
        id: "6a957370efe4beaf",
        pattern: "```[^\\n]*\\n(\\d+):",
        engine: "Rust regex",
        url: "https://github.com/cephalopod-ai/gosling/blob/3f15b84bd31e1bda9a868f24f001b8078155d623/crates/gosling/src/acp/server.rs#L851",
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
        index: 14841usize,
        id: "ece0ed75b7140351",
        pattern: "!\\[[^\\]]*\\]\\(([^)]+)\\)",
        engine: "Rust regex",
        url: "https://github.com/kawagami/api-server-axum/blob/998c94075871ed5b1d02b8c294ef5ee67f4087fa/backend/src/services/blogs.rs#L40",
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
        index: 13666usize,
        id: "0eb1c035418ce54f",
        pattern: "project\\([^())]*,version:'(?P<version>[^']+)'[^())]*\\)",
        engine: "Rust regex",
        url: "https://github.com/starship/starship/blob/0b48f454da65c147b360c3d7357d16412d00df4c/src/modules/package.rs#L270",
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
        index: 14665usize,
        id: "89a23f95e5e4ae4f",
        pattern: "<ContentKind[^>]*>([^<]*)<",
        engine: "Rust regex",
        url: "https://github.com/PostPerfection/dcpdoctor/blob/175b71cc99861b9da45b38454734f4316d66a93e/rust/crates/dcpdoctor-core/src/validators.rs#L1221",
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
        index: 14173usize,
        id: "104740cc74af993b",
        pattern: "&[^;]*;",
        engine: "Rust regex",
        url: "https://github.com/ruffle-rs/ruffle/blob/f4acf6fa9932952bb56c20c18d27447e473d263f/core/common/src/xml.rs#L15",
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
        index: 14081usize,
        id: "2398928dbf1af2f0",
        pattern: "sections\"[\\s\\n]*:",
        engine: "Rust regex",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/crates/next-core/src/raw_ecmascript_module.rs#L235",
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
        index: 14441usize,
        id: "23b9b7fcf440a8fd",
        pattern: "\"uid\":\"[^\"]*\"",
        engine: "Rust regex",
        url: "https://github.com/chatmail/core/blob/322dd11d99d78cdfb61ac3d0a2f7e40976283864/src/webxdc/webxdc_tests.rs#L899",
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
        index: 14383usize,
        id: "51d10125ed721457",
        pattern: "\\\\\\([^)]*\\)",
        engine: "Rust regex",
        url: "https://github.com/jonathanong/no-mistakes/blob/e691b8cfed84cae682b0713e9299157201cc0557/crates/no-mistakes/src/codebase/swift/source/patterns.rs#L55",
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
        index: 14172usize,
        id: "5db56534c358b49f",
        pattern: "&[^;&]*;",
        engine: "Rust regex",
        url: "https://github.com/ruffle-rs/ruffle/blob/f4acf6fa9932952bb56c20c18d27447e473d263f/core/common/src/xml.rs#L9",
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
        index: 3612usize,
        id: "9b0aead8dfffdb11",
        pattern: "/\\w*\\.sst",
        engine: "Rust regex",
        url: "https://github.com/tikv/tikv/blob/1ef0a1961c2f1647736730dfe72eefd8251ab778/cmd/tikv-ctl/src/main.rs#L1334",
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
        index: 14845usize,
        id: "b3ea379824aa68f8",
        pattern: "//\\s*FILE-CONTEXT",
        engine: "Rust regex",
        url: "https://github.com/tfufuz1/memfuse/blob/92f5eedf115701cde2816eb2d4636010fa815e17/xtask/src/main.rs#L39",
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
        index: 289usize,
        id: "b52e58e8cd6aaa78",
        pattern: "\"version\":\\s*\"[^\"]+\",(\\s+)\"semanticVersion\":\\s*\"[^\"]+\"",
        engine: "Rust regex",
        url: "https://github.com/oxc-project/oxc/blob/d5d3c76cf6ba69c197c3030aa7a18d5bf9f4066c/apps/oxlint/src/tester.rs#L140",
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
        index: 4455usize,
        id: "b15e54362732bf93",
        pattern: "<script[^>]*>.*?</script>",
        engine: "Rust regex",
        url: "https://github.com/medialab/xan/blob/60a89e5e2644400dec0f227f0d75ef3962ef92ed/src/cmd/scrape.rs#L227",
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
        index: 4235usize,
        id: "35b7e6d1fddd3ace",
        pattern: "<%\\-\\s*define\\(\\s*([A-Z][A-Z0-9_]*)\\s*\\)\\s*%>",
        engine: "Rust regex",
        url: "https://github.com/web-infra-dev/rspack/blob/19f07b50cccabb05ec3eae47c79fb4d0a6889d11/crates/rspack_plugin_runtime/src/helpers.rs#L406",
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
        index: 4236usize,
        id: "cd89b2a96b47f7b1",
        pattern: "<%\\-\\s*weak\\(\\s*([A-Z][A-Z0-9_]*)\\s*\\)\\s*%>",
        engine: "Rust regex",
        url: "https://github.com/web-infra-dev/rspack/blob/19f07b50cccabb05ec3eae47c79fb4d0a6889d11/crates/rspack_plugin_runtime/src/helpers.rs#L411",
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
        index: 14847usize,
        id: "127903a49cc60625",
        pattern: "//\\s*ZWECK:\\s*(.+)",
        engine: "Rust regex",
        url: "https://github.com/tfufuz1/memfuse/blob/92f5eedf115701cde2816eb2d4636010fa815e17/xtask/src/main.rs#L41",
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
        index: 14846usize,
        id: "94f58b54c706c0c5",
        pattern: "//\\s*STAND:\\s*(.+)",
        engine: "Rust regex",
        url: "https://github.com/tfufuz1/memfuse/blob/92f5eedf115701cde2816eb2d4636010fa815e17/xtask/src/main.rs#L40",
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
        index: 14562usize,
        id: "4f9a9ef7c11836bf",
        pattern: "basePath\\s*\\+\\s*[\"']([^\"']+)[\"']",
        engine: "Rust regex",
        url: "https://github.com/alexncode/CYOA-Manager/blob/627ec29e5ebed41723adcc87cc986ed61a4205c9/src-tauri/src/commands.rs#L1292",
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
        index: 14418usize,
        id: "d5f276545703727c",
        pattern: "logoFile\\s*=\\s*(?:\"|')([^\"']+)(?:\"|')",
        engine: "Rust regex",
        url: "https://github.com/MrShellad/pilauncher/blob/719f839875d7af2eb813db1702bd4bcf213e9c3c/src-tauri/src/services/instance/mod_manager/icon_storage.rs#L151",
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
        index: 14224usize,
        id: "73eb13407c37d63c",
        pattern: "tool\\s*=>\\s*\"([^\"]+)\"",
        engine: "Rust regex",
        url: "https://github.com/Hmbown/CodeWhale/blob/53cfc37011c2e131c3e1dbd0f0845631b3634f37/crates/core/src/tool_parser.rs#L357",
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
        index: 14382usize,
        id: "b5f4cbc1b6ca01c6",
        pattern: "path\\s*:\\s*\\\"([^\\\"]+)\\\"",
        engine: "Rust regex",
        url: "https://github.com/jonathanong/no-mistakes/blob/e691b8cfed84cae682b0713e9299157201cc0557/crates/no-mistakes/src/codebase/swift/source/patterns.rs#L50",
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
        index: 14678usize,
        id: "e189dfda19aab7b8",
        pattern: "TimeCodeRate\\s*=\\s*\"(\\d+)\"",
        engine: "Rust regex",
        url: "https://github.com/PostPerfection/dcpdoctor/blob/175b71cc99861b9da45b38454734f4316d66a93e/rust/crates/dcpdoctor-core/src/validators.rs#L2839",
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
        index: 14625usize,
        id: "36b5115c8aa5e705",
        pattern: "\"path\"\\s*:\\s*\"([^\"]*)\"",
        engine: "Rust regex",
        url: "https://github.com/MamiyaTakuji2005/DvaDva/blob/32e442fc8933ad02f0e42615562849a8da1f1eb3/server/dvadva-agent/src/tools/file/replace.rs#L478",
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
        index: 14675usize,
        id: "635786d8cb911833",
        pattern: "TimeIn\\s*=\\s*\"([^\"]*)\"",
        engine: "Rust regex",
        url: "https://github.com/PostPerfection/dcpdoctor/blob/175b71cc99861b9da45b38454734f4316d66a93e/rust/crates/dcpdoctor-core/src/validators.rs#L1868",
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
        index: 14661usize,
        id: "7c7ec5129c5d1a83",
        pattern: "scope\\s*=\\s*\"([^\"]*)\"",
        engine: "Rust regex",
        url: "https://github.com/PostPerfection/dcpdoctor/blob/175b71cc99861b9da45b38454734f4316d66a93e/rust/crates/dcpdoctor-core/src/validators.rs#L792",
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
        index: 14676usize,
        id: "8080032b01a1cf94",
        pattern: "TimeOut\\s*=\\s*\"([^\"]*)\"",
        engine: "Rust regex",
        url: "https://github.com/PostPerfection/dcpdoctor/blob/175b71cc99861b9da45b38454734f4316d66a93e/rust/crates/dcpdoctor-core/src/validators.rs#L2081",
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
        index: 14435usize,
        id: "552457b46d7c5d34",
        pattern: "#\\s*bibliography\\s*\\(",
        engine: "Rust regex",
        url: "https://github.com/mohammedbelgoumri/inkycap/blob/ac96e3f299e535c37fc9822a80ec62645db92090/src-tauri/src/typst_pipeline/bibliography.rs#L136",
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
        index: 4218usize,
        id: "6a08613a02b44677",
        pattern: "<!--\\s*more\\s*-->",
        engine: "Rust regex",
        url: "https://github.com/getzola/zola/blob/5835ee8ea605ae7bc6a8dba28f032233a6c00b43/components/markdown/src/markdown.rs#L30",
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
        index: 14267usize,
        id: "720275c194136b20",
        pattern: "\\([^()]*,\\s*true,\\s*\\[\\('([^']+)'",
        engine: "Rust regex",
        url: "https://github.com/rustdesk/rustdesk/blob/03a7fc5992069cc5bc9f7c36b872483dddf4f472/libs/scrap/src/wayland/display.rs#L171",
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
        index: 14409usize,
        id: "bed971898e287583",
        pattern: "\\\"version\\\"\\s*:\\s*\\\"[^\\\"]*\\\"",
        engine: "Rust regex",
        url: "https://github.com/loopflowstudio/loopflow/blob/ee302c4fea7f3ad9b796c00fb148a5d31f3587c5/rust/loopflow/src/ops/release.rs#L2938",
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
        index: 14437usize,
        id: "fe5d7655d15ebb9c",
        pattern: "#\\s*cite\\s*\\(\\s*<\\s*([^>]+)\\s*>",
        engine: "Rust regex",
        url: "https://github.com/mohammedbelgoumri/inkycap/blob/ac96e3f299e535c37fc9822a80ec62645db92090/src-tauri/src/typst_pipeline/bibliography.rs#L858",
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
        index: 301usize,
        id: "d463b0ff274e7525",
        pattern: "#! *(?:/usr/bin/env )?([^ ]+)",
        engine: "Rust regex",
        url: "https://github.com/Wilfred/difftastic/blob/ae8c26ba16c1cd42899c4ebec0cd9cdbc8b5a5eb/src/parse/guess_language.rs#L589",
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
    fn setup_native_6a957370efe4beaf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6A957370EFE4BEAF,
        GROUP_NAME,
        "count_rust_n_n_d_6a957370efe4beaf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6a957370efe4beaf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6a957370efe4beaf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6a957370efe4beaf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6a957370efe4beaf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6a957370efe4beaf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6a957370efe4beaf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6a957370efe4beaf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6a957370efe4beaf)]
    #[bench::space_run(args = (8usize), setup = setup_native_6a957370efe4beaf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6a957370efe4beaf)]
    #[bench::alternating(args = (10usize), setup = setup_native_6a957370efe4beaf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6a957370efe4beaf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6a957370efe4beaf)]
    fn native_6a957370efe4beaf(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6a957370efe4beaf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a957370efe4beaf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A957370EFE4BEAF,
        GROUP_NAME,
        "count_rust_n_n_d_6a957370efe4beaf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a957370efe4beaf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a957370efe4beaf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a957370efe4beaf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a957370efe4beaf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a957370efe4beaf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a957370efe4beaf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a957370efe4beaf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a957370efe4beaf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a957370efe4beaf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a957370efe4beaf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a957370efe4beaf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a957370efe4beaf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a957370efe4beaf)]
    fn reference_6a957370efe4beaf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a957370efe4beaf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ece0ed75b7140351(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ECE0ED75B7140351,
        GROUP_NAME,
        "count_rust_pattern_ece0ed75b7140351"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ece0ed75b7140351)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ece0ed75b7140351)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ece0ed75b7140351)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ece0ed75b7140351)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ece0ed75b7140351)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ece0ed75b7140351)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ece0ed75b7140351)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ece0ed75b7140351)]
    #[bench::space_run(args = (8usize), setup = setup_native_ece0ed75b7140351)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ece0ed75b7140351)]
    #[bench::alternating(args = (10usize), setup = setup_native_ece0ed75b7140351)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ece0ed75b7140351)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ece0ed75b7140351)]
    fn native_ece0ed75b7140351(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ece0ed75b7140351"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ece0ed75b7140351(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ECE0ED75B7140351,
        GROUP_NAME,
        "count_rust_pattern_ece0ed75b7140351"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ece0ed75b7140351)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ece0ed75b7140351)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ece0ed75b7140351)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ece0ed75b7140351)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ece0ed75b7140351)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ece0ed75b7140351)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ece0ed75b7140351)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ece0ed75b7140351)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ece0ed75b7140351)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ece0ed75b7140351)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ece0ed75b7140351)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ece0ed75b7140351)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ece0ed75b7140351)]
    fn reference_ece0ed75b7140351(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ece0ed75b7140351"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0eb1c035418ce54f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0EB1C035418CE54F,
        GROUP_NAME,
        "count_rust_project_version_p_version_0eb1c035418ce54f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0eb1c035418ce54f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0eb1c035418ce54f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0eb1c035418ce54f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0eb1c035418ce54f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0eb1c035418ce54f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0eb1c035418ce54f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0eb1c035418ce54f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0eb1c035418ce54f)]
    #[bench::space_run(args = (8usize), setup = setup_native_0eb1c035418ce54f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0eb1c035418ce54f)]
    #[bench::alternating(args = (10usize), setup = setup_native_0eb1c035418ce54f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0eb1c035418ce54f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0eb1c035418ce54f)]
    fn native_0eb1c035418ce54f(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0eb1c035418ce54f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0eb1c035418ce54f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0EB1C035418CE54F,
        GROUP_NAME,
        "count_rust_project_version_p_version_0eb1c035418ce54f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0eb1c035418ce54f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0eb1c035418ce54f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0eb1c035418ce54f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0eb1c035418ce54f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0eb1c035418ce54f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0eb1c035418ce54f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0eb1c035418ce54f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0eb1c035418ce54f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0eb1c035418ce54f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0eb1c035418ce54f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0eb1c035418ce54f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0eb1c035418ce54f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0eb1c035418ce54f)]
    fn reference_0eb1c035418ce54f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0eb1c035418ce54f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_89a23f95e5e4ae4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_89A23F95E5E4AE4F,
        GROUP_NAME,
        "count_rust_contentkind_89a23f95e5e4ae4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_89a23f95e5e4ae4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_89a23f95e5e4ae4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_89a23f95e5e4ae4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_89a23f95e5e4ae4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_89a23f95e5e4ae4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_89a23f95e5e4ae4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_89a23f95e5e4ae4f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_89a23f95e5e4ae4f)]
    #[bench::space_run(args = (8usize), setup = setup_native_89a23f95e5e4ae4f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_89a23f95e5e4ae4f)]
    #[bench::alternating(args = (10usize), setup = setup_native_89a23f95e5e4ae4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_89a23f95e5e4ae4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_89a23f95e5e4ae4f)]
    fn native_89a23f95e5e4ae4f(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_89a23f95e5e4ae4f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_89a23f95e5e4ae4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_89A23F95E5E4AE4F,
        GROUP_NAME,
        "count_rust_contentkind_89a23f95e5e4ae4f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_89a23f95e5e4ae4f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_89a23f95e5e4ae4f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_89a23f95e5e4ae4f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_89a23f95e5e4ae4f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_89a23f95e5e4ae4f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_89a23f95e5e4ae4f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_89a23f95e5e4ae4f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_89a23f95e5e4ae4f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_89a23f95e5e4ae4f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_89a23f95e5e4ae4f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_89a23f95e5e4ae4f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_89a23f95e5e4ae4f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_89a23f95e5e4ae4f)]
    fn reference_89a23f95e5e4ae4f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_89a23f95e5e4ae4f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_104740cc74af993b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_104740CC74AF993B,
        GROUP_NAME,
        "count_rust_pattern_104740cc74af993b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_104740cc74af993b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_104740cc74af993b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_104740cc74af993b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_104740cc74af993b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_104740cc74af993b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_104740cc74af993b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_104740cc74af993b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_104740cc74af993b)]
    #[bench::space_run(args = (8usize), setup = setup_native_104740cc74af993b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_104740cc74af993b)]
    #[bench::alternating(args = (10usize), setup = setup_native_104740cc74af993b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_104740cc74af993b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_104740cc74af993b)]
    fn native_104740cc74af993b(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_104740cc74af993b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_104740cc74af993b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_104740CC74AF993B,
        GROUP_NAME,
        "count_rust_pattern_104740cc74af993b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_104740cc74af993b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_104740cc74af993b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_104740cc74af993b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_104740cc74af993b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_104740cc74af993b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_104740cc74af993b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_104740cc74af993b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_104740cc74af993b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_104740cc74af993b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_104740cc74af993b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_104740cc74af993b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_104740cc74af993b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_104740cc74af993b)]
    fn reference_104740cc74af993b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_104740cc74af993b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2398928dbf1af2f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2398928DBF1AF2F0,
        GROUP_NAME,
        "count_rust_sections_s_n_2398928dbf1af2f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2398928dbf1af2f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2398928dbf1af2f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2398928dbf1af2f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2398928dbf1af2f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2398928dbf1af2f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2398928dbf1af2f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2398928dbf1af2f0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2398928dbf1af2f0)]
    #[bench::space_run(args = (8usize), setup = setup_native_2398928dbf1af2f0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2398928dbf1af2f0)]
    #[bench::alternating(args = (10usize), setup = setup_native_2398928dbf1af2f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2398928dbf1af2f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2398928dbf1af2f0)]
    fn native_2398928dbf1af2f0(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2398928dbf1af2f0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2398928dbf1af2f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2398928DBF1AF2F0,
        GROUP_NAME,
        "count_rust_sections_s_n_2398928dbf1af2f0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2398928dbf1af2f0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2398928dbf1af2f0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2398928dbf1af2f0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2398928dbf1af2f0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2398928dbf1af2f0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2398928dbf1af2f0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2398928dbf1af2f0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2398928dbf1af2f0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2398928dbf1af2f0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2398928dbf1af2f0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2398928dbf1af2f0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2398928dbf1af2f0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2398928dbf1af2f0)]
    fn reference_2398928dbf1af2f0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2398928dbf1af2f0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_23b9b7fcf440a8fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_23B9B7FCF440A8FD, GROUP_NAME, "count_rust_uid_23b9b7fcf440a8fd")]
    #[bench::empty(args = (0usize), setup = setup_native_23b9b7fcf440a8fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_23b9b7fcf440a8fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_23b9b7fcf440a8fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_23b9b7fcf440a8fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_23b9b7fcf440a8fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_23b9b7fcf440a8fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_23b9b7fcf440a8fd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_23b9b7fcf440a8fd)]
    #[bench::space_run(args = (8usize), setup = setup_native_23b9b7fcf440a8fd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_23b9b7fcf440a8fd)]
    #[bench::alternating(args = (10usize), setup = setup_native_23b9b7fcf440a8fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_23b9b7fcf440a8fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_23b9b7fcf440a8fd)]
    fn native_23b9b7fcf440a8fd(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_23b9b7fcf440a8fd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_23b9b7fcf440a8fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_23B9B7FCF440A8FD,
        GROUP_NAME,
        "count_rust_uid_23b9b7fcf440a8fd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_23b9b7fcf440a8fd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_23b9b7fcf440a8fd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_23b9b7fcf440a8fd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_23b9b7fcf440a8fd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_23b9b7fcf440a8fd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_23b9b7fcf440a8fd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_23b9b7fcf440a8fd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_23b9b7fcf440a8fd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_23b9b7fcf440a8fd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_23b9b7fcf440a8fd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_23b9b7fcf440a8fd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_23b9b7fcf440a8fd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_23b9b7fcf440a8fd)]
    fn reference_23b9b7fcf440a8fd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_23b9b7fcf440a8fd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_51d10125ed721457(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_51D10125ED721457,
        GROUP_NAME,
        "count_rust_pattern_51d10125ed721457"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_51d10125ed721457)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_51d10125ed721457)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_51d10125ed721457)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_51d10125ed721457)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_51d10125ed721457)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_51d10125ed721457)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_51d10125ed721457)]
    #[bench::zero_run(args = (7usize), setup = setup_native_51d10125ed721457)]
    #[bench::space_run(args = (8usize), setup = setup_native_51d10125ed721457)]
    #[bench::newline_run(args = (9usize), setup = setup_native_51d10125ed721457)]
    #[bench::alternating(args = (10usize), setup = setup_native_51d10125ed721457)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_51d10125ed721457)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_51d10125ed721457)]
    fn native_51d10125ed721457(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_51d10125ed721457"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_51d10125ed721457(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_51D10125ED721457,
        GROUP_NAME,
        "count_rust_pattern_51d10125ed721457"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_51d10125ed721457)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_51d10125ed721457)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_51d10125ed721457)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_51d10125ed721457)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_51d10125ed721457)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_51d10125ed721457)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_51d10125ed721457)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_51d10125ed721457)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_51d10125ed721457)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_51d10125ed721457)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_51d10125ed721457)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_51d10125ed721457)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_51d10125ed721457)]
    fn reference_51d10125ed721457(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_51d10125ed721457"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5db56534c358b49f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5DB56534C358B49F,
        GROUP_NAME,
        "count_rust_pattern_5db56534c358b49f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5db56534c358b49f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5db56534c358b49f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5db56534c358b49f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5db56534c358b49f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5db56534c358b49f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5db56534c358b49f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5db56534c358b49f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5db56534c358b49f)]
    #[bench::space_run(args = (8usize), setup = setup_native_5db56534c358b49f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5db56534c358b49f)]
    #[bench::alternating(args = (10usize), setup = setup_native_5db56534c358b49f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5db56534c358b49f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5db56534c358b49f)]
    fn native_5db56534c358b49f(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5db56534c358b49f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5db56534c358b49f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5DB56534C358B49F,
        GROUP_NAME,
        "count_rust_pattern_5db56534c358b49f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5db56534c358b49f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5db56534c358b49f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5db56534c358b49f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5db56534c358b49f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5db56534c358b49f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5db56534c358b49f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5db56534c358b49f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5db56534c358b49f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5db56534c358b49f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5db56534c358b49f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5db56534c358b49f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5db56534c358b49f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5db56534c358b49f)]
    fn reference_5db56534c358b49f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5db56534c358b49f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9b0aead8dfffdb11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9B0AEAD8DFFFDB11,
        GROUP_NAME,
        "count_rust_w_sst_9b0aead8dfffdb11"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9b0aead8dfffdb11)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9b0aead8dfffdb11)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9b0aead8dfffdb11)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9b0aead8dfffdb11)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9b0aead8dfffdb11)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9b0aead8dfffdb11)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9b0aead8dfffdb11)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9b0aead8dfffdb11)]
    #[bench::space_run(args = (8usize), setup = setup_native_9b0aead8dfffdb11)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9b0aead8dfffdb11)]
    #[bench::alternating(args = (10usize), setup = setup_native_9b0aead8dfffdb11)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9b0aead8dfffdb11)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9b0aead8dfffdb11)]
    fn native_9b0aead8dfffdb11(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9b0aead8dfffdb11"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9b0aead8dfffdb11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9B0AEAD8DFFFDB11,
        GROUP_NAME,
        "count_rust_w_sst_9b0aead8dfffdb11"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9b0aead8dfffdb11)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9b0aead8dfffdb11)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9b0aead8dfffdb11)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9b0aead8dfffdb11)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9b0aead8dfffdb11)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9b0aead8dfffdb11)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9b0aead8dfffdb11)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9b0aead8dfffdb11)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9b0aead8dfffdb11)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9b0aead8dfffdb11)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9b0aead8dfffdb11)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9b0aead8dfffdb11)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9b0aead8dfffdb11)]
    fn reference_9b0aead8dfffdb11(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9b0aead8dfffdb11"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b3ea379824aa68f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B3EA379824AA68F8,
        GROUP_NAME,
        "count_rust_s_file_context_b3ea379824aa68f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b3ea379824aa68f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b3ea379824aa68f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b3ea379824aa68f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b3ea379824aa68f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b3ea379824aa68f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b3ea379824aa68f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b3ea379824aa68f8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b3ea379824aa68f8)]
    #[bench::space_run(args = (8usize), setup = setup_native_b3ea379824aa68f8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b3ea379824aa68f8)]
    #[bench::alternating(args = (10usize), setup = setup_native_b3ea379824aa68f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b3ea379824aa68f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b3ea379824aa68f8)]
    fn native_b3ea379824aa68f8(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b3ea379824aa68f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b3ea379824aa68f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B3EA379824AA68F8,
        GROUP_NAME,
        "count_rust_s_file_context_b3ea379824aa68f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b3ea379824aa68f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b3ea379824aa68f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b3ea379824aa68f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b3ea379824aa68f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b3ea379824aa68f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b3ea379824aa68f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b3ea379824aa68f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b3ea379824aa68f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b3ea379824aa68f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b3ea379824aa68f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b3ea379824aa68f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b3ea379824aa68f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b3ea379824aa68f8)]
    fn reference_b3ea379824aa68f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b3ea379824aa68f8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b52e58e8cd6aaa78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B52E58E8CD6AAA78,
        GROUP_NAME,
        "count_rust_version_s_s_semanticversion_b52e58e8cd6aaa78"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b52e58e8cd6aaa78)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b52e58e8cd6aaa78)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b52e58e8cd6aaa78)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b52e58e8cd6aaa78)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b52e58e8cd6aaa78)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b52e58e8cd6aaa78)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b52e58e8cd6aaa78)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b52e58e8cd6aaa78)]
    #[bench::space_run(args = (8usize), setup = setup_native_b52e58e8cd6aaa78)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b52e58e8cd6aaa78)]
    #[bench::alternating(args = (10usize), setup = setup_native_b52e58e8cd6aaa78)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b52e58e8cd6aaa78)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b52e58e8cd6aaa78)]
    fn native_b52e58e8cd6aaa78(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b52e58e8cd6aaa78"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b52e58e8cd6aaa78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B52E58E8CD6AAA78,
        GROUP_NAME,
        "count_rust_version_s_s_semanticversion_b52e58e8cd6aaa78"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b52e58e8cd6aaa78)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b52e58e8cd6aaa78)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b52e58e8cd6aaa78)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b52e58e8cd6aaa78)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b52e58e8cd6aaa78)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b52e58e8cd6aaa78)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b52e58e8cd6aaa78)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b52e58e8cd6aaa78)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b52e58e8cd6aaa78)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b52e58e8cd6aaa78)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b52e58e8cd6aaa78)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b52e58e8cd6aaa78)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b52e58e8cd6aaa78)]
    fn reference_b52e58e8cd6aaa78(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b52e58e8cd6aaa78"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b15e54362732bf93(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B15E54362732BF93,
        GROUP_NAME,
        "count_rust_script_script_b15e54362732bf93"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b15e54362732bf93)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b15e54362732bf93)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b15e54362732bf93)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b15e54362732bf93)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b15e54362732bf93)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b15e54362732bf93)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b15e54362732bf93)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b15e54362732bf93)]
    #[bench::space_run(args = (8usize), setup = setup_native_b15e54362732bf93)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b15e54362732bf93)]
    #[bench::alternating(args = (10usize), setup = setup_native_b15e54362732bf93)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b15e54362732bf93)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b15e54362732bf93)]
    fn native_b15e54362732bf93(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b15e54362732bf93"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b15e54362732bf93(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B15E54362732BF93,
        GROUP_NAME,
        "count_rust_script_script_b15e54362732bf93"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b15e54362732bf93)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b15e54362732bf93)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b15e54362732bf93)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b15e54362732bf93)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b15e54362732bf93)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b15e54362732bf93)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b15e54362732bf93)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b15e54362732bf93)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b15e54362732bf93)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b15e54362732bf93)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b15e54362732bf93)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b15e54362732bf93)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b15e54362732bf93)]
    fn reference_b15e54362732bf93(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b15e54362732bf93"
        );
        std::hint::black_box(result)
    }
    fn setup_native_35b7e6d1fddd3ace(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_35B7E6D1FDDD3ACE,
        GROUP_NAME,
        "count_rust_s_define_s_a_35b7e6d1fddd3ace"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_35b7e6d1fddd3ace)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_35b7e6d1fddd3ace)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_35b7e6d1fddd3ace)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_35b7e6d1fddd3ace)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_35b7e6d1fddd3ace)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_35b7e6d1fddd3ace)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_35b7e6d1fddd3ace)]
    #[bench::zero_run(args = (7usize), setup = setup_native_35b7e6d1fddd3ace)]
    #[bench::space_run(args = (8usize), setup = setup_native_35b7e6d1fddd3ace)]
    #[bench::newline_run(args = (9usize), setup = setup_native_35b7e6d1fddd3ace)]
    #[bench::alternating(args = (10usize), setup = setup_native_35b7e6d1fddd3ace)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_35b7e6d1fddd3ace)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_35b7e6d1fddd3ace)]
    fn native_35b7e6d1fddd3ace(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_35b7e6d1fddd3ace"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_35b7e6d1fddd3ace(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_35B7E6D1FDDD3ACE,
        GROUP_NAME,
        "count_rust_s_define_s_a_35b7e6d1fddd3ace"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_35b7e6d1fddd3ace)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_35b7e6d1fddd3ace)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_35b7e6d1fddd3ace)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_35b7e6d1fddd3ace)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_35b7e6d1fddd3ace)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_35b7e6d1fddd3ace)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_35b7e6d1fddd3ace)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_35b7e6d1fddd3ace)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_35b7e6d1fddd3ace)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_35b7e6d1fddd3ace)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_35b7e6d1fddd3ace)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_35b7e6d1fddd3ace)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_35b7e6d1fddd3ace)]
    fn reference_35b7e6d1fddd3ace(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_35b7e6d1fddd3ace"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cd89b2a96b47f7b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CD89B2A96B47F7B1,
        GROUP_NAME,
        "count_rust_s_weak_s_a_cd89b2a96b47f7b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cd89b2a96b47f7b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cd89b2a96b47f7b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cd89b2a96b47f7b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cd89b2a96b47f7b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cd89b2a96b47f7b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cd89b2a96b47f7b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cd89b2a96b47f7b1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cd89b2a96b47f7b1)]
    #[bench::space_run(args = (8usize), setup = setup_native_cd89b2a96b47f7b1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cd89b2a96b47f7b1)]
    #[bench::alternating(args = (10usize), setup = setup_native_cd89b2a96b47f7b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cd89b2a96b47f7b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cd89b2a96b47f7b1)]
    fn native_cd89b2a96b47f7b1(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cd89b2a96b47f7b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cd89b2a96b47f7b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CD89B2A96B47F7B1,
        GROUP_NAME,
        "count_rust_s_weak_s_a_cd89b2a96b47f7b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cd89b2a96b47f7b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cd89b2a96b47f7b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cd89b2a96b47f7b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cd89b2a96b47f7b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cd89b2a96b47f7b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cd89b2a96b47f7b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cd89b2a96b47f7b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cd89b2a96b47f7b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cd89b2a96b47f7b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cd89b2a96b47f7b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cd89b2a96b47f7b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cd89b2a96b47f7b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cd89b2a96b47f7b1)]
    fn reference_cd89b2a96b47f7b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cd89b2a96b47f7b1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_127903a49cc60625(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_127903A49CC60625,
        GROUP_NAME,
        "count_rust_s_zweck_s_127903a49cc60625"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_127903a49cc60625)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_127903a49cc60625)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_127903a49cc60625)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_127903a49cc60625)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_127903a49cc60625)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_127903a49cc60625)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_127903a49cc60625)]
    #[bench::zero_run(args = (7usize), setup = setup_native_127903a49cc60625)]
    #[bench::space_run(args = (8usize), setup = setup_native_127903a49cc60625)]
    #[bench::newline_run(args = (9usize), setup = setup_native_127903a49cc60625)]
    #[bench::alternating(args = (10usize), setup = setup_native_127903a49cc60625)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_127903a49cc60625)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_127903a49cc60625)]
    fn native_127903a49cc60625(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_127903a49cc60625"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_127903a49cc60625(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_127903A49CC60625,
        GROUP_NAME,
        "count_rust_s_zweck_s_127903a49cc60625"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_127903a49cc60625)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_127903a49cc60625)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_127903a49cc60625)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_127903a49cc60625)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_127903a49cc60625)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_127903a49cc60625)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_127903a49cc60625)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_127903a49cc60625)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_127903a49cc60625)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_127903a49cc60625)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_127903a49cc60625)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_127903a49cc60625)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_127903a49cc60625)]
    fn reference_127903a49cc60625(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_127903a49cc60625"
        );
        std::hint::black_box(result)
    }
    fn setup_native_94f58b54c706c0c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_94F58B54C706C0C5,
        GROUP_NAME,
        "count_rust_s_stand_s_94f58b54c706c0c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_94f58b54c706c0c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_94f58b54c706c0c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_94f58b54c706c0c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_94f58b54c706c0c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_94f58b54c706c0c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_94f58b54c706c0c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_94f58b54c706c0c5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_94f58b54c706c0c5)]
    #[bench::space_run(args = (8usize), setup = setup_native_94f58b54c706c0c5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_94f58b54c706c0c5)]
    #[bench::alternating(args = (10usize), setup = setup_native_94f58b54c706c0c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_94f58b54c706c0c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_94f58b54c706c0c5)]
    fn native_94f58b54c706c0c5(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_94f58b54c706c0c5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_94f58b54c706c0c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_94F58B54C706C0C5,
        GROUP_NAME,
        "count_rust_s_stand_s_94f58b54c706c0c5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_94f58b54c706c0c5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_94f58b54c706c0c5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_94f58b54c706c0c5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_94f58b54c706c0c5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_94f58b54c706c0c5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_94f58b54c706c0c5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_94f58b54c706c0c5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_94f58b54c706c0c5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_94f58b54c706c0c5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_94f58b54c706c0c5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_94f58b54c706c0c5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_94f58b54c706c0c5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_94f58b54c706c0c5)]
    fn reference_94f58b54c706c0c5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_94f58b54c706c0c5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4f9a9ef7c11836bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4F9A9EF7C11836BF,
        GROUP_NAME,
        "count_rust_basepath_s_s_4f9a9ef7c11836bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4f9a9ef7c11836bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4f9a9ef7c11836bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4f9a9ef7c11836bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4f9a9ef7c11836bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4f9a9ef7c11836bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4f9a9ef7c11836bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4f9a9ef7c11836bf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4f9a9ef7c11836bf)]
    #[bench::space_run(args = (8usize), setup = setup_native_4f9a9ef7c11836bf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4f9a9ef7c11836bf)]
    #[bench::alternating(args = (10usize), setup = setup_native_4f9a9ef7c11836bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4f9a9ef7c11836bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4f9a9ef7c11836bf)]
    fn native_4f9a9ef7c11836bf(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4f9a9ef7c11836bf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4f9a9ef7c11836bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4F9A9EF7C11836BF,
        GROUP_NAME,
        "count_rust_basepath_s_s_4f9a9ef7c11836bf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4f9a9ef7c11836bf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4f9a9ef7c11836bf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4f9a9ef7c11836bf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4f9a9ef7c11836bf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4f9a9ef7c11836bf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4f9a9ef7c11836bf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4f9a9ef7c11836bf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4f9a9ef7c11836bf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4f9a9ef7c11836bf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4f9a9ef7c11836bf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4f9a9ef7c11836bf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4f9a9ef7c11836bf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4f9a9ef7c11836bf)]
    fn reference_4f9a9ef7c11836bf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4f9a9ef7c11836bf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d5f276545703727c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D5F276545703727C,
        GROUP_NAME,
        "count_rust_logofile_s_s_d5f276545703727c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d5f276545703727c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d5f276545703727c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d5f276545703727c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d5f276545703727c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d5f276545703727c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d5f276545703727c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d5f276545703727c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d5f276545703727c)]
    #[bench::space_run(args = (8usize), setup = setup_native_d5f276545703727c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d5f276545703727c)]
    #[bench::alternating(args = (10usize), setup = setup_native_d5f276545703727c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d5f276545703727c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d5f276545703727c)]
    fn native_d5f276545703727c(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d5f276545703727c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d5f276545703727c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D5F276545703727C,
        GROUP_NAME,
        "count_rust_logofile_s_s_d5f276545703727c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d5f276545703727c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d5f276545703727c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d5f276545703727c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d5f276545703727c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d5f276545703727c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d5f276545703727c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d5f276545703727c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d5f276545703727c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d5f276545703727c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d5f276545703727c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d5f276545703727c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d5f276545703727c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d5f276545703727c)]
    fn reference_d5f276545703727c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d5f276545703727c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_73eb13407c37d63c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_73EB13407C37D63C,
        GROUP_NAME,
        "count_rust_tool_s_s_73eb13407c37d63c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_73eb13407c37d63c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_73eb13407c37d63c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_73eb13407c37d63c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_73eb13407c37d63c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_73eb13407c37d63c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_73eb13407c37d63c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_73eb13407c37d63c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_73eb13407c37d63c)]
    #[bench::space_run(args = (8usize), setup = setup_native_73eb13407c37d63c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_73eb13407c37d63c)]
    #[bench::alternating(args = (10usize), setup = setup_native_73eb13407c37d63c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_73eb13407c37d63c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_73eb13407c37d63c)]
    fn native_73eb13407c37d63c(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_73eb13407c37d63c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_73eb13407c37d63c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_73EB13407C37D63C,
        GROUP_NAME,
        "count_rust_tool_s_s_73eb13407c37d63c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_73eb13407c37d63c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_73eb13407c37d63c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_73eb13407c37d63c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_73eb13407c37d63c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_73eb13407c37d63c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_73eb13407c37d63c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_73eb13407c37d63c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_73eb13407c37d63c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_73eb13407c37d63c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_73eb13407c37d63c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_73eb13407c37d63c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_73eb13407c37d63c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_73eb13407c37d63c)]
    fn reference_73eb13407c37d63c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_73eb13407c37d63c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b5f4cbc1b6ca01c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B5F4CBC1B6CA01C6,
        GROUP_NAME,
        "count_rust_path_s_s_b5f4cbc1b6ca01c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b5f4cbc1b6ca01c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b5f4cbc1b6ca01c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b5f4cbc1b6ca01c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b5f4cbc1b6ca01c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b5f4cbc1b6ca01c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b5f4cbc1b6ca01c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b5f4cbc1b6ca01c6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b5f4cbc1b6ca01c6)]
    #[bench::space_run(args = (8usize), setup = setup_native_b5f4cbc1b6ca01c6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b5f4cbc1b6ca01c6)]
    #[bench::alternating(args = (10usize), setup = setup_native_b5f4cbc1b6ca01c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b5f4cbc1b6ca01c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b5f4cbc1b6ca01c6)]
    fn native_b5f4cbc1b6ca01c6(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b5f4cbc1b6ca01c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b5f4cbc1b6ca01c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B5F4CBC1B6CA01C6,
        GROUP_NAME,
        "count_rust_path_s_s_b5f4cbc1b6ca01c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b5f4cbc1b6ca01c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b5f4cbc1b6ca01c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b5f4cbc1b6ca01c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b5f4cbc1b6ca01c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b5f4cbc1b6ca01c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b5f4cbc1b6ca01c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b5f4cbc1b6ca01c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b5f4cbc1b6ca01c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b5f4cbc1b6ca01c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b5f4cbc1b6ca01c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b5f4cbc1b6ca01c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b5f4cbc1b6ca01c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b5f4cbc1b6ca01c6)]
    fn reference_b5f4cbc1b6ca01c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b5f4cbc1b6ca01c6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e189dfda19aab7b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E189DFDA19AAB7B8,
        GROUP_NAME,
        "count_rust_timecoderate_s_s_d_e189dfda19aab7b8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e189dfda19aab7b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e189dfda19aab7b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e189dfda19aab7b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e189dfda19aab7b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e189dfda19aab7b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e189dfda19aab7b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e189dfda19aab7b8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e189dfda19aab7b8)]
    #[bench::space_run(args = (8usize), setup = setup_native_e189dfda19aab7b8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e189dfda19aab7b8)]
    #[bench::alternating(args = (10usize), setup = setup_native_e189dfda19aab7b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e189dfda19aab7b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e189dfda19aab7b8)]
    fn native_e189dfda19aab7b8(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e189dfda19aab7b8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e189dfda19aab7b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E189DFDA19AAB7B8,
        GROUP_NAME,
        "count_rust_timecoderate_s_s_d_e189dfda19aab7b8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e189dfda19aab7b8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e189dfda19aab7b8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e189dfda19aab7b8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e189dfda19aab7b8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e189dfda19aab7b8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e189dfda19aab7b8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e189dfda19aab7b8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e189dfda19aab7b8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e189dfda19aab7b8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e189dfda19aab7b8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e189dfda19aab7b8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e189dfda19aab7b8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e189dfda19aab7b8)]
    fn reference_e189dfda19aab7b8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e189dfda19aab7b8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_36b5115c8aa5e705(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_36B5115C8AA5E705,
        GROUP_NAME,
        "count_rust_path_s_s_36b5115c8aa5e705"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_36b5115c8aa5e705)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_36b5115c8aa5e705)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_36b5115c8aa5e705)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_36b5115c8aa5e705)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_36b5115c8aa5e705)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_36b5115c8aa5e705)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_36b5115c8aa5e705)]
    #[bench::zero_run(args = (7usize), setup = setup_native_36b5115c8aa5e705)]
    #[bench::space_run(args = (8usize), setup = setup_native_36b5115c8aa5e705)]
    #[bench::newline_run(args = (9usize), setup = setup_native_36b5115c8aa5e705)]
    #[bench::alternating(args = (10usize), setup = setup_native_36b5115c8aa5e705)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_36b5115c8aa5e705)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_36b5115c8aa5e705)]
    fn native_36b5115c8aa5e705(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_36b5115c8aa5e705"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_36b5115c8aa5e705(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_36B5115C8AA5E705,
        GROUP_NAME,
        "count_rust_path_s_s_36b5115c8aa5e705"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_36b5115c8aa5e705)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_36b5115c8aa5e705)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_36b5115c8aa5e705)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_36b5115c8aa5e705)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_36b5115c8aa5e705)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_36b5115c8aa5e705)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_36b5115c8aa5e705)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_36b5115c8aa5e705)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_36b5115c8aa5e705)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_36b5115c8aa5e705)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_36b5115c8aa5e705)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_36b5115c8aa5e705)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_36b5115c8aa5e705)]
    fn reference_36b5115c8aa5e705(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_36b5115c8aa5e705"
        );
        std::hint::black_box(result)
    }
    fn setup_native_635786d8cb911833(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_635786D8CB911833,
        GROUP_NAME,
        "count_rust_timein_s_s_635786d8cb911833"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_635786d8cb911833)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_635786d8cb911833)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_635786d8cb911833)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_635786d8cb911833)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_635786d8cb911833)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_635786d8cb911833)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_635786d8cb911833)]
    #[bench::zero_run(args = (7usize), setup = setup_native_635786d8cb911833)]
    #[bench::space_run(args = (8usize), setup = setup_native_635786d8cb911833)]
    #[bench::newline_run(args = (9usize), setup = setup_native_635786d8cb911833)]
    #[bench::alternating(args = (10usize), setup = setup_native_635786d8cb911833)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_635786d8cb911833)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_635786d8cb911833)]
    fn native_635786d8cb911833(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_635786d8cb911833"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_635786d8cb911833(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_635786D8CB911833,
        GROUP_NAME,
        "count_rust_timein_s_s_635786d8cb911833"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_635786d8cb911833)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_635786d8cb911833)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_635786d8cb911833)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_635786d8cb911833)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_635786d8cb911833)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_635786d8cb911833)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_635786d8cb911833)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_635786d8cb911833)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_635786d8cb911833)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_635786d8cb911833)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_635786d8cb911833)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_635786d8cb911833)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_635786d8cb911833)]
    fn reference_635786d8cb911833(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_635786d8cb911833"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7c7ec5129c5d1a83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7C7EC5129C5D1A83,
        GROUP_NAME,
        "count_rust_scope_s_s_7c7ec5129c5d1a83"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7c7ec5129c5d1a83)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7c7ec5129c5d1a83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7c7ec5129c5d1a83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7c7ec5129c5d1a83)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7c7ec5129c5d1a83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7c7ec5129c5d1a83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7c7ec5129c5d1a83)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7c7ec5129c5d1a83)]
    #[bench::space_run(args = (8usize), setup = setup_native_7c7ec5129c5d1a83)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7c7ec5129c5d1a83)]
    #[bench::alternating(args = (10usize), setup = setup_native_7c7ec5129c5d1a83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7c7ec5129c5d1a83)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7c7ec5129c5d1a83)]
    fn native_7c7ec5129c5d1a83(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7c7ec5129c5d1a83"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7c7ec5129c5d1a83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7C7EC5129C5D1A83,
        GROUP_NAME,
        "count_rust_scope_s_s_7c7ec5129c5d1a83"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7c7ec5129c5d1a83)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7c7ec5129c5d1a83)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7c7ec5129c5d1a83)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7c7ec5129c5d1a83)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7c7ec5129c5d1a83)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7c7ec5129c5d1a83)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7c7ec5129c5d1a83)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7c7ec5129c5d1a83)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7c7ec5129c5d1a83)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7c7ec5129c5d1a83)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7c7ec5129c5d1a83)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7c7ec5129c5d1a83)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7c7ec5129c5d1a83)]
    fn reference_7c7ec5129c5d1a83(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7c7ec5129c5d1a83"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8080032b01a1cf94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8080032B01A1CF94,
        GROUP_NAME,
        "count_rust_timeout_s_s_8080032b01a1cf94"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8080032b01a1cf94)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8080032b01a1cf94)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8080032b01a1cf94)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8080032b01a1cf94)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8080032b01a1cf94)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8080032b01a1cf94)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8080032b01a1cf94)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8080032b01a1cf94)]
    #[bench::space_run(args = (8usize), setup = setup_native_8080032b01a1cf94)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8080032b01a1cf94)]
    #[bench::alternating(args = (10usize), setup = setup_native_8080032b01a1cf94)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8080032b01a1cf94)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8080032b01a1cf94)]
    fn native_8080032b01a1cf94(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8080032b01a1cf94"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8080032b01a1cf94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8080032B01A1CF94,
        GROUP_NAME,
        "count_rust_timeout_s_s_8080032b01a1cf94"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8080032b01a1cf94)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8080032b01a1cf94)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8080032b01a1cf94)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8080032b01a1cf94)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8080032b01a1cf94)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8080032b01a1cf94)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8080032b01a1cf94)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8080032b01a1cf94)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8080032b01a1cf94)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8080032b01a1cf94)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8080032b01a1cf94)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8080032b01a1cf94)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8080032b01a1cf94)]
    fn reference_8080032b01a1cf94(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8080032b01a1cf94"
        );
        std::hint::black_box(result)
    }
    fn setup_native_552457b46d7c5d34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_552457B46D7C5D34,
        GROUP_NAME,
        "count_rust_s_bibliography_s_552457b46d7c5d34"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_552457b46d7c5d34)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_552457b46d7c5d34)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_552457b46d7c5d34)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_552457b46d7c5d34)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_552457b46d7c5d34)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_552457b46d7c5d34)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_552457b46d7c5d34)]
    #[bench::zero_run(args = (7usize), setup = setup_native_552457b46d7c5d34)]
    #[bench::space_run(args = (8usize), setup = setup_native_552457b46d7c5d34)]
    #[bench::newline_run(args = (9usize), setup = setup_native_552457b46d7c5d34)]
    #[bench::alternating(args = (10usize), setup = setup_native_552457b46d7c5d34)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_552457b46d7c5d34)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_552457b46d7c5d34)]
    fn native_552457b46d7c5d34(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_552457b46d7c5d34"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_552457b46d7c5d34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_552457B46D7C5D34,
        GROUP_NAME,
        "count_rust_s_bibliography_s_552457b46d7c5d34"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_552457b46d7c5d34)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_552457b46d7c5d34)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_552457b46d7c5d34)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_552457b46d7c5d34)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_552457b46d7c5d34)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_552457b46d7c5d34)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_552457b46d7c5d34)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_552457b46d7c5d34)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_552457b46d7c5d34)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_552457b46d7c5d34)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_552457b46d7c5d34)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_552457b46d7c5d34)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_552457b46d7c5d34)]
    fn reference_552457b46d7c5d34(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_552457b46d7c5d34"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6a08613a02b44677(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6A08613A02B44677,
        GROUP_NAME,
        "count_rust_s_more_s_6a08613a02b44677"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6a08613a02b44677)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6a08613a02b44677)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6a08613a02b44677)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6a08613a02b44677)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6a08613a02b44677)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6a08613a02b44677)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6a08613a02b44677)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6a08613a02b44677)]
    #[bench::space_run(args = (8usize), setup = setup_native_6a08613a02b44677)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6a08613a02b44677)]
    #[bench::alternating(args = (10usize), setup = setup_native_6a08613a02b44677)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6a08613a02b44677)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6a08613a02b44677)]
    fn native_6a08613a02b44677(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6a08613a02b44677"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a08613a02b44677(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A08613A02B44677,
        GROUP_NAME,
        "count_rust_s_more_s_6a08613a02b44677"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a08613a02b44677)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a08613a02b44677)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a08613a02b44677)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a08613a02b44677)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a08613a02b44677)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a08613a02b44677)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a08613a02b44677)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a08613a02b44677)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a08613a02b44677)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a08613a02b44677)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a08613a02b44677)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a08613a02b44677)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a08613a02b44677)]
    fn reference_6a08613a02b44677(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a08613a02b44677"
        );
        std::hint::black_box(result)
    }
    fn setup_native_720275c194136b20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_720275C194136B20,
        GROUP_NAME,
        "count_rust_s_true_s_720275c194136b20"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_720275c194136b20)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_720275c194136b20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_720275c194136b20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_720275c194136b20)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_720275c194136b20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_720275c194136b20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_720275c194136b20)]
    #[bench::zero_run(args = (7usize), setup = setup_native_720275c194136b20)]
    #[bench::space_run(args = (8usize), setup = setup_native_720275c194136b20)]
    #[bench::newline_run(args = (9usize), setup = setup_native_720275c194136b20)]
    #[bench::alternating(args = (10usize), setup = setup_native_720275c194136b20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_720275c194136b20)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_720275c194136b20)]
    fn native_720275c194136b20(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_720275c194136b20"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_720275c194136b20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_720275C194136B20,
        GROUP_NAME,
        "count_rust_s_true_s_720275c194136b20"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_720275c194136b20)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_720275c194136b20)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_720275c194136b20)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_720275c194136b20)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_720275c194136b20)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_720275c194136b20)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_720275c194136b20)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_720275c194136b20)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_720275c194136b20)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_720275c194136b20)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_720275c194136b20)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_720275c194136b20)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_720275c194136b20)]
    fn reference_720275c194136b20(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_720275c194136b20"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bed971898e287583(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BED971898E287583,
        GROUP_NAME,
        "count_rust_version_s_s_bed971898e287583"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bed971898e287583)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bed971898e287583)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bed971898e287583)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bed971898e287583)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bed971898e287583)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bed971898e287583)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bed971898e287583)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bed971898e287583)]
    #[bench::space_run(args = (8usize), setup = setup_native_bed971898e287583)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bed971898e287583)]
    #[bench::alternating(args = (10usize), setup = setup_native_bed971898e287583)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bed971898e287583)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bed971898e287583)]
    fn native_bed971898e287583(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bed971898e287583"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bed971898e287583(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BED971898E287583,
        GROUP_NAME,
        "count_rust_version_s_s_bed971898e287583"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bed971898e287583)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bed971898e287583)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bed971898e287583)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bed971898e287583)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bed971898e287583)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bed971898e287583)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bed971898e287583)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bed971898e287583)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bed971898e287583)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bed971898e287583)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bed971898e287583)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bed971898e287583)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bed971898e287583)]
    fn reference_bed971898e287583(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bed971898e287583"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fe5d7655d15ebb9c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FE5D7655D15EBB9C,
        GROUP_NAME,
        "count_rust_s_cite_s_s_fe5d7655d15ebb9c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fe5d7655d15ebb9c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fe5d7655d15ebb9c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fe5d7655d15ebb9c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fe5d7655d15ebb9c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fe5d7655d15ebb9c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fe5d7655d15ebb9c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fe5d7655d15ebb9c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fe5d7655d15ebb9c)]
    #[bench::space_run(args = (8usize), setup = setup_native_fe5d7655d15ebb9c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fe5d7655d15ebb9c)]
    #[bench::alternating(args = (10usize), setup = setup_native_fe5d7655d15ebb9c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fe5d7655d15ebb9c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fe5d7655d15ebb9c)]
    fn native_fe5d7655d15ebb9c(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fe5d7655d15ebb9c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fe5d7655d15ebb9c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FE5D7655D15EBB9C,
        GROUP_NAME,
        "count_rust_s_cite_s_s_fe5d7655d15ebb9c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fe5d7655d15ebb9c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fe5d7655d15ebb9c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fe5d7655d15ebb9c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fe5d7655d15ebb9c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fe5d7655d15ebb9c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fe5d7655d15ebb9c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fe5d7655d15ebb9c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fe5d7655d15ebb9c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fe5d7655d15ebb9c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fe5d7655d15ebb9c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fe5d7655d15ebb9c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fe5d7655d15ebb9c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fe5d7655d15ebb9c)]
    fn reference_fe5d7655d15ebb9c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fe5d7655d15ebb9c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d463b0ff274e7525(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D463B0FF274E7525,
        GROUP_NAME,
        "count_rust_usr_bin_env_d463b0ff274e7525"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d463b0ff274e7525)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d463b0ff274e7525)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d463b0ff274e7525)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d463b0ff274e7525)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d463b0ff274e7525)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d463b0ff274e7525)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d463b0ff274e7525)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d463b0ff274e7525)]
    #[bench::space_run(args = (8usize), setup = setup_native_d463b0ff274e7525)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d463b0ff274e7525)]
    #[bench::alternating(args = (10usize), setup = setup_native_d463b0ff274e7525)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d463b0ff274e7525)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d463b0ff274e7525)]
    fn native_d463b0ff274e7525(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d463b0ff274e7525"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d463b0ff274e7525(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D463B0FF274E7525,
        GROUP_NAME,
        "count_rust_usr_bin_env_d463b0ff274e7525"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d463b0ff274e7525)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d463b0ff274e7525)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d463b0ff274e7525)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d463b0ff274e7525)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d463b0ff274e7525)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d463b0ff274e7525)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d463b0ff274e7525)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d463b0ff274e7525)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d463b0ff274e7525)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d463b0ff274e7525)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d463b0ff274e7525)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d463b0ff274e7525)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d463b0ff274e7525)]
    fn reference_d463b0ff274e7525(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d463b0ff274e7525"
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
                criterion::BenchmarkId::new(NATIVE_6A957370EFE4BEAF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6a957370efe4beaf(regime);
                    bencher.iter(|| native_6a957370efe4beaf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A957370EFE4BEAF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a957370efe4beaf(regime);
                    bencher.iter(|| reference_6a957370efe4beaf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ECE0ED75B7140351.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ece0ed75b7140351(regime);
                    bencher.iter(|| native_ece0ed75b7140351(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ECE0ED75B7140351.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ece0ed75b7140351(regime);
                    bencher.iter(|| reference_ece0ed75b7140351(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0EB1C035418CE54F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0eb1c035418ce54f(regime);
                    bencher.iter(|| native_0eb1c035418ce54f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0EB1C035418CE54F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0eb1c035418ce54f(regime);
                    bencher.iter(|| reference_0eb1c035418ce54f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_89A23F95E5E4AE4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_89a23f95e5e4ae4f(regime);
                    bencher.iter(|| native_89a23f95e5e4ae4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_89A23F95E5E4AE4F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_89a23f95e5e4ae4f(regime);
                    bencher.iter(|| reference_89a23f95e5e4ae4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_104740CC74AF993B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_104740cc74af993b(regime);
                    bencher.iter(|| native_104740cc74af993b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_104740CC74AF993B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_104740cc74af993b(regime);
                    bencher.iter(|| reference_104740cc74af993b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2398928DBF1AF2F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2398928dbf1af2f0(regime);
                    bencher.iter(|| native_2398928dbf1af2f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2398928DBF1AF2F0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2398928dbf1af2f0(regime);
                    bencher.iter(|| reference_2398928dbf1af2f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_23B9B7FCF440A8FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_23b9b7fcf440a8fd(regime);
                    bencher.iter(|| native_23b9b7fcf440a8fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_23B9B7FCF440A8FD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_23b9b7fcf440a8fd(regime);
                    bencher.iter(|| reference_23b9b7fcf440a8fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_51D10125ED721457.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_51d10125ed721457(regime);
                    bencher.iter(|| native_51d10125ed721457(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_51D10125ED721457.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_51d10125ed721457(regime);
                    bencher.iter(|| reference_51d10125ed721457(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5DB56534C358B49F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5db56534c358b49f(regime);
                    bencher.iter(|| native_5db56534c358b49f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5DB56534C358B49F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5db56534c358b49f(regime);
                    bencher.iter(|| reference_5db56534c358b49f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9B0AEAD8DFFFDB11.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9b0aead8dfffdb11(regime);
                    bencher.iter(|| native_9b0aead8dfffdb11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9B0AEAD8DFFFDB11.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9b0aead8dfffdb11(regime);
                    bencher.iter(|| reference_9b0aead8dfffdb11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B3EA379824AA68F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b3ea379824aa68f8(regime);
                    bencher.iter(|| native_b3ea379824aa68f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B3EA379824AA68F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b3ea379824aa68f8(regime);
                    bencher.iter(|| reference_b3ea379824aa68f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B52E58E8CD6AAA78.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b52e58e8cd6aaa78(regime);
                    bencher.iter(|| native_b52e58e8cd6aaa78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B52E58E8CD6AAA78.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b52e58e8cd6aaa78(regime);
                    bencher.iter(|| reference_b52e58e8cd6aaa78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B15E54362732BF93.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b15e54362732bf93(regime);
                    bencher.iter(|| native_b15e54362732bf93(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B15E54362732BF93.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b15e54362732bf93(regime);
                    bencher.iter(|| reference_b15e54362732bf93(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_35B7E6D1FDDD3ACE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_35b7e6d1fddd3ace(regime);
                    bencher.iter(|| native_35b7e6d1fddd3ace(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_35B7E6D1FDDD3ACE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_35b7e6d1fddd3ace(regime);
                    bencher.iter(|| reference_35b7e6d1fddd3ace(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CD89B2A96B47F7B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cd89b2a96b47f7b1(regime);
                    bencher.iter(|| native_cd89b2a96b47f7b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CD89B2A96B47F7B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cd89b2a96b47f7b1(regime);
                    bencher.iter(|| reference_cd89b2a96b47f7b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_127903A49CC60625.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_127903a49cc60625(regime);
                    bencher.iter(|| native_127903a49cc60625(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_127903A49CC60625.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_127903a49cc60625(regime);
                    bencher.iter(|| reference_127903a49cc60625(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_94F58B54C706C0C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_94f58b54c706c0c5(regime);
                    bencher.iter(|| native_94f58b54c706c0c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_94F58B54C706C0C5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_94f58b54c706c0c5(regime);
                    bencher.iter(|| reference_94f58b54c706c0c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4F9A9EF7C11836BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4f9a9ef7c11836bf(regime);
                    bencher.iter(|| native_4f9a9ef7c11836bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4F9A9EF7C11836BF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4f9a9ef7c11836bf(regime);
                    bencher.iter(|| reference_4f9a9ef7c11836bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D5F276545703727C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d5f276545703727c(regime);
                    bencher.iter(|| native_d5f276545703727c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D5F276545703727C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d5f276545703727c(regime);
                    bencher.iter(|| reference_d5f276545703727c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_73EB13407C37D63C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_73eb13407c37d63c(regime);
                    bencher.iter(|| native_73eb13407c37d63c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_73EB13407C37D63C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_73eb13407c37d63c(regime);
                    bencher.iter(|| reference_73eb13407c37d63c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B5F4CBC1B6CA01C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b5f4cbc1b6ca01c6(regime);
                    bencher.iter(|| native_b5f4cbc1b6ca01c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B5F4CBC1B6CA01C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b5f4cbc1b6ca01c6(regime);
                    bencher.iter(|| reference_b5f4cbc1b6ca01c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E189DFDA19AAB7B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e189dfda19aab7b8(regime);
                    bencher.iter(|| native_e189dfda19aab7b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E189DFDA19AAB7B8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e189dfda19aab7b8(regime);
                    bencher.iter(|| reference_e189dfda19aab7b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_36B5115C8AA5E705.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_36b5115c8aa5e705(regime);
                    bencher.iter(|| native_36b5115c8aa5e705(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_36B5115C8AA5E705.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_36b5115c8aa5e705(regime);
                    bencher.iter(|| reference_36b5115c8aa5e705(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_635786D8CB911833.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_635786d8cb911833(regime);
                    bencher.iter(|| native_635786d8cb911833(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_635786D8CB911833.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_635786d8cb911833(regime);
                    bencher.iter(|| reference_635786d8cb911833(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7C7EC5129C5D1A83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7c7ec5129c5d1a83(regime);
                    bencher.iter(|| native_7c7ec5129c5d1a83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7C7EC5129C5D1A83.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7c7ec5129c5d1a83(regime);
                    bencher.iter(|| reference_7c7ec5129c5d1a83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8080032B01A1CF94.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8080032b01a1cf94(regime);
                    bencher.iter(|| native_8080032b01a1cf94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8080032B01A1CF94.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8080032b01a1cf94(regime);
                    bencher.iter(|| reference_8080032b01a1cf94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_552457B46D7C5D34.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_552457b46d7c5d34(regime);
                    bencher.iter(|| native_552457b46d7c5d34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_552457B46D7C5D34.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_552457b46d7c5d34(regime);
                    bencher.iter(|| reference_552457b46d7c5d34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6A08613A02B44677.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6a08613a02b44677(regime);
                    bencher.iter(|| native_6a08613a02b44677(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A08613A02B44677.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a08613a02b44677(regime);
                    bencher.iter(|| reference_6a08613a02b44677(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_720275C194136B20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_720275c194136b20(regime);
                    bencher.iter(|| native_720275c194136b20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_720275C194136B20.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_720275c194136b20(regime);
                    bencher.iter(|| reference_720275c194136b20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BED971898E287583.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bed971898e287583(regime);
                    bencher.iter(|| native_bed971898e287583(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BED971898E287583.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bed971898e287583(regime);
                    bencher.iter(|| reference_bed971898e287583(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FE5D7655D15EBB9C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fe5d7655d15ebb9c(regime);
                    bencher.iter(|| native_fe5d7655d15ebb9c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FE5D7655D15EBB9C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fe5d7655d15ebb9c(regime);
                    bencher.iter(|| reference_fe5d7655d15ebb9c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D463B0FF274E7525.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d463b0ff274e7525(regime);
                    bencher.iter(|| native_d463b0ff274e7525(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D463B0FF274E7525.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d463b0ff274e7525(regime);
                    bencher.iter(|| reference_d463b0ff274e7525(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_6A957370EFE4BEAF , REFERENCE_6A957370EFE4BEAF , NATIVE_ECE0ED75B7140351 , REFERENCE_ECE0ED75B7140351 , NATIVE_0EB1C035418CE54F , REFERENCE_0EB1C035418CE54F , NATIVE_89A23F95E5E4AE4F , REFERENCE_89A23F95E5E4AE4F , NATIVE_104740CC74AF993B , REFERENCE_104740CC74AF993B , NATIVE_2398928DBF1AF2F0 , REFERENCE_2398928DBF1AF2F0 , NATIVE_23B9B7FCF440A8FD , REFERENCE_23B9B7FCF440A8FD , NATIVE_51D10125ED721457 , REFERENCE_51D10125ED721457 , NATIVE_5DB56534C358B49F , REFERENCE_5DB56534C358B49F , NATIVE_9B0AEAD8DFFFDB11 , REFERENCE_9B0AEAD8DFFFDB11 , NATIVE_B3EA379824AA68F8 , REFERENCE_B3EA379824AA68F8 , NATIVE_B52E58E8CD6AAA78 , REFERENCE_B52E58E8CD6AAA78 , NATIVE_B15E54362732BF93 , REFERENCE_B15E54362732BF93 , NATIVE_35B7E6D1FDDD3ACE , REFERENCE_35B7E6D1FDDD3ACE , NATIVE_CD89B2A96B47F7B1 , REFERENCE_CD89B2A96B47F7B1 , NATIVE_127903A49CC60625 , REFERENCE_127903A49CC60625 , NATIVE_94F58B54C706C0C5 , REFERENCE_94F58B54C706C0C5 , NATIVE_4F9A9EF7C11836BF , REFERENCE_4F9A9EF7C11836BF , NATIVE_D5F276545703727C , REFERENCE_D5F276545703727C , NATIVE_73EB13407C37D63C , REFERENCE_73EB13407C37D63C , NATIVE_B5F4CBC1B6CA01C6 , REFERENCE_B5F4CBC1B6CA01C6 , NATIVE_E189DFDA19AAB7B8 , REFERENCE_E189DFDA19AAB7B8 , NATIVE_36B5115C8AA5E705 , REFERENCE_36B5115C8AA5E705 , NATIVE_635786D8CB911833 , REFERENCE_635786D8CB911833 , NATIVE_7C7EC5129C5D1A83 , REFERENCE_7C7EC5129C5D1A83 , NATIVE_8080032B01A1CF94 , REFERENCE_8080032B01A1CF94 , NATIVE_552457B46D7C5D34 , REFERENCE_552457B46D7C5D34 , NATIVE_6A08613A02B44677 , REFERENCE_6A08613A02B44677 , NATIVE_720275C194136B20 , REFERENCE_720275C194136B20 , NATIVE_BED971898E287583 , REFERENCE_BED971898E287583 , NATIVE_FE5D7655D15EBB9C , REFERENCE_FE5D7655D15EBB9C , NATIVE_D463B0FF274E7525 , REFERENCE_D463B0FF274E7525] , } , } ,);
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
