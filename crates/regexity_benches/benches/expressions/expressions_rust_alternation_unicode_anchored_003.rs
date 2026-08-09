//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_alternation_unicode_anchored_003";
regexity::regex!(
    Native0,
    "(?i)\\bwget\\b.*(--post-data|--post-file|--body-data|--body-file)",
    dialect = Rust
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "(?i)\\bcurl\\b.*(-X\\s*(POST|PUT|PATCH)|--data|--data-raw|--data-binary|-d\\s|-F\\s|--form|--upload-file|-T\\s)",
    dialect = Rust
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "(?m)\\btarget\\s+(\\w+)\\s*($|;|\\{)",
    dialect = Rust
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "\\bhttp\\.(?:get|post|put|patch|delete)\\(\\s*r?['\"]([^'\"]+)['\"]",
    dialect = Rust
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "(?i)\\b(?:expires?\\s+in|days?\\s+left|premium\\s+(?:active|expir(?:ed|ing))|api\\s+limit|quota\\s+used)\\b",
    dialect = Rust
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "(?i)\\b(?:https?|ftp|file)://[^\\s\\x{00}-\\x{1f}]+",
    dialect = Rust
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "(?i)\\b(?:Page \\d+ of \\d+|First page|Last page|Previous page|Next page|^\\d+ of \\d+$)\\b",
    dialect = Rust
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "(?i)\\b(?:password|secret|token)\\s*[:=]\\s*[\"']?[^\\s\"';,]{4,}[\"']?",
    dialect = Rust
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "\\b(?:\\d{4}[-\\s]?\\d{6}[-\\s]?\\d{5}|\\d{4}[-\\s]?\\d{4}[-\\s]?\\d{4}[-\\s]?\\d{4}|\\d{15,16})\\b",
    dialect = Rust
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "(?i)\\b(?:server|host|endpoint)=[^;]+;[^;\\n]*(?:password|sharedaccesskey)=[^;\\n]+",
    dialect = Rust
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "(?i)\\b(?:Skip to main content|Back to top|Main navigation|Site navigation)\\b",
    dialect = Rust
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "(?i)\\b(?:sk_live_[a-zA-Z0-9]{24,}|pk_test_[a-zA-Z0-9]{24,}|ghp_[a-zA-Z0-9]{36}|gho_[a-zA-Z0-9]{36}|AKIA[A-Z0-9]{16}|api[-_]?key[:=]\\s*['\"]?[a-zA-Z0-9_\\-]{20,}['\"]?)\\b",
    dialect = Rust
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "\\b(?:class|interface|object)\\s+[A-Za-z_]",
    dialect = Rust
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "(?i)(?:\\(|,)\\s*[`\"]?v[`\"]?\\s+(longblob|mediumblob|blob)\\b",
    dialect = Rust
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "(?i)[0-9](?:a|b|c|rc)[0-9]+(?:$|[^a-z0-9])",
    dialect = Rust
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "(?i)[\\s\\-–—]+(\\d{2,3})(?:\\s|\\(|\\.|\\[|$)",
    dialect = Rust
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, ".*\\.(test|spec)\\.[tj]sx?$", dialect = Rust);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Native17, "/iommu_groups/(\\d+)(/|$)", dialect = Rust);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Native18,
    "(?i)\\.(mkv|mp4|m4v|avi|webm|mov|ts)(\\?|$)",
    dialect = Rust
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Native19, "\\.([^0-9]|$)", dialect = Rust);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Native20,
    "(?is)<img\\b[^>]*\\bsrc\\s*=\\s*(?:\"([^\"]+)\"|'([^']+)'|([^\\s\"'=<>`]+))",
    dialect = Rust
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Native21,
    "#\\d+-\\d+\\.(js|mjs|cjs|jsx|ts|mts|cts|tsx)$",
    dialect = Rust
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Native22, "/pypi/[^/]*/(?:json|simple)$", dialect = Rust);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "(?:^|[;&|]\\s*|\\n)\\s*npm\\s+publish(?:\\s|$)",
    dialect = Rust
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Native24,
    "(?:^|[;&|]\\s*|\\n)\\s*cargo\\s+publish(?:\\s|$)",
    dialect = Rust
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Native25, "(?i)(?:^|[, ])\\s*[A-Z]{2}\\s*$", dialect = Rust);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Native26,
    "(?:^|\\s)\\$?\\d+[.,]\\d{2}-?\\s*$",
    dialect = Rust
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Native27, "(?:^|\\s)src\\s*=", dialect = Rust);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Native28,
    "(?:^|[,\\s])\"type\"\\s*:\\s*(?:['\"]service_account['\"']|service_account)(?:[,\\s]|$)",
    dialect = Rust
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Native29,
    "(?i)(?:^|[^a-z0-9])(?:trailer|teaser|tlr|trl|tra(?:iler)?|sneak[\\s.\\-_]?peek|preview|behind[\\s.\\-_]?the[\\s.\\-_]?scenes|featurette|making[\\s.\\-_]?of|deleted[\\s.\\-_]?scene|bloopers?|gag[\\s.\\-_]?reel|extras?|promo)(?:$|[^a-z0-9])",
    dialect = Rust
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Native30,
    "(?:^|[\\s&;<>|(])(?:run-s|npm-run-all2? .*(?:--sequential|--serial|-s))(?:$|[\\s&;<>|)])",
    dialect = Rust
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Native31,
    "(?i)(?:\\b|_)riscv_?64(?:gc)?(?:\\b|_)",
    dialect = Rust
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 14167usize,
        id: "4760d23b9edeb4f4",
        pattern: "(?i)\\bwget\\b.*(--post-data|--post-file|--body-data|--body-file)",
        engine: "Rust regex",
        url: "https://github.com/aaif-goose/goose/blob/8ae4e4ba02836529790f47109b8785e8b42843a7/crates/goose/src/security/egress_inspector.rs#L235",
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
        index: 14166usize,
        id: "998bf4f46dc0df62",
        pattern: "(?i)\\bcurl\\b.*(-X\\s*(POST|PUT|PATCH)|--data|--data-raw|--data-binary|-d\\s|-F\\s|--form|--upload-file|-T\\s)",
        engine: "Rust regex",
        url: "https://github.com/aaif-goose/goose/blob/8ae4e4ba02836529790f47109b8785e8b42843a7/crates/goose/src/security/egress_inspector.rs#L227",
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
        index: 1652usize,
        id: "43e2f0ef5e39248e",
        pattern: "(?m)\\btarget\\s+(\\w+)\\s*($|;|\\{)",
        engine: "Rust regex",
        url: "https://github.com/XAMPPRocky/tokei/blob/fa44e5194060305576514d59b850353643afbfc8/src/language/language_type.rs#L291",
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
        index: 14798usize,
        id: "cdd28bb8828d6696",
        pattern: "\\bhttp\\.(?:get|post|put|patch|delete)\\(\\s*r?['\"]([^'\"]+)['\"]",
        engine: "Rust regex",
        url: "https://github.com/jonathanong/no-mistakes/blob/e691b8cfed84cae682b0713e9299157201cc0557/crates/no-mistakes/src/codebase/lang_frontends/dart_http.rs#L44",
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
        index: 14496usize,
        id: "21a090f24b94c58f",
        pattern: "(?i)\\b(?:expires?\\s+in|days?\\s+left|premium\\s+(?:active|expir(?:ed|ing))|api\\s+limit|quota\\s+used)\\b",
        engine: "Rust regex",
        url: "https://github.com/harborstremio/harbor/blob/0117755855d3f43960bad3f9f62b69ef851d5991/harbor-core/src/trust.rs#L81",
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
        index: 14685usize,
        id: "7a6274d4aa8843ce",
        pattern: "(?i)\\b(?:https?|ftp|file)://[^\\s\\x{00}-\\x{1f}]+",
        engine: "Rust regex",
        url: "https://github.com/AppleLamps/grok-build/blob/1dfebd2cc3cdef281c4dfb0526e43cba2dfc8c2e/crates/codegen/xai-grok-pager/src/scrollback/text_selection.rs#L1253",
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
        index: 14282usize,
        id: "0837f0141feb8a85",
        pattern: "(?i)\\b(?:Page \\d+ of \\d+|First page|Last page|Previous page|Next page|^\\d+ of \\d+$)\\b",
        engine: "Rust regex",
        url: "https://github.com/xberg-io/xberg/blob/3025e8cbb22bd653443428a4ac352489a7f9b831/crates/xberg/src/text/quality.rs#L59",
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
        index: 14475usize,
        id: "a6d85001053dacc8",
        pattern: "(?i)\\b(?:password|secret|token)\\s*[:=]\\s*[\"']?[^\\s\"';,]{4,}[\"']?",
        engine: "Rust regex",
        url: "https://github.com/microsoft/agent-governance-toolkit/blob/46463ef8689433817fcc0c582a7881f515d4df15/agent-governance-rust/agentmesh-mcp/src/mcp/redactor.rs#L103",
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
        index: 14130usize,
        id: "3dfb20e59077c7f2",
        pattern: "\\b(?:\\d{4}[-\\s]?\\d{6}[-\\s]?\\d{5}|\\d{4}[-\\s]?\\d{4}[-\\s]?\\d{4}[-\\s]?\\d{4}|\\d{15,16})\\b",
        engine: "Rust regex",
        url: "https://github.com/memvid/memvid/blob/e6bd9f7b9c38cd8d5370fa0fc936ac1dcd751813/src/pii.rs#L108",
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
        index: 14474usize,
        id: "a636ea984804c31f",
        pattern: "(?i)\\b(?:server|host|endpoint)=[^;]+;[^;\\n]*(?:password|sharedaccesskey)=[^;\\n]+",
        engine: "Rust regex",
        url: "https://github.com/microsoft/agent-governance-toolkit/blob/46463ef8689433817fcc0c582a7881f515d4df15/agent-governance-rust/agentmesh-mcp/src/mcp/redactor.rs#L96",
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
        index: 14280usize,
        id: "4a6744959d8086ad",
        pattern: "(?i)\\b(?:Skip to main content|Back to top|Main navigation|Site navigation)\\b",
        engine: "Rust regex",
        url: "https://github.com/xberg-io/xberg/blob/3025e8cbb22bd653443428a4ac352489a7f9b831/crates/xberg/src/text/quality.rs#L52",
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
        index: 14131usize,
        id: "22bdb551c3c734b1",
        pattern: "(?i)\\b(?:sk_live_[a-zA-Z0-9]{24,}|pk_test_[a-zA-Z0-9]{24,}|ghp_[a-zA-Z0-9]{36}|gho_[a-zA-Z0-9]{36}|AKIA[A-Z0-9]{16}|api[-_]?key[:=]\\s*['\"]?[a-zA-Z0-9_\\-]{20,}['\"]?)\\b",
        engine: "Rust regex",
        url: "https://github.com/memvid/memvid/blob/e6bd9f7b9c38cd8d5370fa0fc936ac1dcd751813/src/pii.rs#L126",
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
        index: 14805usize,
        id: "89f6dc8fead01652",
        pattern: "\\b(?:class|interface|object)\\s+[A-Za-z_]",
        engine: "Rust regex",
        url: "https://github.com/jonathanong/no-mistakes/blob/e691b8cfed84cae682b0713e9299157201cc0557/crates/no-mistakes/src/codebase/lang_frontends/kotlin_http.rs#L53",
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
        index: 1431usize,
        id: "871cc10ea89cdc80",
        pattern: "(?i)(?:\\(|,)\\s*[`\"]?v[`\"]?\\s+(longblob|mediumblob|blob)\\b",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/common/meta/src/kv_backend/rds/mysql.rs#L54",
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
        index: 1485usize,
        id: "e0177bf269f5104e",
        pattern: "(?i)[0-9](?:a|b|c|rc)[0-9]+(?:$|[^a-z0-9])",
        engine: "Rust regex",
        url: "https://github.com/jdx/mise/blob/1b78447a2850cd245dcf1636ebd699fc09cdc989/src/plugins/mod.rs#L300",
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
        index: 14430usize,
        id: "3334ac20009b4556",
        pattern: "(?i)[\\s\\-–—]+(\\d{2,3})(?:\\s|\\(|\\.|\\[|$)",
        engine: "Rust regex",
        url: "https://github.com/sithilyapa717/Watch-local-host/blob/1882050cde3ddd67bbe8bccc0fed0762636c9233/desktop/src-tauri/src/paths.rs#L116",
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
        index: 3483usize,
        id: "0ac4f871df325c53",
        pattern: ".*\\.(test|spec)\\.[tj]sx?$",
        engine: "Rust regex",
        url: "https://github.com/oxc-project/oxc/blob/d5d3c76cf6ba69c197c3030aa7a18d5bf9f4066c/crates/oxc_linter/src/rules/vitest/consistent_test_filename.rs#L34",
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
        index: 14717usize,
        id: "34cbe5742d4ef271",
        pattern: "/iommu_groups/(\\d+)(/|$)",
        engine: "Rust regex",
        url: "https://github.com/kata-containers/kata-containers/blob/894e1956bb340752b30f7ad49879972234a0098c/src/runtime-rs/crates/hypervisor/src/device/driver/vfio_device/core.rs#L820",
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
        index: 14497usize,
        id: "f77ad5db90ed4999",
        pattern: "(?i)\\.(mkv|mp4|m4v|avi|webm|mov|ts)(\\?|$)",
        engine: "Rust regex",
        url: "https://github.com/harborstremio/harbor/blob/0117755855d3f43960bad3f9f62b69ef851d5991/harbor-core/src/trust.rs#L88",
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
        index: 14767usize,
        id: "3f1bf95ac0f2c6f0",
        pattern: "\\.([^0-9]|$)",
        engine: "Rust regex",
        url: "https://github.com/akmathur1/Kiku-/blob/cd500ae0f50757d97935d37cc0a43f12261dffc6/src/normalize.rs#L719",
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
        index: 14567usize,
        id: "664cf270e84427c7",
        pattern: "(?is)<img\\b[^>]*\\bsrc\\s*=\\s*(?:\"([^\"]+)\"|'([^']+)'|([^\\s\"'=<>`]+))",
        engine: "Rust regex",
        url: "https://github.com/alexncode/CYOA-Manager/blob/627ec29e5ebed41723adcc87cc986ed61a4205c9/src-tauri/src/commands.rs#L3875",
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
        index: 14078usize,
        id: "54a535a51b4bc51c",
        pattern: "#\\d+-\\d+\\.(js|mjs|cjs|jsx|ts|mts|cts|tsx)$",
        engine: "Rust regex",
        url: "https://github.com/denoland/deno/blob/1aa88c0388ba56970ec1bc7e8196bf688cb22ac9/cli/tools/coverage/mod.rs#L692",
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
        index: 3645usize,
        id: "6ec8fd09029b80b7",
        pattern: "/pypi/[^/]*/(?:json|simple)$",
        engine: "Rust regex",
        url: "https://github.com/jdx/mise/blob/1b78447a2850cd245dcf1636ebd699fc09cdc989/src/backend/pipx.rs#L723",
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
        index: 14164usize,
        id: "82c95017f080d8dd",
        pattern: "(?:^|[;&|]\\s*|\\n)\\s*npm\\s+publish(?:\\s|$)",
        engine: "Rust regex",
        url: "https://github.com/aaif-goose/goose/blob/8ae4e4ba02836529790f47109b8785e8b42843a7/crates/goose/src/security/egress_inspector.rs#L166",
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
        index: 14165usize,
        id: "bc330468d80a90d0",
        pattern: "(?:^|[;&|]\\s*|\\n)\\s*cargo\\s+publish(?:\\s|$)",
        engine: "Rust regex",
        url: "https://github.com/aaif-goose/goose/blob/8ae4e4ba02836529790f47109b8785e8b42843a7/crates/goose/src/security/egress_inspector.rs#L177",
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
        index: 14585usize,
        id: "2355e3013f93c5e8",
        pattern: "(?i)(?:^|[, ])\\s*[A-Z]{2}\\s*$",
        engine: "Rust regex",
        url: "https://github.com/Endle/beanbeaver-core/blob/9e5ec225c24611bb62ad28c8a8ba47ae05da3628/crates/receipt-core/src/merchant_details.rs#L41",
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
        index: 14594usize,
        id: "9185a7612cd15483",
        pattern: "(?:^|\\s)\\$?\\d+[.,]\\d{2}-?\\s*$",
        engine: "Rust regex",
        url: "https://github.com/Endle/beanbeaver-core/blob/9e5ec225c24611bb62ad28c8a8ba47ae05da3628/crates/receipt-core/src/merchant_details.rs#L131",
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
        index: 14815usize,
        id: "ffa0c913571b197e",
        pattern: "(?:^|\\s)src\\s*=",
        engine: "Rust regex",
        url: "https://github.com/runtarahq/runtara/blob/45680867bb7cd636bbd16691222d27aff7d3e082/crates/runtara-server/src/api/handlers/ui.rs#L227",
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
        index: 1044usize,
        id: "fa654845c03bc6c6",
        pattern: "(?:^|[,\\s])\"type\"\\s*:\\s*(?:['\"]service_account['\"']|service_account)(?:[,\\s]|$)",
        engine: "Rust regex",
        url: "https://github.com/biomejs/biome/blob/e2fc03669886732ac9c768aa00f3ffae46241848/crates/biome_js_analyze/src/lint/security/no_secrets.rs#L226",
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
        index: 14498usize,
        id: "7e225575f2af6b63",
        pattern: "(?i)(?:^|[^a-z0-9])(?:trailer|teaser|tlr|trl|tra(?:iler)?|sneak[\\s.\\-_]?peek|preview|behind[\\s.\\-_]?the[\\s.\\-_]?scenes|featurette|making[\\s.\\-_]?of|deleted[\\s.\\-_]?scene|bloopers?|gag[\\s.\\-_]?reel|extras?|promo)(?:$|[^a-z0-9])",
        engine: "Rust regex",
        url: "https://github.com/harborstremio/harbor/blob/0117755855d3f43960bad3f9f62b69ef851d5991/harbor-core/src/trust.rs#L91",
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
        index: 1051usize,
        id: "6f22adb9183a108a",
        pattern: "(?:^|[\\s&;<>|(])(?:run-s|npm-run-all2? .*(?:--sequential|--serial|-s))(?:$|[\\s&;<>|)])",
        engine: "Rust regex",
        url: "https://github.com/biomejs/biome/blob/e2fc03669886732ac9c768aa00f3ffae46241848/crates/biome_json_analyze/src/assist/source/use_sorted_package_json/sorters/scripts.rs#L130",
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
        index: 1445usize,
        id: "b5b6fe7b0e80ce4c",
        pattern: "(?i)(?:\\b|_)riscv_?64(?:gc)?(?:\\b|_)",
        engine: "Rust regex",
        url: "https://github.com/jdx/mise/blob/1b78447a2850cd245dcf1636ebd699fc09cdc989/src/backend/asset_matcher.rs#L164",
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
    fn setup_native_4760d23b9edeb4f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4760D23B9EDEB4F4,
        GROUP_NAME,
        "count_rust_i_bwget_b_post_4760d23b9edeb4f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4760d23b9edeb4f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4760d23b9edeb4f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4760d23b9edeb4f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4760d23b9edeb4f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4760d23b9edeb4f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4760d23b9edeb4f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4760d23b9edeb4f4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4760d23b9edeb4f4)]
    #[bench::space_run(args = (8usize), setup = setup_native_4760d23b9edeb4f4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4760d23b9edeb4f4)]
    #[bench::alternating(args = (10usize), setup = setup_native_4760d23b9edeb4f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4760d23b9edeb4f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4760d23b9edeb4f4)]
    fn native_4760d23b9edeb4f4(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4760d23b9edeb4f4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4760d23b9edeb4f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4760D23B9EDEB4F4,
        GROUP_NAME,
        "count_rust_i_bwget_b_post_4760d23b9edeb4f4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4760d23b9edeb4f4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4760d23b9edeb4f4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4760d23b9edeb4f4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4760d23b9edeb4f4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4760d23b9edeb4f4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4760d23b9edeb4f4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4760d23b9edeb4f4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4760d23b9edeb4f4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4760d23b9edeb4f4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4760d23b9edeb4f4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4760d23b9edeb4f4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4760d23b9edeb4f4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4760d23b9edeb4f4)]
    fn reference_4760d23b9edeb4f4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4760d23b9edeb4f4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_998bf4f46dc0df62(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_998BF4F46DC0DF62,
        GROUP_NAME,
        "count_rust_i_bcurl_b_x_998bf4f46dc0df62"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_998bf4f46dc0df62)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_998bf4f46dc0df62)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_998bf4f46dc0df62)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_998bf4f46dc0df62)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_998bf4f46dc0df62)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_998bf4f46dc0df62)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_998bf4f46dc0df62)]
    #[bench::zero_run(args = (7usize), setup = setup_native_998bf4f46dc0df62)]
    #[bench::space_run(args = (8usize), setup = setup_native_998bf4f46dc0df62)]
    #[bench::newline_run(args = (9usize), setup = setup_native_998bf4f46dc0df62)]
    #[bench::alternating(args = (10usize), setup = setup_native_998bf4f46dc0df62)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_998bf4f46dc0df62)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_998bf4f46dc0df62)]
    fn native_998bf4f46dc0df62(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_998bf4f46dc0df62"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_998bf4f46dc0df62(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_998BF4F46DC0DF62,
        GROUP_NAME,
        "count_rust_i_bcurl_b_x_998bf4f46dc0df62"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_998bf4f46dc0df62)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_998bf4f46dc0df62)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_998bf4f46dc0df62)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_998bf4f46dc0df62)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_998bf4f46dc0df62)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_998bf4f46dc0df62)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_998bf4f46dc0df62)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_998bf4f46dc0df62)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_998bf4f46dc0df62)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_998bf4f46dc0df62)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_998bf4f46dc0df62)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_998bf4f46dc0df62)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_998bf4f46dc0df62)]
    fn reference_998bf4f46dc0df62(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_998bf4f46dc0df62"
        );
        std::hint::black_box(result)
    }
    fn setup_native_43e2f0ef5e39248e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_43E2F0EF5E39248E,
        GROUP_NAME,
        "count_rust_m_btarget_s_w_43e2f0ef5e39248e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_43e2f0ef5e39248e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_43e2f0ef5e39248e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_43e2f0ef5e39248e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_43e2f0ef5e39248e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_43e2f0ef5e39248e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_43e2f0ef5e39248e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_43e2f0ef5e39248e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_43e2f0ef5e39248e)]
    #[bench::space_run(args = (8usize), setup = setup_native_43e2f0ef5e39248e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_43e2f0ef5e39248e)]
    #[bench::alternating(args = (10usize), setup = setup_native_43e2f0ef5e39248e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_43e2f0ef5e39248e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_43e2f0ef5e39248e)]
    fn native_43e2f0ef5e39248e(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_43e2f0ef5e39248e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_43e2f0ef5e39248e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_43E2F0EF5E39248E,
        GROUP_NAME,
        "count_rust_m_btarget_s_w_43e2f0ef5e39248e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_43e2f0ef5e39248e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_43e2f0ef5e39248e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_43e2f0ef5e39248e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_43e2f0ef5e39248e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_43e2f0ef5e39248e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_43e2f0ef5e39248e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_43e2f0ef5e39248e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_43e2f0ef5e39248e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_43e2f0ef5e39248e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_43e2f0ef5e39248e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_43e2f0ef5e39248e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_43e2f0ef5e39248e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_43e2f0ef5e39248e)]
    fn reference_43e2f0ef5e39248e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_43e2f0ef5e39248e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cdd28bb8828d6696(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CDD28BB8828D6696,
        GROUP_NAME,
        "count_rust_bhttp_get_post_put_cdd28bb8828d6696"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cdd28bb8828d6696)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cdd28bb8828d6696)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cdd28bb8828d6696)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cdd28bb8828d6696)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cdd28bb8828d6696)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cdd28bb8828d6696)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cdd28bb8828d6696)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cdd28bb8828d6696)]
    #[bench::space_run(args = (8usize), setup = setup_native_cdd28bb8828d6696)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cdd28bb8828d6696)]
    #[bench::alternating(args = (10usize), setup = setup_native_cdd28bb8828d6696)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cdd28bb8828d6696)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cdd28bb8828d6696)]
    fn native_cdd28bb8828d6696(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cdd28bb8828d6696"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cdd28bb8828d6696(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CDD28BB8828D6696,
        GROUP_NAME,
        "count_rust_bhttp_get_post_put_cdd28bb8828d6696"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cdd28bb8828d6696)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cdd28bb8828d6696)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cdd28bb8828d6696)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cdd28bb8828d6696)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cdd28bb8828d6696)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cdd28bb8828d6696)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cdd28bb8828d6696)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cdd28bb8828d6696)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cdd28bb8828d6696)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cdd28bb8828d6696)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cdd28bb8828d6696)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cdd28bb8828d6696)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cdd28bb8828d6696)]
    fn reference_cdd28bb8828d6696(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cdd28bb8828d6696"
        );
        std::hint::black_box(result)
    }
    fn setup_native_21a090f24b94c58f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_21A090F24B94C58F,
        GROUP_NAME,
        "count_rust_i_b_expires_s_21a090f24b94c58f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_21a090f24b94c58f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_21a090f24b94c58f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_21a090f24b94c58f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_21a090f24b94c58f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_21a090f24b94c58f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_21a090f24b94c58f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_21a090f24b94c58f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_21a090f24b94c58f)]
    #[bench::space_run(args = (8usize), setup = setup_native_21a090f24b94c58f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_21a090f24b94c58f)]
    #[bench::alternating(args = (10usize), setup = setup_native_21a090f24b94c58f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_21a090f24b94c58f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_21a090f24b94c58f)]
    fn native_21a090f24b94c58f(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_21a090f24b94c58f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_21a090f24b94c58f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_21A090F24B94C58F,
        GROUP_NAME,
        "count_rust_i_b_expires_s_21a090f24b94c58f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_21a090f24b94c58f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_21a090f24b94c58f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_21a090f24b94c58f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_21a090f24b94c58f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_21a090f24b94c58f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_21a090f24b94c58f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_21a090f24b94c58f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_21a090f24b94c58f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_21a090f24b94c58f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_21a090f24b94c58f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_21a090f24b94c58f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_21a090f24b94c58f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_21a090f24b94c58f)]
    fn reference_21a090f24b94c58f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_21a090f24b94c58f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7a6274d4aa8843ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7A6274D4AA8843CE,
        GROUP_NAME,
        "count_rust_i_b_https_ftp_7a6274d4aa8843ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7a6274d4aa8843ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7a6274d4aa8843ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7a6274d4aa8843ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7a6274d4aa8843ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7a6274d4aa8843ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7a6274d4aa8843ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7a6274d4aa8843ce)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7a6274d4aa8843ce)]
    #[bench::space_run(args = (8usize), setup = setup_native_7a6274d4aa8843ce)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7a6274d4aa8843ce)]
    #[bench::alternating(args = (10usize), setup = setup_native_7a6274d4aa8843ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7a6274d4aa8843ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7a6274d4aa8843ce)]
    fn native_7a6274d4aa8843ce(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7a6274d4aa8843ce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a6274d4aa8843ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A6274D4AA8843CE,
        GROUP_NAME,
        "count_rust_i_b_https_ftp_7a6274d4aa8843ce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a6274d4aa8843ce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a6274d4aa8843ce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a6274d4aa8843ce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a6274d4aa8843ce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a6274d4aa8843ce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a6274d4aa8843ce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a6274d4aa8843ce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a6274d4aa8843ce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a6274d4aa8843ce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a6274d4aa8843ce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a6274d4aa8843ce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a6274d4aa8843ce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a6274d4aa8843ce)]
    fn reference_7a6274d4aa8843ce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a6274d4aa8843ce"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0837f0141feb8a85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0837F0141FEB8A85,
        GROUP_NAME,
        "count_rust_i_b_page_d_0837f0141feb8a85"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0837f0141feb8a85)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0837f0141feb8a85)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0837f0141feb8a85)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0837f0141feb8a85)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0837f0141feb8a85)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0837f0141feb8a85)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0837f0141feb8a85)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0837f0141feb8a85)]
    #[bench::space_run(args = (8usize), setup = setup_native_0837f0141feb8a85)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0837f0141feb8a85)]
    #[bench::alternating(args = (10usize), setup = setup_native_0837f0141feb8a85)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0837f0141feb8a85)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0837f0141feb8a85)]
    fn native_0837f0141feb8a85(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0837f0141feb8a85"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0837f0141feb8a85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0837F0141FEB8A85,
        GROUP_NAME,
        "count_rust_i_b_page_d_0837f0141feb8a85"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0837f0141feb8a85)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0837f0141feb8a85)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0837f0141feb8a85)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0837f0141feb8a85)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0837f0141feb8a85)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0837f0141feb8a85)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0837f0141feb8a85)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0837f0141feb8a85)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0837f0141feb8a85)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0837f0141feb8a85)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0837f0141feb8a85)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0837f0141feb8a85)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0837f0141feb8a85)]
    fn reference_0837f0141feb8a85(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0837f0141feb8a85"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a6d85001053dacc8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A6D85001053DACC8,
        GROUP_NAME,
        "count_rust_i_b_password_secret_a6d85001053dacc8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a6d85001053dacc8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a6d85001053dacc8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a6d85001053dacc8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a6d85001053dacc8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a6d85001053dacc8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a6d85001053dacc8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a6d85001053dacc8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a6d85001053dacc8)]
    #[bench::space_run(args = (8usize), setup = setup_native_a6d85001053dacc8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a6d85001053dacc8)]
    #[bench::alternating(args = (10usize), setup = setup_native_a6d85001053dacc8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a6d85001053dacc8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a6d85001053dacc8)]
    fn native_a6d85001053dacc8(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a6d85001053dacc8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a6d85001053dacc8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A6D85001053DACC8,
        GROUP_NAME,
        "count_rust_i_b_password_secret_a6d85001053dacc8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a6d85001053dacc8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a6d85001053dacc8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a6d85001053dacc8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a6d85001053dacc8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a6d85001053dacc8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a6d85001053dacc8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a6d85001053dacc8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a6d85001053dacc8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a6d85001053dacc8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a6d85001053dacc8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a6d85001053dacc8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a6d85001053dacc8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a6d85001053dacc8)]
    fn reference_a6d85001053dacc8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a6d85001053dacc8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3dfb20e59077c7f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3DFB20E59077C7F2,
        GROUP_NAME,
        "count_rust_b_d_4_s_3dfb20e59077c7f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3dfb20e59077c7f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3dfb20e59077c7f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3dfb20e59077c7f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3dfb20e59077c7f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3dfb20e59077c7f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3dfb20e59077c7f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3dfb20e59077c7f2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3dfb20e59077c7f2)]
    #[bench::space_run(args = (8usize), setup = setup_native_3dfb20e59077c7f2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3dfb20e59077c7f2)]
    #[bench::alternating(args = (10usize), setup = setup_native_3dfb20e59077c7f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3dfb20e59077c7f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3dfb20e59077c7f2)]
    fn native_3dfb20e59077c7f2(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3dfb20e59077c7f2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3dfb20e59077c7f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3DFB20E59077C7F2,
        GROUP_NAME,
        "count_rust_b_d_4_s_3dfb20e59077c7f2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3dfb20e59077c7f2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3dfb20e59077c7f2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3dfb20e59077c7f2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3dfb20e59077c7f2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3dfb20e59077c7f2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3dfb20e59077c7f2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3dfb20e59077c7f2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3dfb20e59077c7f2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3dfb20e59077c7f2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3dfb20e59077c7f2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3dfb20e59077c7f2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3dfb20e59077c7f2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3dfb20e59077c7f2)]
    fn reference_3dfb20e59077c7f2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3dfb20e59077c7f2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a636ea984804c31f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A636EA984804C31F,
        GROUP_NAME,
        "count_rust_i_b_server_host_a636ea984804c31f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a636ea984804c31f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a636ea984804c31f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a636ea984804c31f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a636ea984804c31f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a636ea984804c31f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a636ea984804c31f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a636ea984804c31f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a636ea984804c31f)]
    #[bench::space_run(args = (8usize), setup = setup_native_a636ea984804c31f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a636ea984804c31f)]
    #[bench::alternating(args = (10usize), setup = setup_native_a636ea984804c31f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a636ea984804c31f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a636ea984804c31f)]
    fn native_a636ea984804c31f(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a636ea984804c31f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a636ea984804c31f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A636EA984804C31F,
        GROUP_NAME,
        "count_rust_i_b_server_host_a636ea984804c31f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a636ea984804c31f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a636ea984804c31f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a636ea984804c31f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a636ea984804c31f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a636ea984804c31f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a636ea984804c31f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a636ea984804c31f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a636ea984804c31f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a636ea984804c31f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a636ea984804c31f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a636ea984804c31f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a636ea984804c31f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a636ea984804c31f)]
    fn reference_a636ea984804c31f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a636ea984804c31f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4a6744959d8086ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4A6744959D8086AD,
        GROUP_NAME,
        "count_rust_i_b_skip_to_4a6744959d8086ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4a6744959d8086ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4a6744959d8086ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4a6744959d8086ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4a6744959d8086ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4a6744959d8086ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4a6744959d8086ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4a6744959d8086ad)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4a6744959d8086ad)]
    #[bench::space_run(args = (8usize), setup = setup_native_4a6744959d8086ad)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4a6744959d8086ad)]
    #[bench::alternating(args = (10usize), setup = setup_native_4a6744959d8086ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4a6744959d8086ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4a6744959d8086ad)]
    fn native_4a6744959d8086ad(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4a6744959d8086ad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4a6744959d8086ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4A6744959D8086AD,
        GROUP_NAME,
        "count_rust_i_b_skip_to_4a6744959d8086ad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4a6744959d8086ad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4a6744959d8086ad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4a6744959d8086ad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4a6744959d8086ad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4a6744959d8086ad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4a6744959d8086ad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4a6744959d8086ad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4a6744959d8086ad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4a6744959d8086ad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4a6744959d8086ad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4a6744959d8086ad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4a6744959d8086ad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4a6744959d8086ad)]
    fn reference_4a6744959d8086ad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4a6744959d8086ad"
        );
        std::hint::black_box(result)
    }
    fn setup_native_22bdb551c3c734b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_22BDB551C3C734B1,
        GROUP_NAME,
        "count_rust_i_b_sk_live_22bdb551c3c734b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_22bdb551c3c734b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_22bdb551c3c734b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_22bdb551c3c734b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_22bdb551c3c734b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_22bdb551c3c734b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_22bdb551c3c734b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_22bdb551c3c734b1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_22bdb551c3c734b1)]
    #[bench::space_run(args = (8usize), setup = setup_native_22bdb551c3c734b1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_22bdb551c3c734b1)]
    #[bench::alternating(args = (10usize), setup = setup_native_22bdb551c3c734b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_22bdb551c3c734b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_22bdb551c3c734b1)]
    fn native_22bdb551c3c734b1(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_22bdb551c3c734b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_22bdb551c3c734b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_22BDB551C3C734B1,
        GROUP_NAME,
        "count_rust_i_b_sk_live_22bdb551c3c734b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_22bdb551c3c734b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_22bdb551c3c734b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_22bdb551c3c734b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_22bdb551c3c734b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_22bdb551c3c734b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_22bdb551c3c734b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_22bdb551c3c734b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_22bdb551c3c734b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_22bdb551c3c734b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_22bdb551c3c734b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_22bdb551c3c734b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_22bdb551c3c734b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_22bdb551c3c734b1)]
    fn reference_22bdb551c3c734b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_22bdb551c3c734b1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_89f6dc8fead01652(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_89F6DC8FEAD01652,
        GROUP_NAME,
        "count_rust_b_class_interface_object_89f6dc8fead01652"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_89f6dc8fead01652)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_89f6dc8fead01652)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_89f6dc8fead01652)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_89f6dc8fead01652)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_89f6dc8fead01652)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_89f6dc8fead01652)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_89f6dc8fead01652)]
    #[bench::zero_run(args = (7usize), setup = setup_native_89f6dc8fead01652)]
    #[bench::space_run(args = (8usize), setup = setup_native_89f6dc8fead01652)]
    #[bench::newline_run(args = (9usize), setup = setup_native_89f6dc8fead01652)]
    #[bench::alternating(args = (10usize), setup = setup_native_89f6dc8fead01652)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_89f6dc8fead01652)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_89f6dc8fead01652)]
    fn native_89f6dc8fead01652(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_89f6dc8fead01652"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_89f6dc8fead01652(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_89F6DC8FEAD01652,
        GROUP_NAME,
        "count_rust_b_class_interface_object_89f6dc8fead01652"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_89f6dc8fead01652)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_89f6dc8fead01652)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_89f6dc8fead01652)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_89f6dc8fead01652)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_89f6dc8fead01652)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_89f6dc8fead01652)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_89f6dc8fead01652)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_89f6dc8fead01652)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_89f6dc8fead01652)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_89f6dc8fead01652)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_89f6dc8fead01652)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_89f6dc8fead01652)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_89f6dc8fead01652)]
    fn reference_89f6dc8fead01652(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_89f6dc8fead01652"
        );
        std::hint::black_box(result)
    }
    fn setup_native_871cc10ea89cdc80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_871CC10EA89CDC80,
        GROUP_NAME,
        "count_rust_i_s_v_s_871cc10ea89cdc80"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_871cc10ea89cdc80)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_871cc10ea89cdc80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_871cc10ea89cdc80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_871cc10ea89cdc80)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_871cc10ea89cdc80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_871cc10ea89cdc80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_871cc10ea89cdc80)]
    #[bench::zero_run(args = (7usize), setup = setup_native_871cc10ea89cdc80)]
    #[bench::space_run(args = (8usize), setup = setup_native_871cc10ea89cdc80)]
    #[bench::newline_run(args = (9usize), setup = setup_native_871cc10ea89cdc80)]
    #[bench::alternating(args = (10usize), setup = setup_native_871cc10ea89cdc80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_871cc10ea89cdc80)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_871cc10ea89cdc80)]
    fn native_871cc10ea89cdc80(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_871cc10ea89cdc80"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_871cc10ea89cdc80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_871CC10EA89CDC80,
        GROUP_NAME,
        "count_rust_i_s_v_s_871cc10ea89cdc80"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_871cc10ea89cdc80)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_871cc10ea89cdc80)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_871cc10ea89cdc80)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_871cc10ea89cdc80)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_871cc10ea89cdc80)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_871cc10ea89cdc80)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_871cc10ea89cdc80)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_871cc10ea89cdc80)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_871cc10ea89cdc80)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_871cc10ea89cdc80)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_871cc10ea89cdc80)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_871cc10ea89cdc80)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_871cc10ea89cdc80)]
    fn reference_871cc10ea89cdc80(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_871cc10ea89cdc80"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e0177bf269f5104e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E0177BF269F5104E,
        GROUP_NAME,
        "count_rust_i_0_9_a_e0177bf269f5104e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e0177bf269f5104e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e0177bf269f5104e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e0177bf269f5104e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e0177bf269f5104e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e0177bf269f5104e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e0177bf269f5104e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e0177bf269f5104e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e0177bf269f5104e)]
    #[bench::space_run(args = (8usize), setup = setup_native_e0177bf269f5104e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e0177bf269f5104e)]
    #[bench::alternating(args = (10usize), setup = setup_native_e0177bf269f5104e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e0177bf269f5104e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e0177bf269f5104e)]
    fn native_e0177bf269f5104e(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e0177bf269f5104e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0177bf269f5104e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0177BF269F5104E,
        GROUP_NAME,
        "count_rust_i_0_9_a_e0177bf269f5104e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0177bf269f5104e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0177bf269f5104e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0177bf269f5104e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0177bf269f5104e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0177bf269f5104e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0177bf269f5104e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0177bf269f5104e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0177bf269f5104e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0177bf269f5104e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0177bf269f5104e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0177bf269f5104e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0177bf269f5104e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0177bf269f5104e)]
    fn reference_e0177bf269f5104e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0177bf269f5104e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3334ac20009b4556(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3334AC20009B4556,
        GROUP_NAME,
        "count_rust_i_s_d_2_3334ac20009b4556"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3334ac20009b4556)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3334ac20009b4556)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3334ac20009b4556)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3334ac20009b4556)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3334ac20009b4556)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3334ac20009b4556)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3334ac20009b4556)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3334ac20009b4556)]
    #[bench::space_run(args = (8usize), setup = setup_native_3334ac20009b4556)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3334ac20009b4556)]
    #[bench::alternating(args = (10usize), setup = setup_native_3334ac20009b4556)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3334ac20009b4556)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3334ac20009b4556)]
    fn native_3334ac20009b4556(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3334ac20009b4556"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3334ac20009b4556(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3334AC20009B4556,
        GROUP_NAME,
        "count_rust_i_s_d_2_3334ac20009b4556"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3334ac20009b4556)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3334ac20009b4556)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3334ac20009b4556)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3334ac20009b4556)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3334ac20009b4556)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3334ac20009b4556)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3334ac20009b4556)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3334ac20009b4556)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3334ac20009b4556)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3334ac20009b4556)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3334ac20009b4556)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3334ac20009b4556)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3334ac20009b4556)]
    fn reference_3334ac20009b4556(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3334ac20009b4556"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0ac4f871df325c53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0AC4F871DF325C53,
        GROUP_NAME,
        "count_rust_test_spec_tj_sx_0ac4f871df325c53"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0ac4f871df325c53)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0ac4f871df325c53)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0ac4f871df325c53)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0ac4f871df325c53)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0ac4f871df325c53)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0ac4f871df325c53)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0ac4f871df325c53)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0ac4f871df325c53)]
    #[bench::space_run(args = (8usize), setup = setup_native_0ac4f871df325c53)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0ac4f871df325c53)]
    #[bench::alternating(args = (10usize), setup = setup_native_0ac4f871df325c53)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0ac4f871df325c53)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0ac4f871df325c53)]
    fn native_0ac4f871df325c53(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0ac4f871df325c53"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0ac4f871df325c53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0AC4F871DF325C53,
        GROUP_NAME,
        "count_rust_test_spec_tj_sx_0ac4f871df325c53"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0ac4f871df325c53)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0ac4f871df325c53)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0ac4f871df325c53)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0ac4f871df325c53)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0ac4f871df325c53)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0ac4f871df325c53)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0ac4f871df325c53)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0ac4f871df325c53)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0ac4f871df325c53)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0ac4f871df325c53)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0ac4f871df325c53)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0ac4f871df325c53)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0ac4f871df325c53)]
    fn reference_0ac4f871df325c53(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0ac4f871df325c53"
        );
        std::hint::black_box(result)
    }
    fn setup_native_34cbe5742d4ef271(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_34CBE5742D4EF271,
        GROUP_NAME,
        "count_rust_iommu_groups_d_34cbe5742d4ef271"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_34cbe5742d4ef271)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_34cbe5742d4ef271)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_34cbe5742d4ef271)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_34cbe5742d4ef271)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_34cbe5742d4ef271)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_34cbe5742d4ef271)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_34cbe5742d4ef271)]
    #[bench::zero_run(args = (7usize), setup = setup_native_34cbe5742d4ef271)]
    #[bench::space_run(args = (8usize), setup = setup_native_34cbe5742d4ef271)]
    #[bench::newline_run(args = (9usize), setup = setup_native_34cbe5742d4ef271)]
    #[bench::alternating(args = (10usize), setup = setup_native_34cbe5742d4ef271)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_34cbe5742d4ef271)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_34cbe5742d4ef271)]
    fn native_34cbe5742d4ef271(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_34cbe5742d4ef271"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_34cbe5742d4ef271(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_34CBE5742D4EF271,
        GROUP_NAME,
        "count_rust_iommu_groups_d_34cbe5742d4ef271"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_34cbe5742d4ef271)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_34cbe5742d4ef271)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_34cbe5742d4ef271)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_34cbe5742d4ef271)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_34cbe5742d4ef271)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_34cbe5742d4ef271)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_34cbe5742d4ef271)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_34cbe5742d4ef271)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_34cbe5742d4ef271)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_34cbe5742d4ef271)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_34cbe5742d4ef271)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_34cbe5742d4ef271)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_34cbe5742d4ef271)]
    fn reference_34cbe5742d4ef271(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_34cbe5742d4ef271"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f77ad5db90ed4999(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F77AD5DB90ED4999,
        GROUP_NAME,
        "count_rust_i_mkv_mp4_m4v_f77ad5db90ed4999"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f77ad5db90ed4999)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f77ad5db90ed4999)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f77ad5db90ed4999)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f77ad5db90ed4999)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f77ad5db90ed4999)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f77ad5db90ed4999)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f77ad5db90ed4999)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f77ad5db90ed4999)]
    #[bench::space_run(args = (8usize), setup = setup_native_f77ad5db90ed4999)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f77ad5db90ed4999)]
    #[bench::alternating(args = (10usize), setup = setup_native_f77ad5db90ed4999)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f77ad5db90ed4999)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f77ad5db90ed4999)]
    fn native_f77ad5db90ed4999(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f77ad5db90ed4999"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f77ad5db90ed4999(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F77AD5DB90ED4999,
        GROUP_NAME,
        "count_rust_i_mkv_mp4_m4v_f77ad5db90ed4999"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f77ad5db90ed4999)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f77ad5db90ed4999)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f77ad5db90ed4999)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f77ad5db90ed4999)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f77ad5db90ed4999)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f77ad5db90ed4999)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f77ad5db90ed4999)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f77ad5db90ed4999)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f77ad5db90ed4999)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f77ad5db90ed4999)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f77ad5db90ed4999)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f77ad5db90ed4999)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f77ad5db90ed4999)]
    fn reference_f77ad5db90ed4999(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f77ad5db90ed4999"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3f1bf95ac0f2c6f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_3F1BF95AC0F2C6F0, GROUP_NAME, "count_rust_0_9_3f1bf95ac0f2c6f0")]
    #[bench::empty(args = (0usize), setup = setup_native_3f1bf95ac0f2c6f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3f1bf95ac0f2c6f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3f1bf95ac0f2c6f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3f1bf95ac0f2c6f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3f1bf95ac0f2c6f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3f1bf95ac0f2c6f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3f1bf95ac0f2c6f0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3f1bf95ac0f2c6f0)]
    #[bench::space_run(args = (8usize), setup = setup_native_3f1bf95ac0f2c6f0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3f1bf95ac0f2c6f0)]
    #[bench::alternating(args = (10usize), setup = setup_native_3f1bf95ac0f2c6f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3f1bf95ac0f2c6f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3f1bf95ac0f2c6f0)]
    fn native_3f1bf95ac0f2c6f0(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3f1bf95ac0f2c6f0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3f1bf95ac0f2c6f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3F1BF95AC0F2C6F0,
        GROUP_NAME,
        "count_rust_0_9_3f1bf95ac0f2c6f0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3f1bf95ac0f2c6f0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3f1bf95ac0f2c6f0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3f1bf95ac0f2c6f0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3f1bf95ac0f2c6f0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3f1bf95ac0f2c6f0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3f1bf95ac0f2c6f0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3f1bf95ac0f2c6f0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3f1bf95ac0f2c6f0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3f1bf95ac0f2c6f0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3f1bf95ac0f2c6f0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3f1bf95ac0f2c6f0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3f1bf95ac0f2c6f0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3f1bf95ac0f2c6f0)]
    fn reference_3f1bf95ac0f2c6f0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3f1bf95ac0f2c6f0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_664cf270e84427c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_664CF270E84427C7,
        GROUP_NAME,
        "count_rust_is_img_b_bsrc_664cf270e84427c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_664cf270e84427c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_664cf270e84427c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_664cf270e84427c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_664cf270e84427c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_664cf270e84427c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_664cf270e84427c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_664cf270e84427c7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_664cf270e84427c7)]
    #[bench::space_run(args = (8usize), setup = setup_native_664cf270e84427c7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_664cf270e84427c7)]
    #[bench::alternating(args = (10usize), setup = setup_native_664cf270e84427c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_664cf270e84427c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_664cf270e84427c7)]
    fn native_664cf270e84427c7(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_664cf270e84427c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_664cf270e84427c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_664CF270E84427C7,
        GROUP_NAME,
        "count_rust_is_img_b_bsrc_664cf270e84427c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_664cf270e84427c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_664cf270e84427c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_664cf270e84427c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_664cf270e84427c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_664cf270e84427c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_664cf270e84427c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_664cf270e84427c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_664cf270e84427c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_664cf270e84427c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_664cf270e84427c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_664cf270e84427c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_664cf270e84427c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_664cf270e84427c7)]
    fn reference_664cf270e84427c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_664cf270e84427c7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_54a535a51b4bc51c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_54A535A51B4BC51C,
        GROUP_NAME,
        "count_rust_d_d_js_mjs_54a535a51b4bc51c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_54a535a51b4bc51c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_54a535a51b4bc51c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_54a535a51b4bc51c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_54a535a51b4bc51c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_54a535a51b4bc51c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_54a535a51b4bc51c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_54a535a51b4bc51c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_54a535a51b4bc51c)]
    #[bench::space_run(args = (8usize), setup = setup_native_54a535a51b4bc51c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_54a535a51b4bc51c)]
    #[bench::alternating(args = (10usize), setup = setup_native_54a535a51b4bc51c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_54a535a51b4bc51c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_54a535a51b4bc51c)]
    fn native_54a535a51b4bc51c(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_54a535a51b4bc51c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_54a535a51b4bc51c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_54A535A51B4BC51C,
        GROUP_NAME,
        "count_rust_d_d_js_mjs_54a535a51b4bc51c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_54a535a51b4bc51c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_54a535a51b4bc51c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_54a535a51b4bc51c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_54a535a51b4bc51c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_54a535a51b4bc51c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_54a535a51b4bc51c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_54a535a51b4bc51c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_54a535a51b4bc51c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_54a535a51b4bc51c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_54a535a51b4bc51c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_54a535a51b4bc51c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_54a535a51b4bc51c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_54a535a51b4bc51c)]
    fn reference_54a535a51b4bc51c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_54a535a51b4bc51c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6ec8fd09029b80b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6EC8FD09029B80B7,
        GROUP_NAME,
        "count_rust_pypi_json_simple_6ec8fd09029b80b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6ec8fd09029b80b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6ec8fd09029b80b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6ec8fd09029b80b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6ec8fd09029b80b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6ec8fd09029b80b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6ec8fd09029b80b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6ec8fd09029b80b7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6ec8fd09029b80b7)]
    #[bench::space_run(args = (8usize), setup = setup_native_6ec8fd09029b80b7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6ec8fd09029b80b7)]
    #[bench::alternating(args = (10usize), setup = setup_native_6ec8fd09029b80b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6ec8fd09029b80b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6ec8fd09029b80b7)]
    fn native_6ec8fd09029b80b7(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6ec8fd09029b80b7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6ec8fd09029b80b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6EC8FD09029B80B7,
        GROUP_NAME,
        "count_rust_pypi_json_simple_6ec8fd09029b80b7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6ec8fd09029b80b7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6ec8fd09029b80b7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6ec8fd09029b80b7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6ec8fd09029b80b7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6ec8fd09029b80b7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6ec8fd09029b80b7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6ec8fd09029b80b7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6ec8fd09029b80b7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6ec8fd09029b80b7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6ec8fd09029b80b7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6ec8fd09029b80b7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6ec8fd09029b80b7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6ec8fd09029b80b7)]
    fn reference_6ec8fd09029b80b7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6ec8fd09029b80b7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_82c95017f080d8dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_82C95017F080D8DD,
        GROUP_NAME,
        "count_rust_s_n_s_npm_82c95017f080d8dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_82c95017f080d8dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_82c95017f080d8dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_82c95017f080d8dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_82c95017f080d8dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_82c95017f080d8dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_82c95017f080d8dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_82c95017f080d8dd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_82c95017f080d8dd)]
    #[bench::space_run(args = (8usize), setup = setup_native_82c95017f080d8dd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_82c95017f080d8dd)]
    #[bench::alternating(args = (10usize), setup = setup_native_82c95017f080d8dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_82c95017f080d8dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_82c95017f080d8dd)]
    fn native_82c95017f080d8dd(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_82c95017f080d8dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_82c95017f080d8dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_82C95017F080D8DD,
        GROUP_NAME,
        "count_rust_s_n_s_npm_82c95017f080d8dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_82c95017f080d8dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_82c95017f080d8dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_82c95017f080d8dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_82c95017f080d8dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_82c95017f080d8dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_82c95017f080d8dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_82c95017f080d8dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_82c95017f080d8dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_82c95017f080d8dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_82c95017f080d8dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_82c95017f080d8dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_82c95017f080d8dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_82c95017f080d8dd)]
    fn reference_82c95017f080d8dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_82c95017f080d8dd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bc330468d80a90d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BC330468D80A90D0,
        GROUP_NAME,
        "count_rust_s_n_s_cargo_bc330468d80a90d0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bc330468d80a90d0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bc330468d80a90d0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bc330468d80a90d0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bc330468d80a90d0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bc330468d80a90d0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bc330468d80a90d0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bc330468d80a90d0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bc330468d80a90d0)]
    #[bench::space_run(args = (8usize), setup = setup_native_bc330468d80a90d0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bc330468d80a90d0)]
    #[bench::alternating(args = (10usize), setup = setup_native_bc330468d80a90d0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bc330468d80a90d0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bc330468d80a90d0)]
    fn native_bc330468d80a90d0(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bc330468d80a90d0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bc330468d80a90d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BC330468D80A90D0,
        GROUP_NAME,
        "count_rust_s_n_s_cargo_bc330468d80a90d0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bc330468d80a90d0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bc330468d80a90d0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bc330468d80a90d0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bc330468d80a90d0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bc330468d80a90d0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bc330468d80a90d0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bc330468d80a90d0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bc330468d80a90d0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bc330468d80a90d0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bc330468d80a90d0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bc330468d80a90d0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bc330468d80a90d0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bc330468d80a90d0)]
    fn reference_bc330468d80a90d0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bc330468d80a90d0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2355e3013f93c5e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2355E3013F93C5E8,
        GROUP_NAME,
        "count_rust_i_s_a_z_2355e3013f93c5e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2355e3013f93c5e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2355e3013f93c5e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2355e3013f93c5e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2355e3013f93c5e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2355e3013f93c5e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2355e3013f93c5e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2355e3013f93c5e8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2355e3013f93c5e8)]
    #[bench::space_run(args = (8usize), setup = setup_native_2355e3013f93c5e8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2355e3013f93c5e8)]
    #[bench::alternating(args = (10usize), setup = setup_native_2355e3013f93c5e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2355e3013f93c5e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2355e3013f93c5e8)]
    fn native_2355e3013f93c5e8(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2355e3013f93c5e8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2355e3013f93c5e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2355E3013F93C5E8,
        GROUP_NAME,
        "count_rust_i_s_a_z_2355e3013f93c5e8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2355e3013f93c5e8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2355e3013f93c5e8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2355e3013f93c5e8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2355e3013f93c5e8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2355e3013f93c5e8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2355e3013f93c5e8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2355e3013f93c5e8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2355e3013f93c5e8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2355e3013f93c5e8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2355e3013f93c5e8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2355e3013f93c5e8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2355e3013f93c5e8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2355e3013f93c5e8)]
    fn reference_2355e3013f93c5e8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2355e3013f93c5e8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9185a7612cd15483(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9185A7612CD15483,
        GROUP_NAME,
        "count_rust_s_d_d_2_9185a7612cd15483"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9185a7612cd15483)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9185a7612cd15483)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9185a7612cd15483)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9185a7612cd15483)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9185a7612cd15483)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9185a7612cd15483)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9185a7612cd15483)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9185a7612cd15483)]
    #[bench::space_run(args = (8usize), setup = setup_native_9185a7612cd15483)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9185a7612cd15483)]
    #[bench::alternating(args = (10usize), setup = setup_native_9185a7612cd15483)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9185a7612cd15483)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9185a7612cd15483)]
    fn native_9185a7612cd15483(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9185a7612cd15483"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9185a7612cd15483(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9185A7612CD15483,
        GROUP_NAME,
        "count_rust_s_d_d_2_9185a7612cd15483"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9185a7612cd15483)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9185a7612cd15483)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9185a7612cd15483)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9185a7612cd15483)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9185a7612cd15483)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9185a7612cd15483)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9185a7612cd15483)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9185a7612cd15483)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9185a7612cd15483)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9185a7612cd15483)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9185a7612cd15483)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9185a7612cd15483)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9185a7612cd15483)]
    fn reference_9185a7612cd15483(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9185a7612cd15483"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ffa0c913571b197e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FFA0C913571B197E,
        GROUP_NAME,
        "count_rust_s_src_s_ffa0c913571b197e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ffa0c913571b197e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ffa0c913571b197e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ffa0c913571b197e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ffa0c913571b197e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ffa0c913571b197e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ffa0c913571b197e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ffa0c913571b197e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ffa0c913571b197e)]
    #[bench::space_run(args = (8usize), setup = setup_native_ffa0c913571b197e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ffa0c913571b197e)]
    #[bench::alternating(args = (10usize), setup = setup_native_ffa0c913571b197e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ffa0c913571b197e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ffa0c913571b197e)]
    fn native_ffa0c913571b197e(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ffa0c913571b197e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ffa0c913571b197e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FFA0C913571B197E,
        GROUP_NAME,
        "count_rust_s_src_s_ffa0c913571b197e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ffa0c913571b197e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ffa0c913571b197e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ffa0c913571b197e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ffa0c913571b197e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ffa0c913571b197e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ffa0c913571b197e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ffa0c913571b197e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ffa0c913571b197e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ffa0c913571b197e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ffa0c913571b197e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ffa0c913571b197e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ffa0c913571b197e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ffa0c913571b197e)]
    fn reference_ffa0c913571b197e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ffa0c913571b197e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fa654845c03bc6c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FA654845C03BC6C6,
        GROUP_NAME,
        "count_rust_s_type_s_s_fa654845c03bc6c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fa654845c03bc6c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fa654845c03bc6c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fa654845c03bc6c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fa654845c03bc6c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fa654845c03bc6c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fa654845c03bc6c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fa654845c03bc6c6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fa654845c03bc6c6)]
    #[bench::space_run(args = (8usize), setup = setup_native_fa654845c03bc6c6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fa654845c03bc6c6)]
    #[bench::alternating(args = (10usize), setup = setup_native_fa654845c03bc6c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fa654845c03bc6c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fa654845c03bc6c6)]
    fn native_fa654845c03bc6c6(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fa654845c03bc6c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa654845c03bc6c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA654845C03BC6C6,
        GROUP_NAME,
        "count_rust_s_type_s_s_fa654845c03bc6c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa654845c03bc6c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa654845c03bc6c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa654845c03bc6c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa654845c03bc6c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa654845c03bc6c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa654845c03bc6c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa654845c03bc6c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa654845c03bc6c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa654845c03bc6c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa654845c03bc6c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa654845c03bc6c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa654845c03bc6c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa654845c03bc6c6)]
    fn reference_fa654845c03bc6c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa654845c03bc6c6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7e225575f2af6b63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7E225575F2AF6B63,
        GROUP_NAME,
        "count_rust_i_a_z0_9_7e225575f2af6b63"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7e225575f2af6b63)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7e225575f2af6b63)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7e225575f2af6b63)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7e225575f2af6b63)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7e225575f2af6b63)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7e225575f2af6b63)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7e225575f2af6b63)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7e225575f2af6b63)]
    #[bench::space_run(args = (8usize), setup = setup_native_7e225575f2af6b63)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7e225575f2af6b63)]
    #[bench::alternating(args = (10usize), setup = setup_native_7e225575f2af6b63)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7e225575f2af6b63)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7e225575f2af6b63)]
    fn native_7e225575f2af6b63(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7e225575f2af6b63"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7e225575f2af6b63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7E225575F2AF6B63,
        GROUP_NAME,
        "count_rust_i_a_z0_9_7e225575f2af6b63"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7e225575f2af6b63)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7e225575f2af6b63)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7e225575f2af6b63)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7e225575f2af6b63)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7e225575f2af6b63)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7e225575f2af6b63)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7e225575f2af6b63)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7e225575f2af6b63)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7e225575f2af6b63)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7e225575f2af6b63)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7e225575f2af6b63)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7e225575f2af6b63)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7e225575f2af6b63)]
    fn reference_7e225575f2af6b63(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7e225575f2af6b63"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6f22adb9183a108a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6F22ADB9183A108A,
        GROUP_NAME,
        "count_rust_s_run_s_npm_6f22adb9183a108a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6f22adb9183a108a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6f22adb9183a108a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6f22adb9183a108a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6f22adb9183a108a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6f22adb9183a108a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6f22adb9183a108a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6f22adb9183a108a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6f22adb9183a108a)]
    #[bench::space_run(args = (8usize), setup = setup_native_6f22adb9183a108a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6f22adb9183a108a)]
    #[bench::alternating(args = (10usize), setup = setup_native_6f22adb9183a108a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6f22adb9183a108a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6f22adb9183a108a)]
    fn native_6f22adb9183a108a(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6f22adb9183a108a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6f22adb9183a108a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6F22ADB9183A108A,
        GROUP_NAME,
        "count_rust_s_run_s_npm_6f22adb9183a108a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6f22adb9183a108a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6f22adb9183a108a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6f22adb9183a108a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6f22adb9183a108a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6f22adb9183a108a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6f22adb9183a108a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6f22adb9183a108a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6f22adb9183a108a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6f22adb9183a108a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6f22adb9183a108a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6f22adb9183a108a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6f22adb9183a108a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6f22adb9183a108a)]
    fn reference_6f22adb9183a108a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6f22adb9183a108a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b5b6fe7b0e80ce4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B5B6FE7B0E80CE4C,
        GROUP_NAME,
        "count_rust_i_b_riscv_64_b5b6fe7b0e80ce4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b5b6fe7b0e80ce4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b5b6fe7b0e80ce4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b5b6fe7b0e80ce4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b5b6fe7b0e80ce4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b5b6fe7b0e80ce4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b5b6fe7b0e80ce4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b5b6fe7b0e80ce4c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b5b6fe7b0e80ce4c)]
    #[bench::space_run(args = (8usize), setup = setup_native_b5b6fe7b0e80ce4c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b5b6fe7b0e80ce4c)]
    #[bench::alternating(args = (10usize), setup = setup_native_b5b6fe7b0e80ce4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b5b6fe7b0e80ce4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b5b6fe7b0e80ce4c)]
    fn native_b5b6fe7b0e80ce4c(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b5b6fe7b0e80ce4c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b5b6fe7b0e80ce4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B5B6FE7B0E80CE4C,
        GROUP_NAME,
        "count_rust_i_b_riscv_64_b5b6fe7b0e80ce4c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b5b6fe7b0e80ce4c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b5b6fe7b0e80ce4c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b5b6fe7b0e80ce4c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b5b6fe7b0e80ce4c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b5b6fe7b0e80ce4c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b5b6fe7b0e80ce4c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b5b6fe7b0e80ce4c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b5b6fe7b0e80ce4c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b5b6fe7b0e80ce4c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b5b6fe7b0e80ce4c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b5b6fe7b0e80ce4c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b5b6fe7b0e80ce4c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b5b6fe7b0e80ce4c)]
    fn reference_b5b6fe7b0e80ce4c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b5b6fe7b0e80ce4c"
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
                criterion::BenchmarkId::new(NATIVE_4760D23B9EDEB4F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4760d23b9edeb4f4(regime);
                    bencher.iter(|| native_4760d23b9edeb4f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4760D23B9EDEB4F4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4760d23b9edeb4f4(regime);
                    bencher.iter(|| reference_4760d23b9edeb4f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_998BF4F46DC0DF62.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_998bf4f46dc0df62(regime);
                    bencher.iter(|| native_998bf4f46dc0df62(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_998BF4F46DC0DF62.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_998bf4f46dc0df62(regime);
                    bencher.iter(|| reference_998bf4f46dc0df62(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_43E2F0EF5E39248E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_43e2f0ef5e39248e(regime);
                    bencher.iter(|| native_43e2f0ef5e39248e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_43E2F0EF5E39248E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_43e2f0ef5e39248e(regime);
                    bencher.iter(|| reference_43e2f0ef5e39248e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CDD28BB8828D6696.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cdd28bb8828d6696(regime);
                    bencher.iter(|| native_cdd28bb8828d6696(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CDD28BB8828D6696.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cdd28bb8828d6696(regime);
                    bencher.iter(|| reference_cdd28bb8828d6696(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_21A090F24B94C58F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_21a090f24b94c58f(regime);
                    bencher.iter(|| native_21a090f24b94c58f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_21A090F24B94C58F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_21a090f24b94c58f(regime);
                    bencher.iter(|| reference_21a090f24b94c58f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7A6274D4AA8843CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7a6274d4aa8843ce(regime);
                    bencher.iter(|| native_7a6274d4aa8843ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A6274D4AA8843CE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a6274d4aa8843ce(regime);
                    bencher.iter(|| reference_7a6274d4aa8843ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0837F0141FEB8A85.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0837f0141feb8a85(regime);
                    bencher.iter(|| native_0837f0141feb8a85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0837F0141FEB8A85.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0837f0141feb8a85(regime);
                    bencher.iter(|| reference_0837f0141feb8a85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A6D85001053DACC8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a6d85001053dacc8(regime);
                    bencher.iter(|| native_a6d85001053dacc8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A6D85001053DACC8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a6d85001053dacc8(regime);
                    bencher.iter(|| reference_a6d85001053dacc8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3DFB20E59077C7F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3dfb20e59077c7f2(regime);
                    bencher.iter(|| native_3dfb20e59077c7f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3DFB20E59077C7F2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3dfb20e59077c7f2(regime);
                    bencher.iter(|| reference_3dfb20e59077c7f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A636EA984804C31F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a636ea984804c31f(regime);
                    bencher.iter(|| native_a636ea984804c31f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A636EA984804C31F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a636ea984804c31f(regime);
                    bencher.iter(|| reference_a636ea984804c31f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4A6744959D8086AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4a6744959d8086ad(regime);
                    bencher.iter(|| native_4a6744959d8086ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4A6744959D8086AD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4a6744959d8086ad(regime);
                    bencher.iter(|| reference_4a6744959d8086ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_22BDB551C3C734B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_22bdb551c3c734b1(regime);
                    bencher.iter(|| native_22bdb551c3c734b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_22BDB551C3C734B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_22bdb551c3c734b1(regime);
                    bencher.iter(|| reference_22bdb551c3c734b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_89F6DC8FEAD01652.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_89f6dc8fead01652(regime);
                    bencher.iter(|| native_89f6dc8fead01652(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_89F6DC8FEAD01652.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_89f6dc8fead01652(regime);
                    bencher.iter(|| reference_89f6dc8fead01652(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_871CC10EA89CDC80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_871cc10ea89cdc80(regime);
                    bencher.iter(|| native_871cc10ea89cdc80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_871CC10EA89CDC80.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_871cc10ea89cdc80(regime);
                    bencher.iter(|| reference_871cc10ea89cdc80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E0177BF269F5104E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e0177bf269f5104e(regime);
                    bencher.iter(|| native_e0177bf269f5104e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0177BF269F5104E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0177bf269f5104e(regime);
                    bencher.iter(|| reference_e0177bf269f5104e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3334AC20009B4556.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3334ac20009b4556(regime);
                    bencher.iter(|| native_3334ac20009b4556(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3334AC20009B4556.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3334ac20009b4556(regime);
                    bencher.iter(|| reference_3334ac20009b4556(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0AC4F871DF325C53.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0ac4f871df325c53(regime);
                    bencher.iter(|| native_0ac4f871df325c53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0AC4F871DF325C53.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0ac4f871df325c53(regime);
                    bencher.iter(|| reference_0ac4f871df325c53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_34CBE5742D4EF271.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_34cbe5742d4ef271(regime);
                    bencher.iter(|| native_34cbe5742d4ef271(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_34CBE5742D4EF271.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_34cbe5742d4ef271(regime);
                    bencher.iter(|| reference_34cbe5742d4ef271(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F77AD5DB90ED4999.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f77ad5db90ed4999(regime);
                    bencher.iter(|| native_f77ad5db90ed4999(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F77AD5DB90ED4999.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f77ad5db90ed4999(regime);
                    bencher.iter(|| reference_f77ad5db90ed4999(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3F1BF95AC0F2C6F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3f1bf95ac0f2c6f0(regime);
                    bencher.iter(|| native_3f1bf95ac0f2c6f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3F1BF95AC0F2C6F0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3f1bf95ac0f2c6f0(regime);
                    bencher.iter(|| reference_3f1bf95ac0f2c6f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_664CF270E84427C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_664cf270e84427c7(regime);
                    bencher.iter(|| native_664cf270e84427c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_664CF270E84427C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_664cf270e84427c7(regime);
                    bencher.iter(|| reference_664cf270e84427c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_54A535A51B4BC51C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_54a535a51b4bc51c(regime);
                    bencher.iter(|| native_54a535a51b4bc51c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_54A535A51B4BC51C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_54a535a51b4bc51c(regime);
                    bencher.iter(|| reference_54a535a51b4bc51c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6EC8FD09029B80B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6ec8fd09029b80b7(regime);
                    bencher.iter(|| native_6ec8fd09029b80b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6EC8FD09029B80B7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6ec8fd09029b80b7(regime);
                    bencher.iter(|| reference_6ec8fd09029b80b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_82C95017F080D8DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_82c95017f080d8dd(regime);
                    bencher.iter(|| native_82c95017f080d8dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_82C95017F080D8DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_82c95017f080d8dd(regime);
                    bencher.iter(|| reference_82c95017f080d8dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BC330468D80A90D0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bc330468d80a90d0(regime);
                    bencher.iter(|| native_bc330468d80a90d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BC330468D80A90D0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bc330468d80a90d0(regime);
                    bencher.iter(|| reference_bc330468d80a90d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2355E3013F93C5E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2355e3013f93c5e8(regime);
                    bencher.iter(|| native_2355e3013f93c5e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2355E3013F93C5E8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2355e3013f93c5e8(regime);
                    bencher.iter(|| reference_2355e3013f93c5e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9185A7612CD15483.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9185a7612cd15483(regime);
                    bencher.iter(|| native_9185a7612cd15483(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9185A7612CD15483.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9185a7612cd15483(regime);
                    bencher.iter(|| reference_9185a7612cd15483(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FFA0C913571B197E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ffa0c913571b197e(regime);
                    bencher.iter(|| native_ffa0c913571b197e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FFA0C913571B197E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ffa0c913571b197e(regime);
                    bencher.iter(|| reference_ffa0c913571b197e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FA654845C03BC6C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fa654845c03bc6c6(regime);
                    bencher.iter(|| native_fa654845c03bc6c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA654845C03BC6C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa654845c03bc6c6(regime);
                    bencher.iter(|| reference_fa654845c03bc6c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7E225575F2AF6B63.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7e225575f2af6b63(regime);
                    bencher.iter(|| native_7e225575f2af6b63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7E225575F2AF6B63.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7e225575f2af6b63(regime);
                    bencher.iter(|| reference_7e225575f2af6b63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6F22ADB9183A108A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6f22adb9183a108a(regime);
                    bencher.iter(|| native_6f22adb9183a108a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6F22ADB9183A108A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6f22adb9183a108a(regime);
                    bencher.iter(|| reference_6f22adb9183a108a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B5B6FE7B0E80CE4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b5b6fe7b0e80ce4c(regime);
                    bencher.iter(|| native_b5b6fe7b0e80ce4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B5B6FE7B0E80CE4C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b5b6fe7b0e80ce4c(regime);
                    bencher.iter(|| reference_b5b6fe7b0e80ce4c(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_4760D23B9EDEB4F4 , REFERENCE_4760D23B9EDEB4F4 , NATIVE_998BF4F46DC0DF62 , REFERENCE_998BF4F46DC0DF62 , NATIVE_43E2F0EF5E39248E , REFERENCE_43E2F0EF5E39248E , NATIVE_CDD28BB8828D6696 , REFERENCE_CDD28BB8828D6696 , NATIVE_21A090F24B94C58F , REFERENCE_21A090F24B94C58F , NATIVE_7A6274D4AA8843CE , REFERENCE_7A6274D4AA8843CE , NATIVE_0837F0141FEB8A85 , REFERENCE_0837F0141FEB8A85 , NATIVE_A6D85001053DACC8 , REFERENCE_A6D85001053DACC8 , NATIVE_3DFB20E59077C7F2 , REFERENCE_3DFB20E59077C7F2 , NATIVE_A636EA984804C31F , REFERENCE_A636EA984804C31F , NATIVE_4A6744959D8086AD , REFERENCE_4A6744959D8086AD , NATIVE_22BDB551C3C734B1 , REFERENCE_22BDB551C3C734B1 , NATIVE_89F6DC8FEAD01652 , REFERENCE_89F6DC8FEAD01652 , NATIVE_871CC10EA89CDC80 , REFERENCE_871CC10EA89CDC80 , NATIVE_E0177BF269F5104E , REFERENCE_E0177BF269F5104E , NATIVE_3334AC20009B4556 , REFERENCE_3334AC20009B4556 , NATIVE_0AC4F871DF325C53 , REFERENCE_0AC4F871DF325C53 , NATIVE_34CBE5742D4EF271 , REFERENCE_34CBE5742D4EF271 , NATIVE_F77AD5DB90ED4999 , REFERENCE_F77AD5DB90ED4999 , NATIVE_3F1BF95AC0F2C6F0 , REFERENCE_3F1BF95AC0F2C6F0 , NATIVE_664CF270E84427C7 , REFERENCE_664CF270E84427C7 , NATIVE_54A535A51B4BC51C , REFERENCE_54A535A51B4BC51C , NATIVE_6EC8FD09029B80B7 , REFERENCE_6EC8FD09029B80B7 , NATIVE_82C95017F080D8DD , REFERENCE_82C95017F080D8DD , NATIVE_BC330468D80A90D0 , REFERENCE_BC330468D80A90D0 , NATIVE_2355E3013F93C5E8 , REFERENCE_2355E3013F93C5E8 , NATIVE_9185A7612CD15483 , REFERENCE_9185A7612CD15483 , NATIVE_FFA0C913571B197E , REFERENCE_FFA0C913571B197E , NATIVE_FA654845C03BC6C6 , REFERENCE_FA654845C03BC6C6 , NATIVE_7E225575F2AF6B63 , REFERENCE_7E225575F2AF6B63 , NATIVE_6F22ADB9183A108A , REFERENCE_6F22ADB9183A108A , NATIVE_B5B6FE7B0E80CE4C , REFERENCE_B5B6FE7B0E80CE4C] , } , } ,);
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
