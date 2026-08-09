//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_repeat_unicode_001";
regexity::regex!(
    Native0,
    "[gG][iI][tT][hH][uU][bB].*[0-9a-zA-Z]{35,40}",
    dialect = Rust
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native1, "(?i)token[_-]?[a-zA-Z0-9]{16,}", dialect = Rust);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "(?i)resets?\\s+at\\s+(\\d{4}-\\d{2}-\\d{2}[T ]\\d{2}:\\d{2}:\\d{2})",
    dialect = Rust
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "[.!?]\\s+[A-Z]", dialect = Rust);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "[<\\[][^>\\]]*[>\\]]", dialect = Rust);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "(?i)C:\\\\Users\\\\[^\\\\\\s]+", dialect = Rust);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "[a-zA-Z0-9]://.+", dialect = Rust);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native7, "\\s+[?&]\\S+", dialect = Rust);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, "\\s+'", dialect = Rust);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "(?i)[\\w\\d!#$%&'*+-/=?^`{|}~.]+@[a-z\\d-]+\\.[a-z\\d.-]+[a-z\\d-]",
    dialect = Rust
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    ";+\\s*inherits\\s*:?\\s*([a-z_,()-]+)\\s*",
    dialect = Rust
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Native11, "@+ ([^@]+)@+(.*\\s?)", dialect = Rust);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "[a-zA-Z]{3,10}://[^/\\s:@]{3,20}:[^/\\s:@]{3,20}@.{1,100}['\"\\s]",
    dialect = Rust
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "\\d{4}-\\d{2}-\\d{2} \\d{2}:\\d{2}",
    dialect = Rust
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Native14, ".*?next[/\\\\]dist", dialect = Rust);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Native15, ".*(repo[0-9]+..*)", dialect = Rust);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, ".*[<>:/\\\\|\\?\\*].*", dialect = Rust);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Native17, "\\s*[\\(\\[][^)]*[\\)\\]]", dialect = Rust);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Native18,
    ".* (--crate-name [^ ]+).* (-C ?extra-filename=[^ ]+).*",
    dialect = Rust
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Native19,
    ".* (--crate-name [^ ]+).* (-C ?metadata=[^ ]+).*",
    dialect = Rust
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Native20, ".*href=\"/(.+?)\".*", dialect = Rust);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Native21, ".*repo([0-9]+)..*", dialect = Rust);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Native22, ".*<(.+)@(.+)>", dialect = Rust);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    ".*tenant-manifest-([0-9a-f]{8}).json",
    dialect = Rust
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Native24, ".*a", dialect = Rust);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Native25, ".*b", dialect = Rust);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Native26,
    ".*\\n\\d+:\\d+\\[\\d+ .. \\d+\\]\\['(\\w*)' seq:\\d+, type:\\d+ .. '(\\w*)' seq:\\d+, type:\\d+\\] at level \\d+",
    dialect = Rust
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Native27, "\\s*#[0-9]*\\s0x([0-9a-f]*)\\s.*", dialect = Rust);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Native28, ".*test-filter.*", dialect = Rust);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Native29, "(declare\\s)?(?P<keyword>\\w+)", dialect = Rust);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Native30,
    "(?i)\\spath\\s*=\\s*[\"'](?P<value>[^\"']*)[\"']",
    dialect = Rust
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Native31,
    "(?i)\\stypes\\s*=\\s*[\"']([^\"']*)[\"']",
    dialect = Rust
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 6214usize,
        id: "ffa333782681a9f1",
        pattern: "[gG][iI][tT][hH][uU][bB].*[0-9a-zA-Z]{35,40}",
        engine: "Rust regex",
        url: "https://github.com/biomejs/biome/blob/e2fc03669886732ac9c768aa00f3ffae46241848/crates/biome_js_analyze/src/lint/security/no_secrets.rs#L213",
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
        index: 14070usize,
        id: "a28ea788869f429d",
        pattern: "(?i)token[_-]?[a-zA-Z0-9]{16,}",
        engine: "Rust regex",
        url: "https://github.com/aaif-goose/goose/blob/8ae4e4ba02836529790f47109b8785e8b42843a7/crates/goose/src/posthog.rs#L521",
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
        index: 14571usize,
        id: "c503fdb3136b2f59",
        pattern: "(?i)resets?\\s+at\\s+(\\d{4}-\\d{2}-\\d{2}[T ]\\d{2}:\\d{2}:\\d{2})",
        engine: "Rust regex",
        url: "https://github.com/Extra-Chill/homeboy/blob/4560bcaaf3acd281522756edefc253a79bd99661/crates/homeboy-agents/src/agent_task_provider/usage_cap.rs#L122",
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
        index: 14283usize,
        id: "461955a3c82ef233",
        pattern: "[.!?]\\s+[A-Z]",
        engine: "Rust regex",
        url: "https://github.com/xberg-io/xberg/blob/3025e8cbb22bd653443428a4ac352489a7f9b831/crates/xberg/src/text/quality.rs#L64",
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
        index: 14762usize,
        id: "2a68f7114b95dbdc",
        pattern: "[<\\[][^>\\]]*[>\\]]",
        engine: "Rust regex",
        url: "https://github.com/akmathur1/Kiku-/blob/cd500ae0f50757d97935d37cc0a43f12261dffc6/src/normalize.rs#L710",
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
        index: 14066usize,
        id: "8379b765b00e47ad",
        pattern: "(?i)C:\\\\Users\\\\[^\\\\\\s]+",
        engine: "Rust regex",
        url: "https://github.com/aaif-goose/goose/blob/8ae4e4ba02836529790f47109b8785e8b42843a7/crates/goose/src/posthog.rs#L517",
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
        index: 6164usize,
        id: "312f68b8a2389eae",
        pattern: "[a-zA-Z0-9]://.+",
        engine: "Rust regex",
        url: "https://github.com/ducaale/xh/blob/3255393e10e5d2ed4c49eb036c0c7679d4653796/src/cli.rs#L797",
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
        index: 14747usize,
        id: "f282ec8998a19f8c",
        pattern: "\\s+[?&]\\S+",
        engine: "Rust regex",
        url: "https://github.com/kacper-daftcode/cubit/blob/1eb8dc68d977c323fb6a24a60b8b76cc0813bc59/src/parser.rs#L500",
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
        index: 14765usize,
        id: "65e24f3d60ccf6ea",
        pattern: "\\s+'",
        engine: "Rust regex",
        url: "https://github.com/akmathur1/Kiku-/blob/cd500ae0f50757d97935d37cc0a43f12261dffc6/src/normalize.rs#L713",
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
        index: 14134usize,
        id: "b12f865e71e9a258",
        pattern: "(?i)[\\w\\d!#$%&'*+-/=?^`{|}~.]+@[a-z\\d-]+\\.[a-z\\d.-]+[a-z\\d-]",
        engine: "Rust regex",
        url: "https://github.com/warpdotdev/warp/blob/066ec71b736fc3755e29f58f733deadbdac3d1af/crates/warp_core/src/semantic_selection/mod.rs#L57",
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
        index: 4189usize,
        id: "2503fe5c53fb6ea9",
        pattern: ";+\\s*inherits\\s*:?\\s*([a-z_,()-]+)\\s*",
        engine: "Rust regex",
        url: "https://github.com/lapce/lapce/blob/c9e4c33948033f10f003991a037d949a708eedf8/lapce-core/src/language.rs#L2036",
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
        index: 4540usize,
        id: "49a3165dcf4a11fc",
        pattern: "@+ ([^@]+)@+(.*\\s?)",
        engine: "Rust regex",
        url: "https://github.com/dandavison/delta/blob/95a0e224f55ccfdf3a7d1278fdea98a3edb9fbf4/src/handlers/hunk_header.rs#L213",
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
        index: 6183usize,
        id: "0b932f5310c4a615",
        pattern: "[a-zA-Z]{3,10}://[^/\\s:@]{3,20}:[^/\\s:@]{3,20}@.{1,100}['\"\\s]",
        engine: "Rust regex",
        url: "https://github.com/biomejs/biome/blob/e2fc03669886732ac9c768aa00f3ffae46241848/crates/biome_js_analyze/src/lint/security/no_secrets.rs#L222",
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
        index: 14442usize,
        id: "046361d6b7b29c73",
        pattern: "\\d{4}-\\d{2}-\\d{2} \\d{2}:\\d{2}",
        engine: "Rust regex",
        url: "https://github.com/aaronmallen/doing/blob/0d21357969268714c6db18d5b22879a885dabdc6/tests/integration/behavior/template/when_multiple_placeholders_combine.rs#L27",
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
        index: 14404usize,
        id: "555126c179b99254",
        pattern: ".*?next[/\\\\]dist",
        engine: "Rust regex",
        url: "https://github.com/Aloys7878/ROYAL-MIX-/blob/1ab0ab6779e24a00996644e7d4ed5484e6a0dbc8/rspack/crates/binding/src/handle_externals.rs#L467",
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
        index: 3433usize,
        id: "c081dc5f05e4c5cf",
        pattern: ".*(repo[0-9]+..*)",
        engine: "Rust regex",
        url: "https://github.com/facebook/sapling/blob/ec5a6d75a0f6cccccdeeb78195281fcc4b532f93/eden/mononoke/tools/admin/src/commands/blobstore_bulk_unlink.rs#L74",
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
        index: 14875usize,
        id: "0a89c28f5b3d2a6d",
        pattern: ".*[<>:/\\\\|\\?\\*].*",
        engine: "Rust regex",
        url: "https://github.com/ppfunny/hbb_common/blob/6f80a3112d99f276e65545a67e621171d1588750/src/config.rs#L1763",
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
        index: 14634usize,
        id: "f3d46cec354fc8d4",
        pattern: "\\s*[\\(\\[][^)]*[\\)\\]]",
        engine: "Rust regex",
        url: "https://github.com/twofolp/tucus-playes/blob/4229fa7b53a7f648418adc5487c7344326345de6/src-tauri/src/lib.rs#L1025",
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
        index: 14693usize,
        id: "6215ef0b911f7032",
        pattern: ".* (--crate-name [^ ]+).* (-C ?extra-filename=[^ ]+).*",
        engine: "Rust regex",
        url: "https://github.com/trezoa-xyz/cargo/blob/b974a706c495c4d0853b93a9ad23f7f2b6ee5314/tests/testsuite/rustflags.rs#L1641",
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
        index: 14692usize,
        id: "a6f265f001a28dd9",
        pattern: ".* (--crate-name [^ ]+).* (-C ?metadata=[^ ]+).*",
        engine: "Rust regex",
        url: "https://github.com/trezoa-xyz/cargo/blob/b974a706c495c4d0853b93a9ad23f7f2b6ee5314/tests/testsuite/rustflags.rs#L1621",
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
        index: 14696usize,
        id: "432dbbfd44cd3137",
        pattern: ".*href=\"/(.+?)\".*",
        engine: "Rust regex",
        url: "https://github.com/TabbyML/tabby/blob/21b29048d7bcf6b94f9f482f2d0fd05efadfd19f/crates/aim-downloader/src/https.rs#L86",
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
        index: 3520usize,
        id: "15bd5141dabfd339",
        pattern: ".*repo([0-9]+)..*",
        engine: "Rust regex",
        url: "https://github.com/facebook/sapling/blob/ec5a6d75a0f6cccccdeeb78195281fcc4b532f93/eden/mononoke/tools/admin/src/commands/blobstore_bulk_unlink.rs#L65",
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
        index: 3448usize,
        id: "5dacef3fad707d79",
        pattern: ".*<(.+)@(.+)>",
        engine: "Rust regex",
        url: "https://github.com/facebook/sapling/blob/ec5a6d75a0f6cccccdeeb78195281fcc4b532f93/eden/mononoke/repo_attributes/hook_manager/hook_manager/src/manager.rs#L880",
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
        index: 14292usize,
        id: "377e5da090b27ce5",
        pattern: ".*tenant-manifest-([0-9a-f]{8}).json",
        engine: "Rust regex",
        url: "https://github.com/neondatabase/neon/blob/8f60b04da47ffefe0e52bda2440134b42874eb75/pageserver/src/tenant/remote_timeline_client.rs#L2778",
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
        index: 14699usize,
        id: "f7cb6f17ec3f2800",
        pattern: ".*a",
        engine: "Rust regex",
        url: "https://github.com/quickwit-oss/tantivy/blob/7b0e97a0b6d311af92da8f1e187982201964c684/src/query/query_parser/query_parser.rs#L2172",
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
        index: 14698usize,
        id: "f7cb7217ec3f2d19",
        pattern: ".*b",
        engine: "Rust regex",
        url: "https://github.com/quickwit-oss/tantivy/blob/7b0e97a0b6d311af92da8f1e187982201964c684/src/query/query_parser/query_parser.rs#L2166",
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
        index: 3503usize,
        id: "5454f3647f3395af",
        pattern: ".*\\n\\d+:\\d+\\[\\d+ .. \\d+\\]\\['(\\w*)' seq:\\d+, type:\\d+ .. '(\\w*)' seq:\\d+, type:\\d+\\] at level \\d+",
        engine: "Rust regex",
        url: "https://github.com/tikv/tikv/blob/1ef0a1961c2f1647736730dfe72eefd8251ab778/cmd/tikv-ctl/src/main.rs#L1336",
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
        index: 14655usize,
        id: "dffb339bc7f3b796",
        pattern: "\\s*#[0-9]*\\s0x([0-9a-f]*)\\s.*",
        engine: "Rust regex",
        url: "https://github.com/Dev0ke/LibAFL/blob/4613c109137a11009d8cb931dea49f18be51fb26/crates/libafl/src/observers/stacktrace.rs#L339",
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
        index: 14471usize,
        id: "2371b36cf1ca872e",
        pattern: ".*test-filter.*",
        engine: "Rust regex",
        url: "https://github.com/tikv/tikv/blob/8be5cfa5232e6de6ae4cdf61f2f40d8e3f6e1d78/src/server/service/diagnostics/log.rs#L704",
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
        index: 3039usize,
        id: "387e2d1730474951",
        pattern: "(declare\\s)?(?P<keyword>\\w+)",
        engine: "Rust regex",
        url: "https://github.com/denoland/deno_lint/blob/2dd8ec6b3796d4ae3a455456fa63b22f123e5cab/src/rules/prefer_namespace_keyword.rs#L44",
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
        index: 1501usize,
        id: "a33cb2cebf4da12d",
        pattern: "(?i)\\spath\\s*=\\s*[\"'](?P<value>[^\"']*)[\"']",
        engine: "Rust regex",
        url: "https://github.com/denoland/deno_lint/blob/2dd8ec6b3796d4ae3a455456fa63b22f123e5cab/src/rules/no_invalid_triple_slash_reference.rs#L97",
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
        index: 1502usize,
        id: "48f42d5ecc264b29",
        pattern: "(?i)\\stypes\\s*=\\s*[\"']([^\"']*)[\"']",
        engine: "Rust regex",
        url: "https://github.com/denoland/deno_lint/blob/2dd8ec6b3796d4ae3a455456fa63b22f123e5cab/src/rules/no_invalid_triple_slash_reference.rs#L100",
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
    fn setup_native_ffa333782681a9f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FFA333782681A9F1,
        GROUP_NAME,
        "count_rust_gg_ii_tt_hh_ffa333782681a9f1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ffa333782681a9f1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ffa333782681a9f1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ffa333782681a9f1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ffa333782681a9f1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ffa333782681a9f1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ffa333782681a9f1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ffa333782681a9f1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ffa333782681a9f1)]
    #[bench::space_run(args = (8usize), setup = setup_native_ffa333782681a9f1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ffa333782681a9f1)]
    #[bench::alternating(args = (10usize), setup = setup_native_ffa333782681a9f1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ffa333782681a9f1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ffa333782681a9f1)]
    fn native_ffa333782681a9f1(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ffa333782681a9f1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ffa333782681a9f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FFA333782681A9F1,
        GROUP_NAME,
        "count_rust_gg_ii_tt_hh_ffa333782681a9f1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ffa333782681a9f1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ffa333782681a9f1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ffa333782681a9f1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ffa333782681a9f1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ffa333782681a9f1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ffa333782681a9f1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ffa333782681a9f1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ffa333782681a9f1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ffa333782681a9f1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ffa333782681a9f1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ffa333782681a9f1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ffa333782681a9f1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ffa333782681a9f1)]
    fn reference_ffa333782681a9f1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ffa333782681a9f1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a28ea788869f429d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A28EA788869F429D,
        GROUP_NAME,
        "count_rust_i_token_a_za_a28ea788869f429d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a28ea788869f429d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a28ea788869f429d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a28ea788869f429d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a28ea788869f429d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a28ea788869f429d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a28ea788869f429d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a28ea788869f429d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a28ea788869f429d)]
    #[bench::space_run(args = (8usize), setup = setup_native_a28ea788869f429d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a28ea788869f429d)]
    #[bench::alternating(args = (10usize), setup = setup_native_a28ea788869f429d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a28ea788869f429d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a28ea788869f429d)]
    fn native_a28ea788869f429d(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a28ea788869f429d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a28ea788869f429d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A28EA788869F429D,
        GROUP_NAME,
        "count_rust_i_token_a_za_a28ea788869f429d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a28ea788869f429d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a28ea788869f429d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a28ea788869f429d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a28ea788869f429d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a28ea788869f429d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a28ea788869f429d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a28ea788869f429d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a28ea788869f429d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a28ea788869f429d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a28ea788869f429d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a28ea788869f429d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a28ea788869f429d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a28ea788869f429d)]
    fn reference_a28ea788869f429d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a28ea788869f429d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c503fdb3136b2f59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C503FDB3136B2F59,
        GROUP_NAME,
        "count_rust_i_resets_s_at_c503fdb3136b2f59"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c503fdb3136b2f59)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c503fdb3136b2f59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c503fdb3136b2f59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c503fdb3136b2f59)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c503fdb3136b2f59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c503fdb3136b2f59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c503fdb3136b2f59)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c503fdb3136b2f59)]
    #[bench::space_run(args = (8usize), setup = setup_native_c503fdb3136b2f59)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c503fdb3136b2f59)]
    #[bench::alternating(args = (10usize), setup = setup_native_c503fdb3136b2f59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c503fdb3136b2f59)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c503fdb3136b2f59)]
    fn native_c503fdb3136b2f59(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c503fdb3136b2f59"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c503fdb3136b2f59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C503FDB3136B2F59,
        GROUP_NAME,
        "count_rust_i_resets_s_at_c503fdb3136b2f59"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c503fdb3136b2f59)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c503fdb3136b2f59)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c503fdb3136b2f59)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c503fdb3136b2f59)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c503fdb3136b2f59)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c503fdb3136b2f59)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c503fdb3136b2f59)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c503fdb3136b2f59)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c503fdb3136b2f59)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c503fdb3136b2f59)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c503fdb3136b2f59)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c503fdb3136b2f59)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c503fdb3136b2f59)]
    fn reference_c503fdb3136b2f59(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c503fdb3136b2f59"
        );
        std::hint::black_box(result)
    }
    fn setup_native_461955a3c82ef233(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_461955A3C82EF233,
        GROUP_NAME,
        "count_rust_s_a_z_461955a3c82ef233"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_461955a3c82ef233)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_461955a3c82ef233)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_461955a3c82ef233)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_461955a3c82ef233)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_461955a3c82ef233)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_461955a3c82ef233)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_461955a3c82ef233)]
    #[bench::zero_run(args = (7usize), setup = setup_native_461955a3c82ef233)]
    #[bench::space_run(args = (8usize), setup = setup_native_461955a3c82ef233)]
    #[bench::newline_run(args = (9usize), setup = setup_native_461955a3c82ef233)]
    #[bench::alternating(args = (10usize), setup = setup_native_461955a3c82ef233)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_461955a3c82ef233)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_461955a3c82ef233)]
    fn native_461955a3c82ef233(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_461955a3c82ef233"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_461955a3c82ef233(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_461955A3C82EF233,
        GROUP_NAME,
        "count_rust_s_a_z_461955a3c82ef233"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_461955a3c82ef233)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_461955a3c82ef233)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_461955a3c82ef233)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_461955a3c82ef233)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_461955a3c82ef233)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_461955a3c82ef233)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_461955a3c82ef233)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_461955a3c82ef233)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_461955a3c82ef233)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_461955a3c82ef233)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_461955a3c82ef233)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_461955a3c82ef233)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_461955a3c82ef233)]
    fn reference_461955a3c82ef233(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_461955a3c82ef233"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2a68f7114b95dbdc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2A68F7114B95DBDC,
        GROUP_NAME,
        "count_rust_pattern_2a68f7114b95dbdc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2a68f7114b95dbdc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2a68f7114b95dbdc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2a68f7114b95dbdc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2a68f7114b95dbdc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2a68f7114b95dbdc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2a68f7114b95dbdc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2a68f7114b95dbdc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2a68f7114b95dbdc)]
    #[bench::space_run(args = (8usize), setup = setup_native_2a68f7114b95dbdc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2a68f7114b95dbdc)]
    #[bench::alternating(args = (10usize), setup = setup_native_2a68f7114b95dbdc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2a68f7114b95dbdc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2a68f7114b95dbdc)]
    fn native_2a68f7114b95dbdc(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2a68f7114b95dbdc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2a68f7114b95dbdc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2A68F7114B95DBDC,
        GROUP_NAME,
        "count_rust_pattern_2a68f7114b95dbdc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2a68f7114b95dbdc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2a68f7114b95dbdc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2a68f7114b95dbdc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2a68f7114b95dbdc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2a68f7114b95dbdc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2a68f7114b95dbdc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2a68f7114b95dbdc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2a68f7114b95dbdc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2a68f7114b95dbdc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2a68f7114b95dbdc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2a68f7114b95dbdc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2a68f7114b95dbdc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2a68f7114b95dbdc)]
    fn reference_2a68f7114b95dbdc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2a68f7114b95dbdc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8379b765b00e47ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8379B765B00E47AD,
        GROUP_NAME,
        "count_rust_i_c_users_s_8379b765b00e47ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8379b765b00e47ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8379b765b00e47ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8379b765b00e47ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8379b765b00e47ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8379b765b00e47ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8379b765b00e47ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8379b765b00e47ad)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8379b765b00e47ad)]
    #[bench::space_run(args = (8usize), setup = setup_native_8379b765b00e47ad)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8379b765b00e47ad)]
    #[bench::alternating(args = (10usize), setup = setup_native_8379b765b00e47ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8379b765b00e47ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8379b765b00e47ad)]
    fn native_8379b765b00e47ad(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8379b765b00e47ad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8379b765b00e47ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8379B765B00E47AD,
        GROUP_NAME,
        "count_rust_i_c_users_s_8379b765b00e47ad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8379b765b00e47ad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8379b765b00e47ad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8379b765b00e47ad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8379b765b00e47ad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8379b765b00e47ad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8379b765b00e47ad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8379b765b00e47ad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8379b765b00e47ad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8379b765b00e47ad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8379b765b00e47ad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8379b765b00e47ad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8379b765b00e47ad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8379b765b00e47ad)]
    fn reference_8379b765b00e47ad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8379b765b00e47ad"
        );
        std::hint::black_box(result)
    }
    fn setup_native_312f68b8a2389eae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_312F68B8A2389EAE,
        GROUP_NAME,
        "count_rust_a_za_z0_9_312f68b8a2389eae"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_312f68b8a2389eae)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_312f68b8a2389eae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_312f68b8a2389eae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_312f68b8a2389eae)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_312f68b8a2389eae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_312f68b8a2389eae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_312f68b8a2389eae)]
    #[bench::zero_run(args = (7usize), setup = setup_native_312f68b8a2389eae)]
    #[bench::space_run(args = (8usize), setup = setup_native_312f68b8a2389eae)]
    #[bench::newline_run(args = (9usize), setup = setup_native_312f68b8a2389eae)]
    #[bench::alternating(args = (10usize), setup = setup_native_312f68b8a2389eae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_312f68b8a2389eae)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_312f68b8a2389eae)]
    fn native_312f68b8a2389eae(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_312f68b8a2389eae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_312f68b8a2389eae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_312F68B8A2389EAE,
        GROUP_NAME,
        "count_rust_a_za_z0_9_312f68b8a2389eae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_312f68b8a2389eae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_312f68b8a2389eae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_312f68b8a2389eae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_312f68b8a2389eae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_312f68b8a2389eae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_312f68b8a2389eae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_312f68b8a2389eae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_312f68b8a2389eae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_312f68b8a2389eae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_312f68b8a2389eae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_312f68b8a2389eae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_312f68b8a2389eae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_312f68b8a2389eae)]
    fn reference_312f68b8a2389eae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_312f68b8a2389eae"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f282ec8998a19f8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_F282EC8998A19F8C, GROUP_NAME, "count_rust_s_s_f282ec8998a19f8c")]
    #[bench::empty(args = (0usize), setup = setup_native_f282ec8998a19f8c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f282ec8998a19f8c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f282ec8998a19f8c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f282ec8998a19f8c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f282ec8998a19f8c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f282ec8998a19f8c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f282ec8998a19f8c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f282ec8998a19f8c)]
    #[bench::space_run(args = (8usize), setup = setup_native_f282ec8998a19f8c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f282ec8998a19f8c)]
    #[bench::alternating(args = (10usize), setup = setup_native_f282ec8998a19f8c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f282ec8998a19f8c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f282ec8998a19f8c)]
    fn native_f282ec8998a19f8c(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f282ec8998a19f8c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f282ec8998a19f8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F282EC8998A19F8C,
        GROUP_NAME,
        "count_rust_s_s_f282ec8998a19f8c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f282ec8998a19f8c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f282ec8998a19f8c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f282ec8998a19f8c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f282ec8998a19f8c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f282ec8998a19f8c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f282ec8998a19f8c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f282ec8998a19f8c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f282ec8998a19f8c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f282ec8998a19f8c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f282ec8998a19f8c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f282ec8998a19f8c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f282ec8998a19f8c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f282ec8998a19f8c)]
    fn reference_f282ec8998a19f8c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f282ec8998a19f8c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_65e24f3d60ccf6ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_65E24F3D60CCF6EA, GROUP_NAME, "count_rust_s_65e24f3d60ccf6ea")]
    #[bench::empty(args = (0usize), setup = setup_native_65e24f3d60ccf6ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_65e24f3d60ccf6ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_65e24f3d60ccf6ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_65e24f3d60ccf6ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_65e24f3d60ccf6ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_65e24f3d60ccf6ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_65e24f3d60ccf6ea)]
    #[bench::zero_run(args = (7usize), setup = setup_native_65e24f3d60ccf6ea)]
    #[bench::space_run(args = (8usize), setup = setup_native_65e24f3d60ccf6ea)]
    #[bench::newline_run(args = (9usize), setup = setup_native_65e24f3d60ccf6ea)]
    #[bench::alternating(args = (10usize), setup = setup_native_65e24f3d60ccf6ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_65e24f3d60ccf6ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_65e24f3d60ccf6ea)]
    fn native_65e24f3d60ccf6ea(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_65e24f3d60ccf6ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_65e24f3d60ccf6ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_65E24F3D60CCF6EA,
        GROUP_NAME,
        "count_rust_s_65e24f3d60ccf6ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_65e24f3d60ccf6ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_65e24f3d60ccf6ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_65e24f3d60ccf6ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_65e24f3d60ccf6ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_65e24f3d60ccf6ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_65e24f3d60ccf6ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_65e24f3d60ccf6ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_65e24f3d60ccf6ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_65e24f3d60ccf6ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_65e24f3d60ccf6ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_65e24f3d60ccf6ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_65e24f3d60ccf6ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_65e24f3d60ccf6ea)]
    fn reference_65e24f3d60ccf6ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_65e24f3d60ccf6ea"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b12f865e71e9a258(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B12F865E71E9A258,
        GROUP_NAME,
        "count_rust_i_w_d_a_b12f865e71e9a258"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b12f865e71e9a258)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b12f865e71e9a258)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b12f865e71e9a258)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b12f865e71e9a258)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b12f865e71e9a258)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b12f865e71e9a258)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b12f865e71e9a258)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b12f865e71e9a258)]
    #[bench::space_run(args = (8usize), setup = setup_native_b12f865e71e9a258)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b12f865e71e9a258)]
    #[bench::alternating(args = (10usize), setup = setup_native_b12f865e71e9a258)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b12f865e71e9a258)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b12f865e71e9a258)]
    fn native_b12f865e71e9a258(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b12f865e71e9a258"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b12f865e71e9a258(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B12F865E71E9A258,
        GROUP_NAME,
        "count_rust_i_w_d_a_b12f865e71e9a258"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b12f865e71e9a258)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b12f865e71e9a258)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b12f865e71e9a258)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b12f865e71e9a258)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b12f865e71e9a258)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b12f865e71e9a258)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b12f865e71e9a258)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b12f865e71e9a258)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b12f865e71e9a258)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b12f865e71e9a258)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b12f865e71e9a258)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b12f865e71e9a258)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b12f865e71e9a258)]
    fn reference_b12f865e71e9a258(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b12f865e71e9a258"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2503fe5c53fb6ea9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2503FE5C53FB6EA9,
        GROUP_NAME,
        "count_rust_s_inherits_s_s_2503fe5c53fb6ea9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2503fe5c53fb6ea9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2503fe5c53fb6ea9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2503fe5c53fb6ea9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2503fe5c53fb6ea9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2503fe5c53fb6ea9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2503fe5c53fb6ea9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2503fe5c53fb6ea9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2503fe5c53fb6ea9)]
    #[bench::space_run(args = (8usize), setup = setup_native_2503fe5c53fb6ea9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2503fe5c53fb6ea9)]
    #[bench::alternating(args = (10usize), setup = setup_native_2503fe5c53fb6ea9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2503fe5c53fb6ea9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2503fe5c53fb6ea9)]
    fn native_2503fe5c53fb6ea9(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2503fe5c53fb6ea9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2503fe5c53fb6ea9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2503FE5C53FB6EA9,
        GROUP_NAME,
        "count_rust_s_inherits_s_s_2503fe5c53fb6ea9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2503fe5c53fb6ea9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2503fe5c53fb6ea9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2503fe5c53fb6ea9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2503fe5c53fb6ea9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2503fe5c53fb6ea9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2503fe5c53fb6ea9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2503fe5c53fb6ea9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2503fe5c53fb6ea9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2503fe5c53fb6ea9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2503fe5c53fb6ea9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2503fe5c53fb6ea9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2503fe5c53fb6ea9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2503fe5c53fb6ea9)]
    fn reference_2503fe5c53fb6ea9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2503fe5c53fb6ea9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_49a3165dcf4a11fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_49A3165DCF4A11FC, GROUP_NAME, "count_rust_s_49a3165dcf4a11fc")]
    #[bench::empty(args = (0usize), setup = setup_native_49a3165dcf4a11fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_49a3165dcf4a11fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_49a3165dcf4a11fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_49a3165dcf4a11fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_49a3165dcf4a11fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_49a3165dcf4a11fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_49a3165dcf4a11fc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_49a3165dcf4a11fc)]
    #[bench::space_run(args = (8usize), setup = setup_native_49a3165dcf4a11fc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_49a3165dcf4a11fc)]
    #[bench::alternating(args = (10usize), setup = setup_native_49a3165dcf4a11fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_49a3165dcf4a11fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_49a3165dcf4a11fc)]
    fn native_49a3165dcf4a11fc(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_49a3165dcf4a11fc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_49a3165dcf4a11fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_49A3165DCF4A11FC,
        GROUP_NAME,
        "count_rust_s_49a3165dcf4a11fc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_49a3165dcf4a11fc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_49a3165dcf4a11fc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_49a3165dcf4a11fc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_49a3165dcf4a11fc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_49a3165dcf4a11fc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_49a3165dcf4a11fc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_49a3165dcf4a11fc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_49a3165dcf4a11fc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_49a3165dcf4a11fc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_49a3165dcf4a11fc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_49a3165dcf4a11fc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_49a3165dcf4a11fc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_49a3165dcf4a11fc)]
    fn reference_49a3165dcf4a11fc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_49a3165dcf4a11fc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0b932f5310c4a615(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0B932F5310C4A615,
        GROUP_NAME,
        "count_rust_a_za_z_3_0b932f5310c4a615"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0b932f5310c4a615)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0b932f5310c4a615)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0b932f5310c4a615)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0b932f5310c4a615)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0b932f5310c4a615)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0b932f5310c4a615)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0b932f5310c4a615)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0b932f5310c4a615)]
    #[bench::space_run(args = (8usize), setup = setup_native_0b932f5310c4a615)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0b932f5310c4a615)]
    #[bench::alternating(args = (10usize), setup = setup_native_0b932f5310c4a615)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0b932f5310c4a615)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0b932f5310c4a615)]
    fn native_0b932f5310c4a615(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0b932f5310c4a615"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0b932f5310c4a615(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0B932F5310C4A615,
        GROUP_NAME,
        "count_rust_a_za_z_3_0b932f5310c4a615"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0b932f5310c4a615)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0b932f5310c4a615)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0b932f5310c4a615)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0b932f5310c4a615)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0b932f5310c4a615)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0b932f5310c4a615)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0b932f5310c4a615)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0b932f5310c4a615)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0b932f5310c4a615)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0b932f5310c4a615)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0b932f5310c4a615)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0b932f5310c4a615)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0b932f5310c4a615)]
    fn reference_0b932f5310c4a615(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0b932f5310c4a615"
        );
        std::hint::black_box(result)
    }
    fn setup_native_046361d6b7b29c73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_046361D6B7B29C73,
        GROUP_NAME,
        "count_rust_d_4_d_2_046361d6b7b29c73"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_046361d6b7b29c73)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_046361d6b7b29c73)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_046361d6b7b29c73)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_046361d6b7b29c73)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_046361d6b7b29c73)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_046361d6b7b29c73)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_046361d6b7b29c73)]
    #[bench::zero_run(args = (7usize), setup = setup_native_046361d6b7b29c73)]
    #[bench::space_run(args = (8usize), setup = setup_native_046361d6b7b29c73)]
    #[bench::newline_run(args = (9usize), setup = setup_native_046361d6b7b29c73)]
    #[bench::alternating(args = (10usize), setup = setup_native_046361d6b7b29c73)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_046361d6b7b29c73)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_046361d6b7b29c73)]
    fn native_046361d6b7b29c73(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_046361d6b7b29c73"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_046361d6b7b29c73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_046361D6B7B29C73,
        GROUP_NAME,
        "count_rust_d_4_d_2_046361d6b7b29c73"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_046361d6b7b29c73)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_046361d6b7b29c73)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_046361d6b7b29c73)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_046361d6b7b29c73)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_046361d6b7b29c73)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_046361d6b7b29c73)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_046361d6b7b29c73)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_046361d6b7b29c73)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_046361d6b7b29c73)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_046361d6b7b29c73)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_046361d6b7b29c73)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_046361d6b7b29c73)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_046361d6b7b29c73)]
    fn reference_046361d6b7b29c73(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_046361d6b7b29c73"
        );
        std::hint::black_box(result)
    }
    fn setup_native_555126c179b99254(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_555126C179B99254,
        GROUP_NAME,
        "count_rust_next_dist_555126c179b99254"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_555126c179b99254)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_555126c179b99254)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_555126c179b99254)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_555126c179b99254)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_555126c179b99254)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_555126c179b99254)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_555126c179b99254)]
    #[bench::zero_run(args = (7usize), setup = setup_native_555126c179b99254)]
    #[bench::space_run(args = (8usize), setup = setup_native_555126c179b99254)]
    #[bench::newline_run(args = (9usize), setup = setup_native_555126c179b99254)]
    #[bench::alternating(args = (10usize), setup = setup_native_555126c179b99254)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_555126c179b99254)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_555126c179b99254)]
    fn native_555126c179b99254(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_555126c179b99254"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_555126c179b99254(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_555126C179B99254,
        GROUP_NAME,
        "count_rust_next_dist_555126c179b99254"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_555126c179b99254)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_555126c179b99254)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_555126c179b99254)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_555126c179b99254)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_555126c179b99254)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_555126c179b99254)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_555126c179b99254)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_555126c179b99254)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_555126c179b99254)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_555126c179b99254)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_555126c179b99254)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_555126c179b99254)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_555126c179b99254)]
    fn reference_555126c179b99254(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_555126c179b99254"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c081dc5f05e4c5cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C081DC5F05E4C5CF,
        GROUP_NAME,
        "count_rust_repo_0_9_c081dc5f05e4c5cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c081dc5f05e4c5cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c081dc5f05e4c5cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c081dc5f05e4c5cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c081dc5f05e4c5cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c081dc5f05e4c5cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c081dc5f05e4c5cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c081dc5f05e4c5cf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c081dc5f05e4c5cf)]
    #[bench::space_run(args = (8usize), setup = setup_native_c081dc5f05e4c5cf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c081dc5f05e4c5cf)]
    #[bench::alternating(args = (10usize), setup = setup_native_c081dc5f05e4c5cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c081dc5f05e4c5cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c081dc5f05e4c5cf)]
    fn native_c081dc5f05e4c5cf(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c081dc5f05e4c5cf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c081dc5f05e4c5cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C081DC5F05E4C5CF,
        GROUP_NAME,
        "count_rust_repo_0_9_c081dc5f05e4c5cf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c081dc5f05e4c5cf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c081dc5f05e4c5cf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c081dc5f05e4c5cf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c081dc5f05e4c5cf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c081dc5f05e4c5cf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c081dc5f05e4c5cf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c081dc5f05e4c5cf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c081dc5f05e4c5cf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c081dc5f05e4c5cf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c081dc5f05e4c5cf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c081dc5f05e4c5cf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c081dc5f05e4c5cf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c081dc5f05e4c5cf)]
    fn reference_c081dc5f05e4c5cf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c081dc5f05e4c5cf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0a89c28f5b3d2a6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0A89C28F5B3D2A6D,
        GROUP_NAME,
        "count_rust_pattern_0a89c28f5b3d2a6d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0a89c28f5b3d2a6d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0a89c28f5b3d2a6d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0a89c28f5b3d2a6d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0a89c28f5b3d2a6d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0a89c28f5b3d2a6d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0a89c28f5b3d2a6d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0a89c28f5b3d2a6d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0a89c28f5b3d2a6d)]
    #[bench::space_run(args = (8usize), setup = setup_native_0a89c28f5b3d2a6d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0a89c28f5b3d2a6d)]
    #[bench::alternating(args = (10usize), setup = setup_native_0a89c28f5b3d2a6d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0a89c28f5b3d2a6d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0a89c28f5b3d2a6d)]
    fn native_0a89c28f5b3d2a6d(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0a89c28f5b3d2a6d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0a89c28f5b3d2a6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0A89C28F5B3D2A6D,
        GROUP_NAME,
        "count_rust_pattern_0a89c28f5b3d2a6d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0a89c28f5b3d2a6d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0a89c28f5b3d2a6d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0a89c28f5b3d2a6d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0a89c28f5b3d2a6d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0a89c28f5b3d2a6d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0a89c28f5b3d2a6d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0a89c28f5b3d2a6d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0a89c28f5b3d2a6d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0a89c28f5b3d2a6d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0a89c28f5b3d2a6d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0a89c28f5b3d2a6d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0a89c28f5b3d2a6d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0a89c28f5b3d2a6d)]
    fn reference_0a89c28f5b3d2a6d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0a89c28f5b3d2a6d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f3d46cec354fc8d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_F3D46CEC354FC8D4, GROUP_NAME, "count_rust_s_f3d46cec354fc8d4")]
    #[bench::empty(args = (0usize), setup = setup_native_f3d46cec354fc8d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f3d46cec354fc8d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f3d46cec354fc8d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f3d46cec354fc8d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f3d46cec354fc8d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f3d46cec354fc8d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f3d46cec354fc8d4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f3d46cec354fc8d4)]
    #[bench::space_run(args = (8usize), setup = setup_native_f3d46cec354fc8d4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f3d46cec354fc8d4)]
    #[bench::alternating(args = (10usize), setup = setup_native_f3d46cec354fc8d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f3d46cec354fc8d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f3d46cec354fc8d4)]
    fn native_f3d46cec354fc8d4(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f3d46cec354fc8d4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f3d46cec354fc8d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F3D46CEC354FC8D4,
        GROUP_NAME,
        "count_rust_s_f3d46cec354fc8d4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f3d46cec354fc8d4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f3d46cec354fc8d4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f3d46cec354fc8d4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f3d46cec354fc8d4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f3d46cec354fc8d4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f3d46cec354fc8d4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f3d46cec354fc8d4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f3d46cec354fc8d4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f3d46cec354fc8d4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f3d46cec354fc8d4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f3d46cec354fc8d4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f3d46cec354fc8d4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f3d46cec354fc8d4)]
    fn reference_f3d46cec354fc8d4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f3d46cec354fc8d4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6215ef0b911f7032(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6215EF0B911F7032,
        GROUP_NAME,
        "count_rust_crate_name_c_extra_6215ef0b911f7032"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6215ef0b911f7032)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6215ef0b911f7032)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6215ef0b911f7032)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6215ef0b911f7032)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6215ef0b911f7032)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6215ef0b911f7032)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6215ef0b911f7032)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6215ef0b911f7032)]
    #[bench::space_run(args = (8usize), setup = setup_native_6215ef0b911f7032)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6215ef0b911f7032)]
    #[bench::alternating(args = (10usize), setup = setup_native_6215ef0b911f7032)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6215ef0b911f7032)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6215ef0b911f7032)]
    fn native_6215ef0b911f7032(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6215ef0b911f7032"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6215ef0b911f7032(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6215EF0B911F7032,
        GROUP_NAME,
        "count_rust_crate_name_c_extra_6215ef0b911f7032"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6215ef0b911f7032)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6215ef0b911f7032)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6215ef0b911f7032)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6215ef0b911f7032)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6215ef0b911f7032)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6215ef0b911f7032)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6215ef0b911f7032)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6215ef0b911f7032)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6215ef0b911f7032)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6215ef0b911f7032)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6215ef0b911f7032)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6215ef0b911f7032)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6215ef0b911f7032)]
    fn reference_6215ef0b911f7032(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6215ef0b911f7032"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a6f265f001a28dd9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A6F265F001A28DD9,
        GROUP_NAME,
        "count_rust_crate_name_c_metadata_a6f265f001a28dd9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a6f265f001a28dd9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a6f265f001a28dd9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a6f265f001a28dd9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a6f265f001a28dd9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a6f265f001a28dd9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a6f265f001a28dd9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a6f265f001a28dd9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a6f265f001a28dd9)]
    #[bench::space_run(args = (8usize), setup = setup_native_a6f265f001a28dd9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a6f265f001a28dd9)]
    #[bench::alternating(args = (10usize), setup = setup_native_a6f265f001a28dd9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a6f265f001a28dd9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a6f265f001a28dd9)]
    fn native_a6f265f001a28dd9(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a6f265f001a28dd9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a6f265f001a28dd9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A6F265F001A28DD9,
        GROUP_NAME,
        "count_rust_crate_name_c_metadata_a6f265f001a28dd9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a6f265f001a28dd9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a6f265f001a28dd9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a6f265f001a28dd9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a6f265f001a28dd9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a6f265f001a28dd9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a6f265f001a28dd9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a6f265f001a28dd9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a6f265f001a28dd9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a6f265f001a28dd9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a6f265f001a28dd9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a6f265f001a28dd9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a6f265f001a28dd9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a6f265f001a28dd9)]
    fn reference_a6f265f001a28dd9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a6f265f001a28dd9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_432dbbfd44cd3137(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_432DBBFD44CD3137,
        GROUP_NAME,
        "count_rust_href_432dbbfd44cd3137"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_432dbbfd44cd3137)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_432dbbfd44cd3137)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_432dbbfd44cd3137)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_432dbbfd44cd3137)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_432dbbfd44cd3137)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_432dbbfd44cd3137)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_432dbbfd44cd3137)]
    #[bench::zero_run(args = (7usize), setup = setup_native_432dbbfd44cd3137)]
    #[bench::space_run(args = (8usize), setup = setup_native_432dbbfd44cd3137)]
    #[bench::newline_run(args = (9usize), setup = setup_native_432dbbfd44cd3137)]
    #[bench::alternating(args = (10usize), setup = setup_native_432dbbfd44cd3137)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_432dbbfd44cd3137)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_432dbbfd44cd3137)]
    fn native_432dbbfd44cd3137(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_432dbbfd44cd3137"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_432dbbfd44cd3137(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_432DBBFD44CD3137,
        GROUP_NAME,
        "count_rust_href_432dbbfd44cd3137"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_432dbbfd44cd3137)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_432dbbfd44cd3137)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_432dbbfd44cd3137)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_432dbbfd44cd3137)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_432dbbfd44cd3137)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_432dbbfd44cd3137)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_432dbbfd44cd3137)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_432dbbfd44cd3137)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_432dbbfd44cd3137)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_432dbbfd44cd3137)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_432dbbfd44cd3137)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_432dbbfd44cd3137)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_432dbbfd44cd3137)]
    fn reference_432dbbfd44cd3137(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_432dbbfd44cd3137"
        );
        std::hint::black_box(result)
    }
    fn setup_native_15bd5141dabfd339(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_15BD5141DABFD339,
        GROUP_NAME,
        "count_rust_repo_0_9_15bd5141dabfd339"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_15bd5141dabfd339)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_15bd5141dabfd339)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_15bd5141dabfd339)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_15bd5141dabfd339)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_15bd5141dabfd339)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_15bd5141dabfd339)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_15bd5141dabfd339)]
    #[bench::zero_run(args = (7usize), setup = setup_native_15bd5141dabfd339)]
    #[bench::space_run(args = (8usize), setup = setup_native_15bd5141dabfd339)]
    #[bench::newline_run(args = (9usize), setup = setup_native_15bd5141dabfd339)]
    #[bench::alternating(args = (10usize), setup = setup_native_15bd5141dabfd339)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_15bd5141dabfd339)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_15bd5141dabfd339)]
    fn native_15bd5141dabfd339(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_15bd5141dabfd339"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_15bd5141dabfd339(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_15BD5141DABFD339,
        GROUP_NAME,
        "count_rust_repo_0_9_15bd5141dabfd339"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_15bd5141dabfd339)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_15bd5141dabfd339)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_15bd5141dabfd339)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_15bd5141dabfd339)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_15bd5141dabfd339)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_15bd5141dabfd339)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_15bd5141dabfd339)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_15bd5141dabfd339)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_15bd5141dabfd339)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_15bd5141dabfd339)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_15bd5141dabfd339)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_15bd5141dabfd339)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_15bd5141dabfd339)]
    fn reference_15bd5141dabfd339(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_15bd5141dabfd339"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5dacef3fad707d79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5DACEF3FAD707D79,
        GROUP_NAME,
        "count_rust_pattern_5dacef3fad707d79"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5dacef3fad707d79)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5dacef3fad707d79)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5dacef3fad707d79)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5dacef3fad707d79)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5dacef3fad707d79)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5dacef3fad707d79)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5dacef3fad707d79)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5dacef3fad707d79)]
    #[bench::space_run(args = (8usize), setup = setup_native_5dacef3fad707d79)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5dacef3fad707d79)]
    #[bench::alternating(args = (10usize), setup = setup_native_5dacef3fad707d79)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5dacef3fad707d79)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5dacef3fad707d79)]
    fn native_5dacef3fad707d79(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5dacef3fad707d79"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5dacef3fad707d79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5DACEF3FAD707D79,
        GROUP_NAME,
        "count_rust_pattern_5dacef3fad707d79"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5dacef3fad707d79)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5dacef3fad707d79)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5dacef3fad707d79)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5dacef3fad707d79)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5dacef3fad707d79)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5dacef3fad707d79)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5dacef3fad707d79)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5dacef3fad707d79)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5dacef3fad707d79)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5dacef3fad707d79)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5dacef3fad707d79)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5dacef3fad707d79)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5dacef3fad707d79)]
    fn reference_5dacef3fad707d79(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5dacef3fad707d79"
        );
        std::hint::black_box(result)
    }
    fn setup_native_377e5da090b27ce5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_377E5DA090B27CE5,
        GROUP_NAME,
        "count_rust_tenant_manifest_0_9a_377e5da090b27ce5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_377e5da090b27ce5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_377e5da090b27ce5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_377e5da090b27ce5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_377e5da090b27ce5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_377e5da090b27ce5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_377e5da090b27ce5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_377e5da090b27ce5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_377e5da090b27ce5)]
    #[bench::space_run(args = (8usize), setup = setup_native_377e5da090b27ce5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_377e5da090b27ce5)]
    #[bench::alternating(args = (10usize), setup = setup_native_377e5da090b27ce5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_377e5da090b27ce5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_377e5da090b27ce5)]
    fn native_377e5da090b27ce5(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_377e5da090b27ce5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_377e5da090b27ce5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_377E5DA090B27CE5,
        GROUP_NAME,
        "count_rust_tenant_manifest_0_9a_377e5da090b27ce5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_377e5da090b27ce5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_377e5da090b27ce5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_377e5da090b27ce5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_377e5da090b27ce5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_377e5da090b27ce5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_377e5da090b27ce5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_377e5da090b27ce5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_377e5da090b27ce5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_377e5da090b27ce5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_377e5da090b27ce5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_377e5da090b27ce5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_377e5da090b27ce5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_377e5da090b27ce5)]
    fn reference_377e5da090b27ce5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_377e5da090b27ce5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f7cb6f17ec3f2800(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_F7CB6F17EC3F2800, GROUP_NAME, "count_rust_a_f7cb6f17ec3f2800")]
    #[bench::empty(args = (0usize), setup = setup_native_f7cb6f17ec3f2800)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f7cb6f17ec3f2800)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f7cb6f17ec3f2800)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f7cb6f17ec3f2800)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f7cb6f17ec3f2800)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f7cb6f17ec3f2800)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f7cb6f17ec3f2800)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f7cb6f17ec3f2800)]
    #[bench::space_run(args = (8usize), setup = setup_native_f7cb6f17ec3f2800)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f7cb6f17ec3f2800)]
    #[bench::alternating(args = (10usize), setup = setup_native_f7cb6f17ec3f2800)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f7cb6f17ec3f2800)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f7cb6f17ec3f2800)]
    fn native_f7cb6f17ec3f2800(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f7cb6f17ec3f2800"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f7cb6f17ec3f2800(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F7CB6F17EC3F2800,
        GROUP_NAME,
        "count_rust_a_f7cb6f17ec3f2800"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f7cb6f17ec3f2800)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f7cb6f17ec3f2800)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f7cb6f17ec3f2800)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f7cb6f17ec3f2800)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f7cb6f17ec3f2800)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f7cb6f17ec3f2800)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f7cb6f17ec3f2800)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f7cb6f17ec3f2800)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f7cb6f17ec3f2800)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f7cb6f17ec3f2800)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f7cb6f17ec3f2800)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f7cb6f17ec3f2800)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f7cb6f17ec3f2800)]
    fn reference_f7cb6f17ec3f2800(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f7cb6f17ec3f2800"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f7cb7217ec3f2d19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_F7CB7217EC3F2D19, GROUP_NAME, "count_rust_b_f7cb7217ec3f2d19")]
    #[bench::empty(args = (0usize), setup = setup_native_f7cb7217ec3f2d19)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f7cb7217ec3f2d19)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f7cb7217ec3f2d19)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f7cb7217ec3f2d19)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f7cb7217ec3f2d19)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f7cb7217ec3f2d19)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f7cb7217ec3f2d19)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f7cb7217ec3f2d19)]
    #[bench::space_run(args = (8usize), setup = setup_native_f7cb7217ec3f2d19)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f7cb7217ec3f2d19)]
    #[bench::alternating(args = (10usize), setup = setup_native_f7cb7217ec3f2d19)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f7cb7217ec3f2d19)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f7cb7217ec3f2d19)]
    fn native_f7cb7217ec3f2d19(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f7cb7217ec3f2d19"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f7cb7217ec3f2d19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F7CB7217EC3F2D19,
        GROUP_NAME,
        "count_rust_b_f7cb7217ec3f2d19"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f7cb7217ec3f2d19)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f7cb7217ec3f2d19)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f7cb7217ec3f2d19)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f7cb7217ec3f2d19)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f7cb7217ec3f2d19)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f7cb7217ec3f2d19)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f7cb7217ec3f2d19)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f7cb7217ec3f2d19)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f7cb7217ec3f2d19)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f7cb7217ec3f2d19)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f7cb7217ec3f2d19)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f7cb7217ec3f2d19)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f7cb7217ec3f2d19)]
    fn reference_f7cb7217ec3f2d19(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f7cb7217ec3f2d19"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5454f3647f3395af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5454F3647F3395AF,
        GROUP_NAME,
        "count_rust_n_d_d_d_5454f3647f3395af"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5454f3647f3395af)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5454f3647f3395af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5454f3647f3395af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5454f3647f3395af)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5454f3647f3395af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5454f3647f3395af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5454f3647f3395af)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5454f3647f3395af)]
    #[bench::space_run(args = (8usize), setup = setup_native_5454f3647f3395af)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5454f3647f3395af)]
    #[bench::alternating(args = (10usize), setup = setup_native_5454f3647f3395af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5454f3647f3395af)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5454f3647f3395af)]
    fn native_5454f3647f3395af(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5454f3647f3395af"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5454f3647f3395af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5454F3647F3395AF,
        GROUP_NAME,
        "count_rust_n_d_d_d_5454f3647f3395af"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5454f3647f3395af)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5454f3647f3395af)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5454f3647f3395af)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5454f3647f3395af)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5454f3647f3395af)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5454f3647f3395af)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5454f3647f3395af)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5454f3647f3395af)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5454f3647f3395af)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5454f3647f3395af)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5454f3647f3395af)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5454f3647f3395af)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5454f3647f3395af)]
    fn reference_5454f3647f3395af(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5454f3647f3395af"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dffb339bc7f3b796(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DFFB339BC7F3B796,
        GROUP_NAME,
        "count_rust_s_0_9_s0x_dffb339bc7f3b796"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dffb339bc7f3b796)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dffb339bc7f3b796)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dffb339bc7f3b796)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dffb339bc7f3b796)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dffb339bc7f3b796)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dffb339bc7f3b796)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dffb339bc7f3b796)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dffb339bc7f3b796)]
    #[bench::space_run(args = (8usize), setup = setup_native_dffb339bc7f3b796)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dffb339bc7f3b796)]
    #[bench::alternating(args = (10usize), setup = setup_native_dffb339bc7f3b796)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dffb339bc7f3b796)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dffb339bc7f3b796)]
    fn native_dffb339bc7f3b796(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dffb339bc7f3b796"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dffb339bc7f3b796(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DFFB339BC7F3B796,
        GROUP_NAME,
        "count_rust_s_0_9_s0x_dffb339bc7f3b796"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dffb339bc7f3b796)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dffb339bc7f3b796)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dffb339bc7f3b796)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dffb339bc7f3b796)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dffb339bc7f3b796)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dffb339bc7f3b796)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dffb339bc7f3b796)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dffb339bc7f3b796)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dffb339bc7f3b796)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dffb339bc7f3b796)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dffb339bc7f3b796)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dffb339bc7f3b796)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dffb339bc7f3b796)]
    fn reference_dffb339bc7f3b796(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dffb339bc7f3b796"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2371b36cf1ca872e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2371B36CF1CA872E,
        GROUP_NAME,
        "count_rust_test_filter_2371b36cf1ca872e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2371b36cf1ca872e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2371b36cf1ca872e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2371b36cf1ca872e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2371b36cf1ca872e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2371b36cf1ca872e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2371b36cf1ca872e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2371b36cf1ca872e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2371b36cf1ca872e)]
    #[bench::space_run(args = (8usize), setup = setup_native_2371b36cf1ca872e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2371b36cf1ca872e)]
    #[bench::alternating(args = (10usize), setup = setup_native_2371b36cf1ca872e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2371b36cf1ca872e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2371b36cf1ca872e)]
    fn native_2371b36cf1ca872e(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2371b36cf1ca872e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2371b36cf1ca872e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2371B36CF1CA872E,
        GROUP_NAME,
        "count_rust_test_filter_2371b36cf1ca872e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2371b36cf1ca872e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2371b36cf1ca872e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2371b36cf1ca872e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2371b36cf1ca872e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2371b36cf1ca872e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2371b36cf1ca872e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2371b36cf1ca872e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2371b36cf1ca872e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2371b36cf1ca872e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2371b36cf1ca872e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2371b36cf1ca872e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2371b36cf1ca872e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2371b36cf1ca872e)]
    fn reference_2371b36cf1ca872e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2371b36cf1ca872e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_387e2d1730474951(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_387E2D1730474951,
        GROUP_NAME,
        "count_rust_declare_s_p_keyword_387e2d1730474951"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_387e2d1730474951)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_387e2d1730474951)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_387e2d1730474951)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_387e2d1730474951)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_387e2d1730474951)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_387e2d1730474951)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_387e2d1730474951)]
    #[bench::zero_run(args = (7usize), setup = setup_native_387e2d1730474951)]
    #[bench::space_run(args = (8usize), setup = setup_native_387e2d1730474951)]
    #[bench::newline_run(args = (9usize), setup = setup_native_387e2d1730474951)]
    #[bench::alternating(args = (10usize), setup = setup_native_387e2d1730474951)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_387e2d1730474951)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_387e2d1730474951)]
    fn native_387e2d1730474951(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_387e2d1730474951"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_387e2d1730474951(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_387E2D1730474951,
        GROUP_NAME,
        "count_rust_declare_s_p_keyword_387e2d1730474951"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_387e2d1730474951)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_387e2d1730474951)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_387e2d1730474951)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_387e2d1730474951)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_387e2d1730474951)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_387e2d1730474951)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_387e2d1730474951)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_387e2d1730474951)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_387e2d1730474951)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_387e2d1730474951)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_387e2d1730474951)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_387e2d1730474951)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_387e2d1730474951)]
    fn reference_387e2d1730474951(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_387e2d1730474951"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a33cb2cebf4da12d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A33CB2CEBF4DA12D,
        GROUP_NAME,
        "count_rust_i_spath_s_s_a33cb2cebf4da12d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a33cb2cebf4da12d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a33cb2cebf4da12d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a33cb2cebf4da12d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a33cb2cebf4da12d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a33cb2cebf4da12d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a33cb2cebf4da12d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a33cb2cebf4da12d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a33cb2cebf4da12d)]
    #[bench::space_run(args = (8usize), setup = setup_native_a33cb2cebf4da12d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a33cb2cebf4da12d)]
    #[bench::alternating(args = (10usize), setup = setup_native_a33cb2cebf4da12d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a33cb2cebf4da12d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a33cb2cebf4da12d)]
    fn native_a33cb2cebf4da12d(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a33cb2cebf4da12d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a33cb2cebf4da12d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A33CB2CEBF4DA12D,
        GROUP_NAME,
        "count_rust_i_spath_s_s_a33cb2cebf4da12d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a33cb2cebf4da12d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a33cb2cebf4da12d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a33cb2cebf4da12d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a33cb2cebf4da12d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a33cb2cebf4da12d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a33cb2cebf4da12d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a33cb2cebf4da12d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a33cb2cebf4da12d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a33cb2cebf4da12d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a33cb2cebf4da12d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a33cb2cebf4da12d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a33cb2cebf4da12d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a33cb2cebf4da12d)]
    fn reference_a33cb2cebf4da12d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a33cb2cebf4da12d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_48f42d5ecc264b29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_48F42D5ECC264B29,
        GROUP_NAME,
        "count_rust_i_stypes_s_s_48f42d5ecc264b29"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_48f42d5ecc264b29)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_48f42d5ecc264b29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_48f42d5ecc264b29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_48f42d5ecc264b29)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_48f42d5ecc264b29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_48f42d5ecc264b29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_48f42d5ecc264b29)]
    #[bench::zero_run(args = (7usize), setup = setup_native_48f42d5ecc264b29)]
    #[bench::space_run(args = (8usize), setup = setup_native_48f42d5ecc264b29)]
    #[bench::newline_run(args = (9usize), setup = setup_native_48f42d5ecc264b29)]
    #[bench::alternating(args = (10usize), setup = setup_native_48f42d5ecc264b29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_48f42d5ecc264b29)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_48f42d5ecc264b29)]
    fn native_48f42d5ecc264b29(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_48f42d5ecc264b29"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_48f42d5ecc264b29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_48F42D5ECC264B29,
        GROUP_NAME,
        "count_rust_i_stypes_s_s_48f42d5ecc264b29"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_48f42d5ecc264b29)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_48f42d5ecc264b29)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_48f42d5ecc264b29)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_48f42d5ecc264b29)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_48f42d5ecc264b29)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_48f42d5ecc264b29)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_48f42d5ecc264b29)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_48f42d5ecc264b29)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_48f42d5ecc264b29)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_48f42d5ecc264b29)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_48f42d5ecc264b29)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_48f42d5ecc264b29)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_48f42d5ecc264b29)]
    fn reference_48f42d5ecc264b29(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_48f42d5ecc264b29"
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
                criterion::BenchmarkId::new(NATIVE_FFA333782681A9F1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ffa333782681a9f1(regime);
                    bencher.iter(|| native_ffa333782681a9f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FFA333782681A9F1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ffa333782681a9f1(regime);
                    bencher.iter(|| reference_ffa333782681a9f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A28EA788869F429D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a28ea788869f429d(regime);
                    bencher.iter(|| native_a28ea788869f429d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A28EA788869F429D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a28ea788869f429d(regime);
                    bencher.iter(|| reference_a28ea788869f429d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C503FDB3136B2F59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c503fdb3136b2f59(regime);
                    bencher.iter(|| native_c503fdb3136b2f59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C503FDB3136B2F59.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c503fdb3136b2f59(regime);
                    bencher.iter(|| reference_c503fdb3136b2f59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_461955A3C82EF233.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_461955a3c82ef233(regime);
                    bencher.iter(|| native_461955a3c82ef233(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_461955A3C82EF233.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_461955a3c82ef233(regime);
                    bencher.iter(|| reference_461955a3c82ef233(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2A68F7114B95DBDC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2a68f7114b95dbdc(regime);
                    bencher.iter(|| native_2a68f7114b95dbdc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2A68F7114B95DBDC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2a68f7114b95dbdc(regime);
                    bencher.iter(|| reference_2a68f7114b95dbdc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8379B765B00E47AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8379b765b00e47ad(regime);
                    bencher.iter(|| native_8379b765b00e47ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8379B765B00E47AD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8379b765b00e47ad(regime);
                    bencher.iter(|| reference_8379b765b00e47ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_312F68B8A2389EAE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_312f68b8a2389eae(regime);
                    bencher.iter(|| native_312f68b8a2389eae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_312F68B8A2389EAE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_312f68b8a2389eae(regime);
                    bencher.iter(|| reference_312f68b8a2389eae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F282EC8998A19F8C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f282ec8998a19f8c(regime);
                    bencher.iter(|| native_f282ec8998a19f8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F282EC8998A19F8C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f282ec8998a19f8c(regime);
                    bencher.iter(|| reference_f282ec8998a19f8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_65E24F3D60CCF6EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_65e24f3d60ccf6ea(regime);
                    bencher.iter(|| native_65e24f3d60ccf6ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_65E24F3D60CCF6EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_65e24f3d60ccf6ea(regime);
                    bencher.iter(|| reference_65e24f3d60ccf6ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B12F865E71E9A258.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b12f865e71e9a258(regime);
                    bencher.iter(|| native_b12f865e71e9a258(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B12F865E71E9A258.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b12f865e71e9a258(regime);
                    bencher.iter(|| reference_b12f865e71e9a258(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2503FE5C53FB6EA9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2503fe5c53fb6ea9(regime);
                    bencher.iter(|| native_2503fe5c53fb6ea9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2503FE5C53FB6EA9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2503fe5c53fb6ea9(regime);
                    bencher.iter(|| reference_2503fe5c53fb6ea9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_49A3165DCF4A11FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_49a3165dcf4a11fc(regime);
                    bencher.iter(|| native_49a3165dcf4a11fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_49A3165DCF4A11FC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_49a3165dcf4a11fc(regime);
                    bencher.iter(|| reference_49a3165dcf4a11fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0B932F5310C4A615.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0b932f5310c4a615(regime);
                    bencher.iter(|| native_0b932f5310c4a615(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0B932F5310C4A615.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0b932f5310c4a615(regime);
                    bencher.iter(|| reference_0b932f5310c4a615(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_046361D6B7B29C73.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_046361d6b7b29c73(regime);
                    bencher.iter(|| native_046361d6b7b29c73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_046361D6B7B29C73.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_046361d6b7b29c73(regime);
                    bencher.iter(|| reference_046361d6b7b29c73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_555126C179B99254.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_555126c179b99254(regime);
                    bencher.iter(|| native_555126c179b99254(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_555126C179B99254.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_555126c179b99254(regime);
                    bencher.iter(|| reference_555126c179b99254(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C081DC5F05E4C5CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c081dc5f05e4c5cf(regime);
                    bencher.iter(|| native_c081dc5f05e4c5cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C081DC5F05E4C5CF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c081dc5f05e4c5cf(regime);
                    bencher.iter(|| reference_c081dc5f05e4c5cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0A89C28F5B3D2A6D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0a89c28f5b3d2a6d(regime);
                    bencher.iter(|| native_0a89c28f5b3d2a6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0A89C28F5B3D2A6D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0a89c28f5b3d2a6d(regime);
                    bencher.iter(|| reference_0a89c28f5b3d2a6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F3D46CEC354FC8D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f3d46cec354fc8d4(regime);
                    bencher.iter(|| native_f3d46cec354fc8d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F3D46CEC354FC8D4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f3d46cec354fc8d4(regime);
                    bencher.iter(|| reference_f3d46cec354fc8d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6215EF0B911F7032.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6215ef0b911f7032(regime);
                    bencher.iter(|| native_6215ef0b911f7032(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6215EF0B911F7032.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6215ef0b911f7032(regime);
                    bencher.iter(|| reference_6215ef0b911f7032(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A6F265F001A28DD9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a6f265f001a28dd9(regime);
                    bencher.iter(|| native_a6f265f001a28dd9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A6F265F001A28DD9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a6f265f001a28dd9(regime);
                    bencher.iter(|| reference_a6f265f001a28dd9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_432DBBFD44CD3137.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_432dbbfd44cd3137(regime);
                    bencher.iter(|| native_432dbbfd44cd3137(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_432DBBFD44CD3137.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_432dbbfd44cd3137(regime);
                    bencher.iter(|| reference_432dbbfd44cd3137(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_15BD5141DABFD339.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_15bd5141dabfd339(regime);
                    bencher.iter(|| native_15bd5141dabfd339(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_15BD5141DABFD339.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_15bd5141dabfd339(regime);
                    bencher.iter(|| reference_15bd5141dabfd339(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5DACEF3FAD707D79.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5dacef3fad707d79(regime);
                    bencher.iter(|| native_5dacef3fad707d79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5DACEF3FAD707D79.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5dacef3fad707d79(regime);
                    bencher.iter(|| reference_5dacef3fad707d79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_377E5DA090B27CE5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_377e5da090b27ce5(regime);
                    bencher.iter(|| native_377e5da090b27ce5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_377E5DA090B27CE5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_377e5da090b27ce5(regime);
                    bencher.iter(|| reference_377e5da090b27ce5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F7CB6F17EC3F2800.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f7cb6f17ec3f2800(regime);
                    bencher.iter(|| native_f7cb6f17ec3f2800(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F7CB6F17EC3F2800.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f7cb6f17ec3f2800(regime);
                    bencher.iter(|| reference_f7cb6f17ec3f2800(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F7CB7217EC3F2D19.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f7cb7217ec3f2d19(regime);
                    bencher.iter(|| native_f7cb7217ec3f2d19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F7CB7217EC3F2D19.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f7cb7217ec3f2d19(regime);
                    bencher.iter(|| reference_f7cb7217ec3f2d19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5454F3647F3395AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5454f3647f3395af(regime);
                    bencher.iter(|| native_5454f3647f3395af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5454F3647F3395AF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5454f3647f3395af(regime);
                    bencher.iter(|| reference_5454f3647f3395af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DFFB339BC7F3B796.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dffb339bc7f3b796(regime);
                    bencher.iter(|| native_dffb339bc7f3b796(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DFFB339BC7F3B796.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dffb339bc7f3b796(regime);
                    bencher.iter(|| reference_dffb339bc7f3b796(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2371B36CF1CA872E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2371b36cf1ca872e(regime);
                    bencher.iter(|| native_2371b36cf1ca872e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2371B36CF1CA872E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2371b36cf1ca872e(regime);
                    bencher.iter(|| reference_2371b36cf1ca872e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_387E2D1730474951.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_387e2d1730474951(regime);
                    bencher.iter(|| native_387e2d1730474951(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_387E2D1730474951.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_387e2d1730474951(regime);
                    bencher.iter(|| reference_387e2d1730474951(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A33CB2CEBF4DA12D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a33cb2cebf4da12d(regime);
                    bencher.iter(|| native_a33cb2cebf4da12d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A33CB2CEBF4DA12D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a33cb2cebf4da12d(regime);
                    bencher.iter(|| reference_a33cb2cebf4da12d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_48F42D5ECC264B29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_48f42d5ecc264b29(regime);
                    bencher.iter(|| native_48f42d5ecc264b29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_48F42D5ECC264B29.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_48f42d5ecc264b29(regime);
                    bencher.iter(|| reference_48f42d5ecc264b29(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_FFA333782681A9F1 , REFERENCE_FFA333782681A9F1 , NATIVE_A28EA788869F429D , REFERENCE_A28EA788869F429D , NATIVE_C503FDB3136B2F59 , REFERENCE_C503FDB3136B2F59 , NATIVE_461955A3C82EF233 , REFERENCE_461955A3C82EF233 , NATIVE_2A68F7114B95DBDC , REFERENCE_2A68F7114B95DBDC , NATIVE_8379B765B00E47AD , REFERENCE_8379B765B00E47AD , NATIVE_312F68B8A2389EAE , REFERENCE_312F68B8A2389EAE , NATIVE_F282EC8998A19F8C , REFERENCE_F282EC8998A19F8C , NATIVE_65E24F3D60CCF6EA , REFERENCE_65E24F3D60CCF6EA , NATIVE_B12F865E71E9A258 , REFERENCE_B12F865E71E9A258 , NATIVE_2503FE5C53FB6EA9 , REFERENCE_2503FE5C53FB6EA9 , NATIVE_49A3165DCF4A11FC , REFERENCE_49A3165DCF4A11FC , NATIVE_0B932F5310C4A615 , REFERENCE_0B932F5310C4A615 , NATIVE_046361D6B7B29C73 , REFERENCE_046361D6B7B29C73 , NATIVE_555126C179B99254 , REFERENCE_555126C179B99254 , NATIVE_C081DC5F05E4C5CF , REFERENCE_C081DC5F05E4C5CF , NATIVE_0A89C28F5B3D2A6D , REFERENCE_0A89C28F5B3D2A6D , NATIVE_F3D46CEC354FC8D4 , REFERENCE_F3D46CEC354FC8D4 , NATIVE_6215EF0B911F7032 , REFERENCE_6215EF0B911F7032 , NATIVE_A6F265F001A28DD9 , REFERENCE_A6F265F001A28DD9 , NATIVE_432DBBFD44CD3137 , REFERENCE_432DBBFD44CD3137 , NATIVE_15BD5141DABFD339 , REFERENCE_15BD5141DABFD339 , NATIVE_5DACEF3FAD707D79 , REFERENCE_5DACEF3FAD707D79 , NATIVE_377E5DA090B27CE5 , REFERENCE_377E5DA090B27CE5 , NATIVE_F7CB6F17EC3F2800 , REFERENCE_F7CB6F17EC3F2800 , NATIVE_F7CB7217EC3F2D19 , REFERENCE_F7CB7217EC3F2D19 , NATIVE_5454F3647F3395AF , REFERENCE_5454F3647F3395AF , NATIVE_DFFB339BC7F3B796 , REFERENCE_DFFB339BC7F3B796 , NATIVE_2371B36CF1CA872E , REFERENCE_2371B36CF1CA872E , NATIVE_387E2D1730474951 , REFERENCE_387E2D1730474951 , NATIVE_A33CB2CEBF4DA12D , REFERENCE_A33CB2CEBF4DA12D , NATIVE_48F42D5ECC264B29 , REFERENCE_48F42D5ECC264B29] , } , } ,);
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
