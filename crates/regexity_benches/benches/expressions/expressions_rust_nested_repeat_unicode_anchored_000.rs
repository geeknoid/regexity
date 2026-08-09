//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_nested_repeat_unicode_anchored_000";
regexity::regex!(
    Native0,
    "(\\d{20})\\.(json|checkpoint(\\.\\d+)?\\.parquet)$",
    dialect = Rust
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "(^|[^a-zA-Z0-9./\\\\])([a-zA-Z]:\\\\([^/\\\\ \\t\\n\\r?=,;:#&|!]+\\\\)*)",
    dialect = Rust
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "(^|[^a-zA-Z0-9./\\\\])(/([^/\\\\ \\t\\n\\r?=,;:#&|!]+/)*)",
    dialect = Rust
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "(?x)\n            (?P<prefix>\n                ^|[^{]|(?:\\{{2})+  # preceded by nothing, a non-brace, or an even number of braces\n            )\n            \\{                     # opening curly brace\n                (?P<int>\\d+)       # followed by any integer\n                (?P<fmt>.*?)       # followed by any text\n            }                      # followed by a closing brace\n        ",
    dialect = Rust
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "([\\.*\\}]|\\{([^\\}]*,)?)s([ac]|\\[[ac]{2}\\]|\\{[ac,]{3}\\})ss(,[^\\}]*\\}|\\})?$",
    dialect = Rust
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "^((\\d+)\\.(\\d+)(?:\\.(\\d+))?)\\-([[:alnum:]]+)$",
    dialect = Rust
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "^(?P<datetime>(\\d{4})-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])(T([01][0-9]|2[0-3]):([0-5][0-9]):([0-5][0-9]|60)(\\.[0-9]+)?(Z|(\\+|-)([01][0-9]|2[0-3]):([0-5][0-9])))?)(\\s?(_|-)(?P<slug>.+$))?",
    dialect = Rust
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "^([a-zA-Z0-9][-a-zA-Z0-9._]*)(\\[[^\\]]+\\])?\\s*((?:==|>=|<=|~=|!=|>|<)\\s*[^\\s;,]+(?:\\s*,\\s*(?:==|>=|<=|~=|!=|>|<)\\s*[^\\s;,]+)*)",
    dialect = Rust
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "^([a-zA-Z0-9][-a-zA-Z0-9._]*)(\\[[^\\]]+\\])?\\s*(==|>=|<=|~=|!=|>|<)\\s*([^\\s,;]+)",
    dialect = Rust
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "^([a-zA-Z_:][a-zA-Z0-9_:]*)(?:\\{[^}]*\\})?\\s+(\\S+)",
    dialect = Rust
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "^([0-9.]+(?:e-?\\d+)?)((?:in|cm|em|ex|m|mm|pc|pt|px)?)$",
    dialect = Rust
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "^((?:@[^\\\\/]+[\\\\/])?[^\\\\/]+)",
    dialect = Rust
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "^((?:@[^/]+/)?[^/]+)(.*)$", dialect = Rust);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "(?i)^(SHOW VARIABLES( LIKE (.*))?)",
    dialect = Rust
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "^(?P<thread_name>[a-z-_ :]+?)(-?\\d)*$",
    dialect = Rust
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "(?i)^(.+?)(?:,\\s*|\\s+)(ALBERTA|BRITISH COLUMBIA|MANITOBA|NEW BRUNSWICK|NEWFOUNDLAND(?: AND LABRADOR)?|NOVA SCOTIA|ONTARIO|PRINCE EDWARD ISLAND|QUEBEC|SASKATCHEWAN|(?-i:[A-Z]{2})\\b)(?:\\s*[, -]\\s*.*)?$",
    dialect = Rust
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, "^([a-zA-Z0-9_-]+)([=<>!~]+.*)?$", dialect = Rust);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Native17, "^(\\w+)(?:\\((.*)\\))?$", dialect = Rust);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Native18, "^([^;,]*)(?:;([^,]+))?,(.*)$", dialect = Rust);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Native19,
    "(?i)^data:([^;,]+)?((?:;[^;,]+)*?)(?:;(base64)?)?,(.*)$",
    dialect = Rust
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Native20,
    "^[a-zA-Z]:\\\\(?:[^\\\\]+\\\\?)*$",
    dialect = Rust
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Native21, "^(/[^/]+)+/?$", dialect = Rust);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Native22, "^(?:\\d+\\s*[a-z]+\\s*)+$", dialect = Rust);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "^\\d+[.,]?\\d* ?(\\* ?\\d*[.,]?\\d*)?$",
    dialect = Rust
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Native24, "^(\\d+[.,]?\\d* ?){1,2}\\d*$", dialect = Rust);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Native25,
    "^((1|0|0?[.,]\\d+) )*(1|0|0?[.,]\\d*)?$",
    dialect = Rust
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Native26,
    "(?i)^\\s*(page\\s+)?\\d+(\\s+of\\s+\\d+)?\\s*$",
    dialect = Rust
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Native27,
    "(?i)^\\s*(?:\\d{2}:\\d{2}:\\d{2}(?:\\.\\d+)?\\s+)?(?:\\x1b\\[[0-9;]*m\\s*)?(TRACE|DEBUG|INFO|WARN|WARNING|ERROR|CRITICAL|FATAL)\\b",
    dialect = Rust
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Native28,
    "(?ix)\n        ^\\s*['\\\"]?\n        (\n            (?:file://)?\n            (?:\n                ~/(?:[^\\n/]+/)+\n              | /(?:[^\\n/]+/)+\n              | [A-Za-z]:[\\\\/](?:[^\\n\\\\\\/]+[\\\\/])+\n            )\n            [^\\n]+?\n            \\.(?:png|jpe?g|gif|bmp|webp|tiff?|svg)\n        )",
    dialect = Rust
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Native29,
    "(?s)^\\s*@(prop(?:erty)?|typedef)\\s+\\{([^}]+)\\}\\s+([a-zA-Z_$]\\S*)(?:\\s+(?:-\\s+)?(.+))?",
    dialect = Rust
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Native30,
    "(?s)^\\s*@(deprecated|module)(?:\\s+(.+))?",
    dialect = Rust
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Native31,
    "(?s)^\\s*@(enum|extends|augments|this|type|default)\\s+\\{([^}]+)\\}(?:\\s+(.+))?",
    dialect = Rust
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2787usize,
        id: "46e47d716db07e34",
        pattern: "(\\d{20})\\.(json|checkpoint(\\.\\d+)?\\.parquet)$",
        engine: "Rust regex",
        url: "https://github.com/delta-io/delta-rs/blob/d1f9ae1ae3069ef574f56e15fdd6eaf7404ad74f/crates/core/src/logstore/mod.rs#L166",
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
        index: 2953usize,
        id: "9c96509782be717e",
        pattern: "(^|[^a-zA-Z0-9./\\\\])([a-zA-Z]:\\\\([^/\\\\ \\t\\n\\r?=,;:#&|!]+\\\\)*)",
        engine: "Rust regex",
        url: "https://github.com/web-infra-dev/rspack/blob/19f07b50cccabb05ec3eae47c79fb4d0a6889d11/crates/rspack_cacheable/src/utils/portable_string.rs#L11",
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
        index: 2952usize,
        id: "4c0e4d94cff5382a",
        pattern: "(^|[^a-zA-Z0-9./\\\\])(/([^/\\\\ \\t\\n\\r?=,;:#&|!]+/)*)",
        engine: "Rust regex",
        url: "https://github.com/web-infra-dev/rspack/blob/19f07b50cccabb05ec3eae47c79fb4d0a6889d11/crates/rspack_cacheable/src/utils/portable_string.rs#L16",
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
        index: 14656usize,
        id: "5adf59ed47ad0fb6",
        pattern: "(?x)\n            (?P<prefix>\n                ^|[^{]|(?:\\{{2})+  # preceded by nothing, a non-brace, or an even number of braces\n            )\n            \\{                     # opening curly brace\n                (?P<int>\\d+)       # followed by any integer\n                (?P<fmt>.*?)       # followed by any text\n            }                      # followed by a closing brace\n        ",
        engine: "Rust regex",
        url: "https://github.com/rwightman/wruff/blob/ac3fdaab779edf877906244623697ea7c511c487/crates/ruff_linter/src/rules/pyupgrade/rules/format_literals.rs#L129",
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
        index: 14054usize,
        id: "22891e109d02cc0d",
        pattern: "([\\.*\\}]|\\{([^\\}]*,)?)s([ac]|\\[[ac]{2}\\]|\\{[ac,]{3}\\})ss(,[^\\}]*\\}|\\})?$",
        engine: "Rust regex",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/crates/next-core/src/next_shared/webpack_rules/sass.rs#L19",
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
        index: 8814usize,
        id: "7cafdca6e33b4d2b",
        pattern: "^((\\d+)\\.(\\d+)(?:\\.(\\d+))?)\\-([[:alnum:]]+)$",
        engine: "Rust regex",
        url: "https://github.com/facebook/buck2/blob/6200659522f23add84a9cd842e6689ba7556caca/app/buck2_interpreter/src/extra/xcode.rs#L119",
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
        index: 9481usize,
        id: "c139c438adf821f1",
        pattern: "^(?P<datetime>(\\d{4})-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])(T([01][0-9]|2[0-3]):([0-5][0-9]):([0-5][0-9]|60)(\\.[0-9]+)?(Z|(\\+|-)([01][0-9]|2[0-3]):([0-5][0-9])))?)(\\s?(_|-)(?P<slug>.+$))?",
        engine: "Rust regex",
        url: "https://github.com/getzola/zola/blob/5835ee8ea605ae7bc6a8dba28f032233a6c00b43/components/content/src/page.rs#L23",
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
        index: 14388usize,
        id: "0b222c4e18e7776e",
        pattern: "^([a-zA-Z0-9][-a-zA-Z0-9._]*)(\\[[^\\]]+\\])?\\s*((?:==|>=|<=|~=|!=|>|<)\\s*[^\\s;,]+(?:\\s*,\\s*(?:==|>=|<=|~=|!=|>|<)\\s*[^\\s;,]+)*)",
        engine: "Rust regex",
        url: "https://github.com/rvben/upd/blob/e9e228046f4cd15a9ebeb8f92930a1c8af160a68/src/updater/pyproject.rs#L98",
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
        index: 14387usize,
        id: "d831f8eb6b73d50a",
        pattern: "^([a-zA-Z0-9][-a-zA-Z0-9._]*)(\\[[^\\]]+\\])?\\s*(==|>=|<=|~=|!=|>|<)\\s*([^\\s,;]+)",
        engine: "Rust regex",
        url: "https://github.com/rvben/upd/blob/e9e228046f4cd15a9ebeb8f92930a1c8af160a68/src/updater/pyproject.rs#L89",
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
        index: 9855usize,
        id: "4283b7570a7eaba9",
        pattern: "^([a-zA-Z_:][a-zA-Z0-9_:]*)(?:\\{[^}]*\\})?\\s+(\\S+)",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/cmd/src/bin/query_regression_runner/otlp.rs#L256",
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
        index: 14013usize,
        id: "a3ead142b5d167f4",
        pattern: "^([0-9.]+(?:e-?\\d+)?)((?:in|cm|em|ex|m|mm|pc|pt|px)?)$",
        engine: "Rust regex",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/turbopack/crates/turbopack-image/src/process/svg.rs#L25",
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
        index: 8773usize,
        id: "d8390777d61a668e",
        pattern: "^((?:@[^\\\\/]+[\\\\/])?[^\\\\/]+)",
        engine: "Rust regex",
        url: "https://github.com/web-infra-dev/rspack/blob/19f07b50cccabb05ec3eae47c79fb4d0a6889d11/crates/rspack_plugin_mf/src/sharing/consume_shared_plugin.rs#L71",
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
        index: 14250usize,
        id: "92440c884f3f714b",
        pattern: "^((?:@[^/]+/)?[^/]+)(.*)$",
        engine: "Rust regex",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/turbopack/crates/turbopack-core/src/resolve/parse.rs#L99",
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
        index: 1554usize,
        id: "f282a4d73393974d",
        pattern: "(?i)^(SHOW VARIABLES( LIKE (.*))?)",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L40",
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
        index: 14581usize,
        id: "ffefc67e17295878",
        pattern: "^(?P<thread_name>[a-z-_ :]+?)(-?\\d)*$",
        engine: "Rust regex",
        url: "https://github.com/codacy-open-source-projects-scans/kubewarden-controller/blob/5c240aca888f4f64cc824ad004bdd63eb44b14eb/crates/policy-server/src/profiling.rs#L19",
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
        index: 14595usize,
        id: "87a30dab6610c8f6",
        pattern: "(?i)^(.+?)(?:,\\s*|\\s+)(ALBERTA|BRITISH COLUMBIA|MANITOBA|NEW BRUNSWICK|NEWFOUNDLAND(?: AND LABRADOR)?|NOVA SCOTIA|ONTARIO|PRINCE EDWARD ISLAND|QUEBEC|SASKATCHEWAN|(?-i:[A-Z]{2})\\b)(?:\\s*[, -]\\s*.*)?$",
        engine: "Rust regex",
        url: "https://github.com/Endle/beanbeaver-core/blob/9e5ec225c24611bb62ad28c8a8ba47ae05da3628/crates/receipt-core/src/merchant_details.rs#L179",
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
        index: 14139usize,
        id: "6bbcf3b61940ac0a",
        pattern: "^([a-zA-Z0-9_-]+)([=<>!~]+.*)?$",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/system/deps.rs#L174",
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
        index: 10071usize,
        id: "4f1f95193fd79ac9",
        pattern: "^(\\w+)(?:\\((.*)\\))?$",
        engine: "Rust regex",
        url: "https://github.com/atuinsh/atuin/blob/d901f7f4bf2aae220340baa16c6b525f0f8be8e7/crates/atuin-ai/src/permissions/rule.rs#L52",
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
        index: 14249usize,
        id: "b6a10f48af555012",
        pattern: "^([^;,]*)(?:;([^,]+))?,(.*)$",
        engine: "Rust regex",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/turbopack/crates/turbopack-core/src/resolve/parse.rs#L97",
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
        index: 1582usize,
        id: "2888bcb1194a965d",
        pattern: "(?i)^data:([^;,]+)?((?:;[^;,]+)*?)(?:;(base64)?)?,(.*)$",
        engine: "Rust regex",
        url: "https://github.com/web-infra-dev/rspack/blob/19f07b50cccabb05ec3eae47c79fb4d0a6889d11/crates/rspack_plugin_schemes/src/data_uri.rs#L14",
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
        index: 11559usize,
        id: "8fb40a2e4b15b345",
        pattern: "^[a-zA-Z]:\\\\(?:[^\\\\]+\\\\?)*$",
        engine: "Rust regex",
        url: "https://github.com/biomejs/biome/blob/e2fc03669886732ac9c768aa00f3ffae46241848/crates/biome_js_analyze/src/lint/security/no_secrets.rs#L366",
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
        index: 8966usize,
        id: "2818bf1ccde70a38",
        pattern: "^(/[^/]+)+/?$",
        engine: "Rust regex",
        url: "https://github.com/biomejs/biome/blob/e2fc03669886732ac9c768aa00f3ffae46241848/crates/biome_js_analyze/src/lint/security/no_secrets.rs#L364",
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
        index: 9217usize,
        id: "f70dbb8caffe8148",
        pattern: "^(?:\\d+\\s*[a-z]+\\s*)+$",
        engine: "Rust regex",
        url: "https://github.com/helix-editor/helix/blob/079a789e8cb08ead67f19e1971a1b7438b37354b/helix-core/src/history.rs#L328",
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
        index: 14391usize,
        id: "55a703abdcd4198c",
        pattern: "^\\d+[.,]?\\d* ?(\\* ?\\d*[.,]?\\d*)?$",
        engine: "Rust regex",
        url: "https://github.com/keanusales/CalculateTTK/blob/79d4bf38f07e4647fb8057bb28c97b339945f18b/rust-app/src/main.rs#L44",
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
        index: 14393usize,
        id: "dffcc95554604fa0",
        pattern: "^(\\d+[.,]?\\d* ?){1,2}\\d*$",
        engine: "Rust regex",
        url: "https://github.com/keanusales/CalculateTTK/blob/79d4bf38f07e4647fb8057bb28c97b339945f18b/rust-app/src/main.rs#L107",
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
        index: 14392usize,
        id: "44641044cc3932d6",
        pattern: "^((1|0|0?[.,]\\d+) )*(1|0|0?[.,]\\d*)?$",
        engine: "Rust regex",
        url: "https://github.com/keanusales/CalculateTTK/blob/79d4bf38f07e4647fb8057bb28c97b339945f18b/rust-app/src/main.rs#L98",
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
        index: 14614usize,
        id: "97a4326a403e2c78",
        pattern: "(?i)^\\s*(page\\s+)?\\d+(\\s+of\\s+\\d+)?\\s*$",
        engine: "Rust regex",
        url: "https://github.com/byteowlz/ingestr/blob/a403bfe1b3b1fd5f408d6b21a22b4da38eb7c60a/ingestr-cli/src/main.rs#L1206",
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
        index: 14802usize,
        id: "63e3d532f57f9a24",
        pattern: "(?i)^\\s*(?:\\d{2}:\\d{2}:\\d{2}(?:\\.\\d+)?\\s+)?(?:\\x1b\\[[0-9;]*m\\s*)?(TRACE|DEBUG|INFO|WARN|WARNING|ERROR|CRITICAL|FATAL)\\b",
        engine: "Rust regex",
        url: "https://github.com/dinglebear-ai/cortex/blob/63df9d6223d51db93a17ce05f6d1d32ef73b3066/src/receiver/enrichment.rs#L80",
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
        index: 14508usize,
        id: "75124390637623fd",
        pattern: "(?ix)\n        ^\\s*['\\\"]?\n        (\n            (?:file://)?\n            (?:\n                ~/(?:[^\\n/]+/)+\n              | /(?:[^\\n/]+/)+\n              | [A-Za-z]:[\\\\/](?:[^\\n\\\\\\/]+[\\\\/])+\n            )\n            [^\\n]+?\n            \\.(?:png|jpe?g|gif|bmp|webp|tiff?|svg)\n        )",
        engine: "Rust regex",
        url: "https://github.com/vinhnx/VTCode/blob/f54b62fa9b4616646e907a28603a5959b4a8e9a9/src/agent/runloop/unified/turn/session/slash_command_handler.rs#L307",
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
        index: 1739usize,
        id: "cfab1dc614249cec",
        pattern: "(?s)^\\s*@(prop(?:erty)?|typedef)\\s+\\{([^}]+)\\}\\s+([a-zA-Z_$]\\S*)(?:\\s+(?:-\\s+)?(.+))?",
        engine: "Rust regex",
        url: "https://github.com/denoland/deno_doc/blob/3f60f02414ba3e4087fd4d36e110c6fa1ee5bf41/src/js_doc.rs#L26",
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
        index: 1737usize,
        id: "ba399a331f10d01a",
        pattern: "(?s)^\\s*@(deprecated|module)(?:\\s+(.+))?",
        engine: "Rust regex",
        url: "https://github.com/denoland/deno_doc/blob/3f60f02414ba3e4087fd4d36e110c6fa1ee5bf41/src/js_doc.rs#L20",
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
        index: 1738usize,
        id: "3053e1843a91c96d",
        pattern: "(?s)^\\s*@(enum|extends|augments|this|type|default)\\s+\\{([^}]+)\\}(?:\\s+(.+))?",
        engine: "Rust regex",
        url: "https://github.com/denoland/deno_doc/blob/3f60f02414ba3e4087fd4d36e110c6fa1ee5bf41/src/js_doc.rs#L41",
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
    fn setup_native_46e47d716db07e34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_46E47D716DB07E34,
        GROUP_NAME,
        "count_rust_d_20_json_checkpoint_46e47d716db07e34"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_46e47d716db07e34)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_46e47d716db07e34)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_46e47d716db07e34)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_46e47d716db07e34)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_46e47d716db07e34)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_46e47d716db07e34)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_46e47d716db07e34)]
    #[bench::zero_run(args = (7usize), setup = setup_native_46e47d716db07e34)]
    #[bench::space_run(args = (8usize), setup = setup_native_46e47d716db07e34)]
    #[bench::newline_run(args = (9usize), setup = setup_native_46e47d716db07e34)]
    #[bench::alternating(args = (10usize), setup = setup_native_46e47d716db07e34)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_46e47d716db07e34)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_46e47d716db07e34)]
    fn native_46e47d716db07e34(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_46e47d716db07e34"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_46e47d716db07e34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_46E47D716DB07E34,
        GROUP_NAME,
        "count_rust_d_20_json_checkpoint_46e47d716db07e34"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_46e47d716db07e34)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_46e47d716db07e34)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_46e47d716db07e34)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_46e47d716db07e34)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_46e47d716db07e34)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_46e47d716db07e34)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_46e47d716db07e34)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_46e47d716db07e34)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_46e47d716db07e34)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_46e47d716db07e34)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_46e47d716db07e34)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_46e47d716db07e34)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_46e47d716db07e34)]
    fn reference_46e47d716db07e34(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_46e47d716db07e34"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9c96509782be717e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9C96509782BE717E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_9c96509782be717e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9c96509782be717e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9c96509782be717e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9c96509782be717e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9c96509782be717e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9c96509782be717e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9c96509782be717e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9c96509782be717e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9c96509782be717e)]
    #[bench::space_run(args = (8usize), setup = setup_native_9c96509782be717e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9c96509782be717e)]
    #[bench::alternating(args = (10usize), setup = setup_native_9c96509782be717e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9c96509782be717e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9c96509782be717e)]
    fn native_9c96509782be717e(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9c96509782be717e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9c96509782be717e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9C96509782BE717E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_9c96509782be717e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9c96509782be717e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9c96509782be717e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9c96509782be717e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9c96509782be717e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9c96509782be717e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9c96509782be717e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9c96509782be717e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9c96509782be717e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9c96509782be717e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9c96509782be717e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9c96509782be717e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9c96509782be717e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9c96509782be717e)]
    fn reference_9c96509782be717e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9c96509782be717e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4c0e4d94cff5382a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4C0E4D94CFF5382A,
        GROUP_NAME,
        "count_rust_a_za_z0_9_4c0e4d94cff5382a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4c0e4d94cff5382a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4c0e4d94cff5382a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4c0e4d94cff5382a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4c0e4d94cff5382a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4c0e4d94cff5382a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4c0e4d94cff5382a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4c0e4d94cff5382a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4c0e4d94cff5382a)]
    #[bench::space_run(args = (8usize), setup = setup_native_4c0e4d94cff5382a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4c0e4d94cff5382a)]
    #[bench::alternating(args = (10usize), setup = setup_native_4c0e4d94cff5382a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4c0e4d94cff5382a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4c0e4d94cff5382a)]
    fn native_4c0e4d94cff5382a(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4c0e4d94cff5382a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4c0e4d94cff5382a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4C0E4D94CFF5382A,
        GROUP_NAME,
        "count_rust_a_za_z0_9_4c0e4d94cff5382a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4c0e4d94cff5382a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4c0e4d94cff5382a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4c0e4d94cff5382a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4c0e4d94cff5382a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4c0e4d94cff5382a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4c0e4d94cff5382a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4c0e4d94cff5382a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4c0e4d94cff5382a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4c0e4d94cff5382a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4c0e4d94cff5382a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4c0e4d94cff5382a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4c0e4d94cff5382a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4c0e4d94cff5382a)]
    fn reference_4c0e4d94cff5382a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4c0e4d94cff5382a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5adf59ed47ad0fb6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5ADF59ED47AD0FB6,
        GROUP_NAME,
        "count_rust_x_p_prefix_2_5adf59ed47ad0fb6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5adf59ed47ad0fb6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5adf59ed47ad0fb6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5adf59ed47ad0fb6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5adf59ed47ad0fb6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5adf59ed47ad0fb6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5adf59ed47ad0fb6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5adf59ed47ad0fb6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5adf59ed47ad0fb6)]
    #[bench::space_run(args = (8usize), setup = setup_native_5adf59ed47ad0fb6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5adf59ed47ad0fb6)]
    #[bench::alternating(args = (10usize), setup = setup_native_5adf59ed47ad0fb6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5adf59ed47ad0fb6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5adf59ed47ad0fb6)]
    fn native_5adf59ed47ad0fb6(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5adf59ed47ad0fb6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5adf59ed47ad0fb6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5ADF59ED47AD0FB6,
        GROUP_NAME,
        "count_rust_x_p_prefix_2_5adf59ed47ad0fb6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5adf59ed47ad0fb6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5adf59ed47ad0fb6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5adf59ed47ad0fb6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5adf59ed47ad0fb6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5adf59ed47ad0fb6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5adf59ed47ad0fb6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5adf59ed47ad0fb6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5adf59ed47ad0fb6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5adf59ed47ad0fb6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5adf59ed47ad0fb6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5adf59ed47ad0fb6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5adf59ed47ad0fb6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5adf59ed47ad0fb6)]
    fn reference_5adf59ed47ad0fb6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5adf59ed47ad0fb6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_22891e109d02cc0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_22891E109D02CC0D,
        GROUP_NAME,
        "count_rust_s_ac_ac_2_22891e109d02cc0d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_22891e109d02cc0d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_22891e109d02cc0d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_22891e109d02cc0d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_22891e109d02cc0d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_22891e109d02cc0d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_22891e109d02cc0d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_22891e109d02cc0d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_22891e109d02cc0d)]
    #[bench::space_run(args = (8usize), setup = setup_native_22891e109d02cc0d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_22891e109d02cc0d)]
    #[bench::alternating(args = (10usize), setup = setup_native_22891e109d02cc0d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_22891e109d02cc0d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_22891e109d02cc0d)]
    fn native_22891e109d02cc0d(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_22891e109d02cc0d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_22891e109d02cc0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_22891E109D02CC0D,
        GROUP_NAME,
        "count_rust_s_ac_ac_2_22891e109d02cc0d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_22891e109d02cc0d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_22891e109d02cc0d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_22891e109d02cc0d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_22891e109d02cc0d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_22891e109d02cc0d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_22891e109d02cc0d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_22891e109d02cc0d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_22891e109d02cc0d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_22891e109d02cc0d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_22891e109d02cc0d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_22891e109d02cc0d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_22891e109d02cc0d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_22891e109d02cc0d)]
    fn reference_22891e109d02cc0d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_22891e109d02cc0d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7cafdca6e33b4d2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7CAFDCA6E33B4D2B,
        GROUP_NAME,
        "count_rust_d_d_d_alnum_7cafdca6e33b4d2b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7cafdca6e33b4d2b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7cafdca6e33b4d2b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7cafdca6e33b4d2b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7cafdca6e33b4d2b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7cafdca6e33b4d2b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7cafdca6e33b4d2b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7cafdca6e33b4d2b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7cafdca6e33b4d2b)]
    #[bench::space_run(args = (8usize), setup = setup_native_7cafdca6e33b4d2b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7cafdca6e33b4d2b)]
    #[bench::alternating(args = (10usize), setup = setup_native_7cafdca6e33b4d2b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7cafdca6e33b4d2b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7cafdca6e33b4d2b)]
    fn native_7cafdca6e33b4d2b(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7cafdca6e33b4d2b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7cafdca6e33b4d2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7CAFDCA6E33B4D2B,
        GROUP_NAME,
        "count_rust_d_d_d_alnum_7cafdca6e33b4d2b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7cafdca6e33b4d2b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7cafdca6e33b4d2b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7cafdca6e33b4d2b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7cafdca6e33b4d2b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7cafdca6e33b4d2b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7cafdca6e33b4d2b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7cafdca6e33b4d2b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7cafdca6e33b4d2b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7cafdca6e33b4d2b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7cafdca6e33b4d2b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7cafdca6e33b4d2b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7cafdca6e33b4d2b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7cafdca6e33b4d2b)]
    fn reference_7cafdca6e33b4d2b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7cafdca6e33b4d2b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c139c438adf821f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C139C438ADF821F1,
        GROUP_NAME,
        "count_rust_p_datetime_d_4_c139c438adf821f1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c139c438adf821f1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c139c438adf821f1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c139c438adf821f1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c139c438adf821f1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c139c438adf821f1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c139c438adf821f1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c139c438adf821f1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c139c438adf821f1)]
    #[bench::space_run(args = (8usize), setup = setup_native_c139c438adf821f1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c139c438adf821f1)]
    #[bench::alternating(args = (10usize), setup = setup_native_c139c438adf821f1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c139c438adf821f1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c139c438adf821f1)]
    fn native_c139c438adf821f1(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c139c438adf821f1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c139c438adf821f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C139C438ADF821F1,
        GROUP_NAME,
        "count_rust_p_datetime_d_4_c139c438adf821f1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c139c438adf821f1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c139c438adf821f1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c139c438adf821f1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c139c438adf821f1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c139c438adf821f1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c139c438adf821f1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c139c438adf821f1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c139c438adf821f1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c139c438adf821f1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c139c438adf821f1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c139c438adf821f1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c139c438adf821f1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c139c438adf821f1)]
    fn reference_c139c438adf821f1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c139c438adf821f1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0b222c4e18e7776e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0B222C4E18E7776E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_0b222c4e18e7776e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0b222c4e18e7776e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0b222c4e18e7776e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0b222c4e18e7776e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0b222c4e18e7776e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0b222c4e18e7776e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0b222c4e18e7776e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0b222c4e18e7776e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0b222c4e18e7776e)]
    #[bench::space_run(args = (8usize), setup = setup_native_0b222c4e18e7776e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0b222c4e18e7776e)]
    #[bench::alternating(args = (10usize), setup = setup_native_0b222c4e18e7776e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0b222c4e18e7776e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0b222c4e18e7776e)]
    fn native_0b222c4e18e7776e(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0b222c4e18e7776e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0b222c4e18e7776e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0B222C4E18E7776E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_0b222c4e18e7776e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0b222c4e18e7776e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0b222c4e18e7776e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0b222c4e18e7776e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0b222c4e18e7776e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0b222c4e18e7776e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0b222c4e18e7776e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0b222c4e18e7776e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0b222c4e18e7776e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0b222c4e18e7776e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0b222c4e18e7776e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0b222c4e18e7776e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0b222c4e18e7776e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0b222c4e18e7776e)]
    fn reference_0b222c4e18e7776e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0b222c4e18e7776e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d831f8eb6b73d50a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D831F8EB6B73D50A,
        GROUP_NAME,
        "count_rust_a_za_z0_9_d831f8eb6b73d50a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d831f8eb6b73d50a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d831f8eb6b73d50a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d831f8eb6b73d50a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d831f8eb6b73d50a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d831f8eb6b73d50a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d831f8eb6b73d50a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d831f8eb6b73d50a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d831f8eb6b73d50a)]
    #[bench::space_run(args = (8usize), setup = setup_native_d831f8eb6b73d50a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d831f8eb6b73d50a)]
    #[bench::alternating(args = (10usize), setup = setup_native_d831f8eb6b73d50a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d831f8eb6b73d50a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d831f8eb6b73d50a)]
    fn native_d831f8eb6b73d50a(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d831f8eb6b73d50a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d831f8eb6b73d50a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D831F8EB6B73D50A,
        GROUP_NAME,
        "count_rust_a_za_z0_9_d831f8eb6b73d50a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d831f8eb6b73d50a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d831f8eb6b73d50a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d831f8eb6b73d50a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d831f8eb6b73d50a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d831f8eb6b73d50a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d831f8eb6b73d50a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d831f8eb6b73d50a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d831f8eb6b73d50a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d831f8eb6b73d50a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d831f8eb6b73d50a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d831f8eb6b73d50a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d831f8eb6b73d50a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d831f8eb6b73d50a)]
    fn reference_d831f8eb6b73d50a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d831f8eb6b73d50a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4283b7570a7eaba9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4283B7570A7EABA9,
        GROUP_NAME,
        "count_rust_a_za_z_a_4283b7570a7eaba9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4283b7570a7eaba9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4283b7570a7eaba9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4283b7570a7eaba9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4283b7570a7eaba9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4283b7570a7eaba9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4283b7570a7eaba9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4283b7570a7eaba9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4283b7570a7eaba9)]
    #[bench::space_run(args = (8usize), setup = setup_native_4283b7570a7eaba9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4283b7570a7eaba9)]
    #[bench::alternating(args = (10usize), setup = setup_native_4283b7570a7eaba9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4283b7570a7eaba9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4283b7570a7eaba9)]
    fn native_4283b7570a7eaba9(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4283b7570a7eaba9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4283b7570a7eaba9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4283B7570A7EABA9,
        GROUP_NAME,
        "count_rust_a_za_z_a_4283b7570a7eaba9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4283b7570a7eaba9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4283b7570a7eaba9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4283b7570a7eaba9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4283b7570a7eaba9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4283b7570a7eaba9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4283b7570a7eaba9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4283b7570a7eaba9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4283b7570a7eaba9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4283b7570a7eaba9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4283b7570a7eaba9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4283b7570a7eaba9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4283b7570a7eaba9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4283b7570a7eaba9)]
    fn reference_4283b7570a7eaba9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4283b7570a7eaba9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a3ead142b5d167f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A3EAD142B5D167F4,
        GROUP_NAME,
        "count_rust_0_9_e_d_a3ead142b5d167f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a3ead142b5d167f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a3ead142b5d167f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a3ead142b5d167f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a3ead142b5d167f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a3ead142b5d167f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a3ead142b5d167f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a3ead142b5d167f4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a3ead142b5d167f4)]
    #[bench::space_run(args = (8usize), setup = setup_native_a3ead142b5d167f4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a3ead142b5d167f4)]
    #[bench::alternating(args = (10usize), setup = setup_native_a3ead142b5d167f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a3ead142b5d167f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a3ead142b5d167f4)]
    fn native_a3ead142b5d167f4(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a3ead142b5d167f4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a3ead142b5d167f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A3EAD142B5D167F4,
        GROUP_NAME,
        "count_rust_0_9_e_d_a3ead142b5d167f4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a3ead142b5d167f4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a3ead142b5d167f4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a3ead142b5d167f4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a3ead142b5d167f4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a3ead142b5d167f4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a3ead142b5d167f4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a3ead142b5d167f4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a3ead142b5d167f4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a3ead142b5d167f4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a3ead142b5d167f4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a3ead142b5d167f4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a3ead142b5d167f4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a3ead142b5d167f4)]
    fn reference_a3ead142b5d167f4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a3ead142b5d167f4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d8390777d61a668e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D8390777D61A668E,
        GROUP_NAME,
        "count_rust_pattern_d8390777d61a668e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d8390777d61a668e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d8390777d61a668e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d8390777d61a668e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d8390777d61a668e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d8390777d61a668e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d8390777d61a668e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d8390777d61a668e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d8390777d61a668e)]
    #[bench::space_run(args = (8usize), setup = setup_native_d8390777d61a668e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d8390777d61a668e)]
    #[bench::alternating(args = (10usize), setup = setup_native_d8390777d61a668e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d8390777d61a668e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d8390777d61a668e)]
    fn native_d8390777d61a668e(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d8390777d61a668e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d8390777d61a668e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D8390777D61A668E,
        GROUP_NAME,
        "count_rust_pattern_d8390777d61a668e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d8390777d61a668e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d8390777d61a668e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d8390777d61a668e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d8390777d61a668e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d8390777d61a668e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d8390777d61a668e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d8390777d61a668e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d8390777d61a668e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d8390777d61a668e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d8390777d61a668e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d8390777d61a668e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d8390777d61a668e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d8390777d61a668e)]
    fn reference_d8390777d61a668e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d8390777d61a668e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_92440c884f3f714b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_92440C884F3F714B,
        GROUP_NAME,
        "count_rust_pattern_92440c884f3f714b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_92440c884f3f714b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_92440c884f3f714b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_92440c884f3f714b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_92440c884f3f714b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_92440c884f3f714b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_92440c884f3f714b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_92440c884f3f714b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_92440c884f3f714b)]
    #[bench::space_run(args = (8usize), setup = setup_native_92440c884f3f714b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_92440c884f3f714b)]
    #[bench::alternating(args = (10usize), setup = setup_native_92440c884f3f714b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_92440c884f3f714b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_92440c884f3f714b)]
    fn native_92440c884f3f714b(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_92440c884f3f714b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_92440c884f3f714b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_92440C884F3F714B,
        GROUP_NAME,
        "count_rust_pattern_92440c884f3f714b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_92440c884f3f714b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_92440c884f3f714b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_92440c884f3f714b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_92440c884f3f714b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_92440c884f3f714b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_92440c884f3f714b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_92440c884f3f714b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_92440c884f3f714b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_92440c884f3f714b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_92440c884f3f714b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_92440c884f3f714b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_92440c884f3f714b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_92440c884f3f714b)]
    fn reference_92440c884f3f714b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_92440c884f3f714b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f282a4d73393974d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F282A4D73393974D,
        GROUP_NAME,
        "count_rust_i_show_variables_like_f282a4d73393974d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f282a4d73393974d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f282a4d73393974d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f282a4d73393974d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f282a4d73393974d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f282a4d73393974d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f282a4d73393974d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f282a4d73393974d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f282a4d73393974d)]
    #[bench::space_run(args = (8usize), setup = setup_native_f282a4d73393974d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f282a4d73393974d)]
    #[bench::alternating(args = (10usize), setup = setup_native_f282a4d73393974d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f282a4d73393974d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f282a4d73393974d)]
    fn native_f282a4d73393974d(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f282a4d73393974d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f282a4d73393974d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F282A4D73393974D,
        GROUP_NAME,
        "count_rust_i_show_variables_like_f282a4d73393974d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f282a4d73393974d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f282a4d73393974d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f282a4d73393974d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f282a4d73393974d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f282a4d73393974d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f282a4d73393974d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f282a4d73393974d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f282a4d73393974d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f282a4d73393974d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f282a4d73393974d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f282a4d73393974d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f282a4d73393974d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f282a4d73393974d)]
    fn reference_f282a4d73393974d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f282a4d73393974d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ffefc67e17295878(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FFEFC67E17295878,
        GROUP_NAME,
        "count_rust_p_thread_name_a_ffefc67e17295878"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ffefc67e17295878)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ffefc67e17295878)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ffefc67e17295878)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ffefc67e17295878)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ffefc67e17295878)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ffefc67e17295878)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ffefc67e17295878)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ffefc67e17295878)]
    #[bench::space_run(args = (8usize), setup = setup_native_ffefc67e17295878)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ffefc67e17295878)]
    #[bench::alternating(args = (10usize), setup = setup_native_ffefc67e17295878)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ffefc67e17295878)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ffefc67e17295878)]
    fn native_ffefc67e17295878(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ffefc67e17295878"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ffefc67e17295878(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FFEFC67E17295878,
        GROUP_NAME,
        "count_rust_p_thread_name_a_ffefc67e17295878"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ffefc67e17295878)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ffefc67e17295878)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ffefc67e17295878)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ffefc67e17295878)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ffefc67e17295878)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ffefc67e17295878)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ffefc67e17295878)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ffefc67e17295878)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ffefc67e17295878)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ffefc67e17295878)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ffefc67e17295878)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ffefc67e17295878)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ffefc67e17295878)]
    fn reference_ffefc67e17295878(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ffefc67e17295878"
        );
        std::hint::black_box(result)
    }
    fn setup_native_87a30dab6610c8f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_87A30DAB6610C8F6,
        GROUP_NAME,
        "count_rust_i_s_s_alberta_87a30dab6610c8f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_87a30dab6610c8f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_87a30dab6610c8f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_87a30dab6610c8f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_87a30dab6610c8f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_87a30dab6610c8f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_87a30dab6610c8f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_87a30dab6610c8f6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_87a30dab6610c8f6)]
    #[bench::space_run(args = (8usize), setup = setup_native_87a30dab6610c8f6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_87a30dab6610c8f6)]
    #[bench::alternating(args = (10usize), setup = setup_native_87a30dab6610c8f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_87a30dab6610c8f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_87a30dab6610c8f6)]
    fn native_87a30dab6610c8f6(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_87a30dab6610c8f6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_87a30dab6610c8f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_87A30DAB6610C8F6,
        GROUP_NAME,
        "count_rust_i_s_s_alberta_87a30dab6610c8f6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_87a30dab6610c8f6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_87a30dab6610c8f6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_87a30dab6610c8f6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_87a30dab6610c8f6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_87a30dab6610c8f6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_87a30dab6610c8f6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_87a30dab6610c8f6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_87a30dab6610c8f6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_87a30dab6610c8f6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_87a30dab6610c8f6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_87a30dab6610c8f6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_87a30dab6610c8f6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_87a30dab6610c8f6)]
    fn reference_87a30dab6610c8f6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_87a30dab6610c8f6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6bbcf3b61940ac0a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6BBCF3B61940AC0A,
        GROUP_NAME,
        "count_rust_a_za_z0_9_6bbcf3b61940ac0a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6bbcf3b61940ac0a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6bbcf3b61940ac0a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6bbcf3b61940ac0a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6bbcf3b61940ac0a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6bbcf3b61940ac0a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6bbcf3b61940ac0a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6bbcf3b61940ac0a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6bbcf3b61940ac0a)]
    #[bench::space_run(args = (8usize), setup = setup_native_6bbcf3b61940ac0a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6bbcf3b61940ac0a)]
    #[bench::alternating(args = (10usize), setup = setup_native_6bbcf3b61940ac0a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6bbcf3b61940ac0a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6bbcf3b61940ac0a)]
    fn native_6bbcf3b61940ac0a(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6bbcf3b61940ac0a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6bbcf3b61940ac0a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6BBCF3B61940AC0A,
        GROUP_NAME,
        "count_rust_a_za_z0_9_6bbcf3b61940ac0a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6bbcf3b61940ac0a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6bbcf3b61940ac0a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6bbcf3b61940ac0a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6bbcf3b61940ac0a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6bbcf3b61940ac0a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6bbcf3b61940ac0a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6bbcf3b61940ac0a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6bbcf3b61940ac0a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6bbcf3b61940ac0a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6bbcf3b61940ac0a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6bbcf3b61940ac0a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6bbcf3b61940ac0a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6bbcf3b61940ac0a)]
    fn reference_6bbcf3b61940ac0a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6bbcf3b61940ac0a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4f1f95193fd79ac9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_4F1F95193FD79AC9, GROUP_NAME, "count_rust_w_4f1f95193fd79ac9")]
    #[bench::empty(args = (0usize), setup = setup_native_4f1f95193fd79ac9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4f1f95193fd79ac9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4f1f95193fd79ac9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4f1f95193fd79ac9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4f1f95193fd79ac9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4f1f95193fd79ac9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4f1f95193fd79ac9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4f1f95193fd79ac9)]
    #[bench::space_run(args = (8usize), setup = setup_native_4f1f95193fd79ac9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4f1f95193fd79ac9)]
    #[bench::alternating(args = (10usize), setup = setup_native_4f1f95193fd79ac9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4f1f95193fd79ac9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4f1f95193fd79ac9)]
    fn native_4f1f95193fd79ac9(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4f1f95193fd79ac9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4f1f95193fd79ac9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4F1F95193FD79AC9,
        GROUP_NAME,
        "count_rust_w_4f1f95193fd79ac9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4f1f95193fd79ac9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4f1f95193fd79ac9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4f1f95193fd79ac9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4f1f95193fd79ac9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4f1f95193fd79ac9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4f1f95193fd79ac9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4f1f95193fd79ac9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4f1f95193fd79ac9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4f1f95193fd79ac9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4f1f95193fd79ac9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4f1f95193fd79ac9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4f1f95193fd79ac9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4f1f95193fd79ac9)]
    fn reference_4f1f95193fd79ac9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4f1f95193fd79ac9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b6a10f48af555012(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B6A10F48AF555012,
        GROUP_NAME,
        "count_rust_pattern_b6a10f48af555012"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b6a10f48af555012)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b6a10f48af555012)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b6a10f48af555012)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b6a10f48af555012)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b6a10f48af555012)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b6a10f48af555012)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b6a10f48af555012)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b6a10f48af555012)]
    #[bench::space_run(args = (8usize), setup = setup_native_b6a10f48af555012)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b6a10f48af555012)]
    #[bench::alternating(args = (10usize), setup = setup_native_b6a10f48af555012)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b6a10f48af555012)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b6a10f48af555012)]
    fn native_b6a10f48af555012(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b6a10f48af555012"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b6a10f48af555012(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B6A10F48AF555012,
        GROUP_NAME,
        "count_rust_pattern_b6a10f48af555012"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b6a10f48af555012)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b6a10f48af555012)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b6a10f48af555012)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b6a10f48af555012)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b6a10f48af555012)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b6a10f48af555012)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b6a10f48af555012)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b6a10f48af555012)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b6a10f48af555012)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b6a10f48af555012)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b6a10f48af555012)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b6a10f48af555012)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b6a10f48af555012)]
    fn reference_b6a10f48af555012(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b6a10f48af555012"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2888bcb1194a965d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2888BCB1194A965D,
        GROUP_NAME,
        "count_rust_i_data_base64_2888bcb1194a965d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2888bcb1194a965d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2888bcb1194a965d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2888bcb1194a965d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2888bcb1194a965d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2888bcb1194a965d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2888bcb1194a965d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2888bcb1194a965d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2888bcb1194a965d)]
    #[bench::space_run(args = (8usize), setup = setup_native_2888bcb1194a965d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2888bcb1194a965d)]
    #[bench::alternating(args = (10usize), setup = setup_native_2888bcb1194a965d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2888bcb1194a965d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2888bcb1194a965d)]
    fn native_2888bcb1194a965d(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2888bcb1194a965d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2888bcb1194a965d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2888BCB1194A965D,
        GROUP_NAME,
        "count_rust_i_data_base64_2888bcb1194a965d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2888bcb1194a965d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2888bcb1194a965d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2888bcb1194a965d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2888bcb1194a965d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2888bcb1194a965d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2888bcb1194a965d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2888bcb1194a965d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2888bcb1194a965d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2888bcb1194a965d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2888bcb1194a965d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2888bcb1194a965d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2888bcb1194a965d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2888bcb1194a965d)]
    fn reference_2888bcb1194a965d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2888bcb1194a965d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8fb40a2e4b15b345(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8FB40A2E4B15B345,
        GROUP_NAME,
        "count_rust_a_za_z_8fb40a2e4b15b345"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8fb40a2e4b15b345)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8fb40a2e4b15b345)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8fb40a2e4b15b345)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8fb40a2e4b15b345)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8fb40a2e4b15b345)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8fb40a2e4b15b345)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8fb40a2e4b15b345)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8fb40a2e4b15b345)]
    #[bench::space_run(args = (8usize), setup = setup_native_8fb40a2e4b15b345)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8fb40a2e4b15b345)]
    #[bench::alternating(args = (10usize), setup = setup_native_8fb40a2e4b15b345)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8fb40a2e4b15b345)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8fb40a2e4b15b345)]
    fn native_8fb40a2e4b15b345(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8fb40a2e4b15b345"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8fb40a2e4b15b345(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8FB40A2E4B15B345,
        GROUP_NAME,
        "count_rust_a_za_z_8fb40a2e4b15b345"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8fb40a2e4b15b345)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8fb40a2e4b15b345)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8fb40a2e4b15b345)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8fb40a2e4b15b345)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8fb40a2e4b15b345)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8fb40a2e4b15b345)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8fb40a2e4b15b345)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8fb40a2e4b15b345)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8fb40a2e4b15b345)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8fb40a2e4b15b345)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8fb40a2e4b15b345)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8fb40a2e4b15b345)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8fb40a2e4b15b345)]
    fn reference_8fb40a2e4b15b345(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8fb40a2e4b15b345"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2818bf1ccde70a38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2818BF1CCDE70A38,
        GROUP_NAME,
        "count_rust_pattern_2818bf1ccde70a38"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2818bf1ccde70a38)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2818bf1ccde70a38)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2818bf1ccde70a38)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2818bf1ccde70a38)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2818bf1ccde70a38)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2818bf1ccde70a38)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2818bf1ccde70a38)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2818bf1ccde70a38)]
    #[bench::space_run(args = (8usize), setup = setup_native_2818bf1ccde70a38)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2818bf1ccde70a38)]
    #[bench::alternating(args = (10usize), setup = setup_native_2818bf1ccde70a38)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2818bf1ccde70a38)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2818bf1ccde70a38)]
    fn native_2818bf1ccde70a38(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2818bf1ccde70a38"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2818bf1ccde70a38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2818BF1CCDE70A38,
        GROUP_NAME,
        "count_rust_pattern_2818bf1ccde70a38"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2818bf1ccde70a38)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2818bf1ccde70a38)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2818bf1ccde70a38)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2818bf1ccde70a38)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2818bf1ccde70a38)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2818bf1ccde70a38)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2818bf1ccde70a38)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2818bf1ccde70a38)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2818bf1ccde70a38)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2818bf1ccde70a38)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2818bf1ccde70a38)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2818bf1ccde70a38)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2818bf1ccde70a38)]
    fn reference_2818bf1ccde70a38(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2818bf1ccde70a38"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f70dbb8caffe8148(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F70DBB8CAFFE8148,
        GROUP_NAME,
        "count_rust_d_s_a_z_f70dbb8caffe8148"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f70dbb8caffe8148)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f70dbb8caffe8148)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f70dbb8caffe8148)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f70dbb8caffe8148)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f70dbb8caffe8148)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f70dbb8caffe8148)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f70dbb8caffe8148)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f70dbb8caffe8148)]
    #[bench::space_run(args = (8usize), setup = setup_native_f70dbb8caffe8148)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f70dbb8caffe8148)]
    #[bench::alternating(args = (10usize), setup = setup_native_f70dbb8caffe8148)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f70dbb8caffe8148)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f70dbb8caffe8148)]
    fn native_f70dbb8caffe8148(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f70dbb8caffe8148"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f70dbb8caffe8148(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F70DBB8CAFFE8148,
        GROUP_NAME,
        "count_rust_d_s_a_z_f70dbb8caffe8148"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f70dbb8caffe8148)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f70dbb8caffe8148)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f70dbb8caffe8148)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f70dbb8caffe8148)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f70dbb8caffe8148)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f70dbb8caffe8148)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f70dbb8caffe8148)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f70dbb8caffe8148)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f70dbb8caffe8148)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f70dbb8caffe8148)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f70dbb8caffe8148)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f70dbb8caffe8148)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f70dbb8caffe8148)]
    fn reference_f70dbb8caffe8148(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f70dbb8caffe8148"
        );
        std::hint::black_box(result)
    }
    fn setup_native_55a703abdcd4198c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_55A703ABDCD4198C,
        GROUP_NAME,
        "count_rust_d_d_d_d_55a703abdcd4198c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_55a703abdcd4198c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_55a703abdcd4198c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_55a703abdcd4198c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_55a703abdcd4198c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_55a703abdcd4198c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_55a703abdcd4198c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_55a703abdcd4198c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_55a703abdcd4198c)]
    #[bench::space_run(args = (8usize), setup = setup_native_55a703abdcd4198c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_55a703abdcd4198c)]
    #[bench::alternating(args = (10usize), setup = setup_native_55a703abdcd4198c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_55a703abdcd4198c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_55a703abdcd4198c)]
    fn native_55a703abdcd4198c(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_55a703abdcd4198c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_55a703abdcd4198c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_55A703ABDCD4198C,
        GROUP_NAME,
        "count_rust_d_d_d_d_55a703abdcd4198c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_55a703abdcd4198c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_55a703abdcd4198c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_55a703abdcd4198c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_55a703abdcd4198c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_55a703abdcd4198c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_55a703abdcd4198c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_55a703abdcd4198c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_55a703abdcd4198c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_55a703abdcd4198c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_55a703abdcd4198c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_55a703abdcd4198c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_55a703abdcd4198c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_55a703abdcd4198c)]
    fn reference_55a703abdcd4198c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_55a703abdcd4198c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dffcc95554604fa0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DFFCC95554604FA0,
        GROUP_NAME,
        "count_rust_d_d_1_2_dffcc95554604fa0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dffcc95554604fa0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dffcc95554604fa0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dffcc95554604fa0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dffcc95554604fa0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dffcc95554604fa0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dffcc95554604fa0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dffcc95554604fa0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dffcc95554604fa0)]
    #[bench::space_run(args = (8usize), setup = setup_native_dffcc95554604fa0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dffcc95554604fa0)]
    #[bench::alternating(args = (10usize), setup = setup_native_dffcc95554604fa0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dffcc95554604fa0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dffcc95554604fa0)]
    fn native_dffcc95554604fa0(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dffcc95554604fa0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dffcc95554604fa0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DFFCC95554604FA0,
        GROUP_NAME,
        "count_rust_d_d_1_2_dffcc95554604fa0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dffcc95554604fa0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dffcc95554604fa0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dffcc95554604fa0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dffcc95554604fa0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dffcc95554604fa0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dffcc95554604fa0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dffcc95554604fa0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dffcc95554604fa0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dffcc95554604fa0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dffcc95554604fa0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dffcc95554604fa0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dffcc95554604fa0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dffcc95554604fa0)]
    fn reference_dffcc95554604fa0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dffcc95554604fa0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_44641044cc3932d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_44641044CC3932D6,
        GROUP_NAME,
        "count_rust_1_0_0_d_44641044cc3932d6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_44641044cc3932d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_44641044cc3932d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_44641044cc3932d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_44641044cc3932d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_44641044cc3932d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_44641044cc3932d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_44641044cc3932d6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_44641044cc3932d6)]
    #[bench::space_run(args = (8usize), setup = setup_native_44641044cc3932d6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_44641044cc3932d6)]
    #[bench::alternating(args = (10usize), setup = setup_native_44641044cc3932d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_44641044cc3932d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_44641044cc3932d6)]
    fn native_44641044cc3932d6(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_44641044cc3932d6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_44641044cc3932d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_44641044CC3932D6,
        GROUP_NAME,
        "count_rust_1_0_0_d_44641044cc3932d6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_44641044cc3932d6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_44641044cc3932d6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_44641044cc3932d6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_44641044cc3932d6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_44641044cc3932d6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_44641044cc3932d6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_44641044cc3932d6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_44641044cc3932d6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_44641044cc3932d6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_44641044cc3932d6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_44641044cc3932d6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_44641044cc3932d6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_44641044cc3932d6)]
    fn reference_44641044cc3932d6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_44641044cc3932d6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_97a4326a403e2c78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_97A4326A403E2C78,
        GROUP_NAME,
        "count_rust_i_s_page_s_97a4326a403e2c78"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_97a4326a403e2c78)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_97a4326a403e2c78)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_97a4326a403e2c78)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_97a4326a403e2c78)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_97a4326a403e2c78)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_97a4326a403e2c78)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_97a4326a403e2c78)]
    #[bench::zero_run(args = (7usize), setup = setup_native_97a4326a403e2c78)]
    #[bench::space_run(args = (8usize), setup = setup_native_97a4326a403e2c78)]
    #[bench::newline_run(args = (9usize), setup = setup_native_97a4326a403e2c78)]
    #[bench::alternating(args = (10usize), setup = setup_native_97a4326a403e2c78)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_97a4326a403e2c78)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_97a4326a403e2c78)]
    fn native_97a4326a403e2c78(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_97a4326a403e2c78"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_97a4326a403e2c78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_97A4326A403E2C78,
        GROUP_NAME,
        "count_rust_i_s_page_s_97a4326a403e2c78"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_97a4326a403e2c78)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_97a4326a403e2c78)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_97a4326a403e2c78)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_97a4326a403e2c78)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_97a4326a403e2c78)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_97a4326a403e2c78)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_97a4326a403e2c78)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_97a4326a403e2c78)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_97a4326a403e2c78)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_97a4326a403e2c78)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_97a4326a403e2c78)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_97a4326a403e2c78)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_97a4326a403e2c78)]
    fn reference_97a4326a403e2c78(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_97a4326a403e2c78"
        );
        std::hint::black_box(result)
    }
    fn setup_native_63e3d532f57f9a24(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_63E3D532F57F9A24,
        GROUP_NAME,
        "count_rust_i_s_d_2_63e3d532f57f9a24"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_63e3d532f57f9a24)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_63e3d532f57f9a24)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_63e3d532f57f9a24)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_63e3d532f57f9a24)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_63e3d532f57f9a24)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_63e3d532f57f9a24)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_63e3d532f57f9a24)]
    #[bench::zero_run(args = (7usize), setup = setup_native_63e3d532f57f9a24)]
    #[bench::space_run(args = (8usize), setup = setup_native_63e3d532f57f9a24)]
    #[bench::newline_run(args = (9usize), setup = setup_native_63e3d532f57f9a24)]
    #[bench::alternating(args = (10usize), setup = setup_native_63e3d532f57f9a24)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_63e3d532f57f9a24)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_63e3d532f57f9a24)]
    fn native_63e3d532f57f9a24(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_63e3d532f57f9a24"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_63e3d532f57f9a24(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_63E3D532F57F9A24,
        GROUP_NAME,
        "count_rust_i_s_d_2_63e3d532f57f9a24"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_63e3d532f57f9a24)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_63e3d532f57f9a24)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_63e3d532f57f9a24)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_63e3d532f57f9a24)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_63e3d532f57f9a24)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_63e3d532f57f9a24)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_63e3d532f57f9a24)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_63e3d532f57f9a24)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_63e3d532f57f9a24)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_63e3d532f57f9a24)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_63e3d532f57f9a24)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_63e3d532f57f9a24)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_63e3d532f57f9a24)]
    fn reference_63e3d532f57f9a24(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_63e3d532f57f9a24"
        );
        std::hint::black_box(result)
    }
    fn setup_native_75124390637623fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_75124390637623FD,
        GROUP_NAME,
        "count_rust_ix_s_file_n_75124390637623fd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_75124390637623fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_75124390637623fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_75124390637623fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_75124390637623fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_75124390637623fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_75124390637623fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_75124390637623fd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_75124390637623fd)]
    #[bench::space_run(args = (8usize), setup = setup_native_75124390637623fd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_75124390637623fd)]
    #[bench::alternating(args = (10usize), setup = setup_native_75124390637623fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_75124390637623fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_75124390637623fd)]
    fn native_75124390637623fd(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_75124390637623fd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_75124390637623fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_75124390637623FD,
        GROUP_NAME,
        "count_rust_ix_s_file_n_75124390637623fd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_75124390637623fd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_75124390637623fd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_75124390637623fd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_75124390637623fd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_75124390637623fd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_75124390637623fd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_75124390637623fd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_75124390637623fd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_75124390637623fd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_75124390637623fd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_75124390637623fd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_75124390637623fd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_75124390637623fd)]
    fn reference_75124390637623fd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_75124390637623fd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cfab1dc614249cec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CFAB1DC614249CEC,
        GROUP_NAME,
        "count_rust_s_s_prop_erty_cfab1dc614249cec"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cfab1dc614249cec)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cfab1dc614249cec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cfab1dc614249cec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cfab1dc614249cec)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cfab1dc614249cec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cfab1dc614249cec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cfab1dc614249cec)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cfab1dc614249cec)]
    #[bench::space_run(args = (8usize), setup = setup_native_cfab1dc614249cec)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cfab1dc614249cec)]
    #[bench::alternating(args = (10usize), setup = setup_native_cfab1dc614249cec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cfab1dc614249cec)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cfab1dc614249cec)]
    fn native_cfab1dc614249cec(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cfab1dc614249cec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cfab1dc614249cec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CFAB1DC614249CEC,
        GROUP_NAME,
        "count_rust_s_s_prop_erty_cfab1dc614249cec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cfab1dc614249cec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cfab1dc614249cec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cfab1dc614249cec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cfab1dc614249cec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cfab1dc614249cec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cfab1dc614249cec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cfab1dc614249cec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cfab1dc614249cec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cfab1dc614249cec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cfab1dc614249cec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cfab1dc614249cec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cfab1dc614249cec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cfab1dc614249cec)]
    fn reference_cfab1dc614249cec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cfab1dc614249cec"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ba399a331f10d01a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BA399A331F10D01A,
        GROUP_NAME,
        "count_rust_s_s_deprecated_module_ba399a331f10d01a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ba399a331f10d01a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ba399a331f10d01a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ba399a331f10d01a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ba399a331f10d01a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ba399a331f10d01a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ba399a331f10d01a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ba399a331f10d01a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ba399a331f10d01a)]
    #[bench::space_run(args = (8usize), setup = setup_native_ba399a331f10d01a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ba399a331f10d01a)]
    #[bench::alternating(args = (10usize), setup = setup_native_ba399a331f10d01a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ba399a331f10d01a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ba399a331f10d01a)]
    fn native_ba399a331f10d01a(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ba399a331f10d01a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ba399a331f10d01a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BA399A331F10D01A,
        GROUP_NAME,
        "count_rust_s_s_deprecated_module_ba399a331f10d01a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ba399a331f10d01a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ba399a331f10d01a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ba399a331f10d01a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ba399a331f10d01a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ba399a331f10d01a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ba399a331f10d01a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ba399a331f10d01a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ba399a331f10d01a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ba399a331f10d01a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ba399a331f10d01a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ba399a331f10d01a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ba399a331f10d01a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ba399a331f10d01a)]
    fn reference_ba399a331f10d01a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ba399a331f10d01a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3053e1843a91c96d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3053E1843A91C96D,
        GROUP_NAME,
        "count_rust_s_s_enum_extends_3053e1843a91c96d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3053e1843a91c96d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3053e1843a91c96d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3053e1843a91c96d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3053e1843a91c96d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3053e1843a91c96d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3053e1843a91c96d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3053e1843a91c96d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3053e1843a91c96d)]
    #[bench::space_run(args = (8usize), setup = setup_native_3053e1843a91c96d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3053e1843a91c96d)]
    #[bench::alternating(args = (10usize), setup = setup_native_3053e1843a91c96d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3053e1843a91c96d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3053e1843a91c96d)]
    fn native_3053e1843a91c96d(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3053e1843a91c96d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3053e1843a91c96d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3053E1843A91C96D,
        GROUP_NAME,
        "count_rust_s_s_enum_extends_3053e1843a91c96d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3053e1843a91c96d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3053e1843a91c96d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3053e1843a91c96d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3053e1843a91c96d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3053e1843a91c96d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3053e1843a91c96d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3053e1843a91c96d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3053e1843a91c96d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3053e1843a91c96d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3053e1843a91c96d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3053e1843a91c96d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3053e1843a91c96d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3053e1843a91c96d)]
    fn reference_3053e1843a91c96d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3053e1843a91c96d"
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
                criterion::BenchmarkId::new(NATIVE_46E47D716DB07E34.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_46e47d716db07e34(regime);
                    bencher.iter(|| native_46e47d716db07e34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_46E47D716DB07E34.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_46e47d716db07e34(regime);
                    bencher.iter(|| reference_46e47d716db07e34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9C96509782BE717E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9c96509782be717e(regime);
                    bencher.iter(|| native_9c96509782be717e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9C96509782BE717E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9c96509782be717e(regime);
                    bencher.iter(|| reference_9c96509782be717e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4C0E4D94CFF5382A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4c0e4d94cff5382a(regime);
                    bencher.iter(|| native_4c0e4d94cff5382a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4C0E4D94CFF5382A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4c0e4d94cff5382a(regime);
                    bencher.iter(|| reference_4c0e4d94cff5382a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5ADF59ED47AD0FB6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5adf59ed47ad0fb6(regime);
                    bencher.iter(|| native_5adf59ed47ad0fb6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5ADF59ED47AD0FB6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5adf59ed47ad0fb6(regime);
                    bencher.iter(|| reference_5adf59ed47ad0fb6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_22891E109D02CC0D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_22891e109d02cc0d(regime);
                    bencher.iter(|| native_22891e109d02cc0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_22891E109D02CC0D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_22891e109d02cc0d(regime);
                    bencher.iter(|| reference_22891e109d02cc0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7CAFDCA6E33B4D2B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7cafdca6e33b4d2b(regime);
                    bencher.iter(|| native_7cafdca6e33b4d2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7CAFDCA6E33B4D2B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7cafdca6e33b4d2b(regime);
                    bencher.iter(|| reference_7cafdca6e33b4d2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C139C438ADF821F1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c139c438adf821f1(regime);
                    bencher.iter(|| native_c139c438adf821f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C139C438ADF821F1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c139c438adf821f1(regime);
                    bencher.iter(|| reference_c139c438adf821f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0B222C4E18E7776E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0b222c4e18e7776e(regime);
                    bencher.iter(|| native_0b222c4e18e7776e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0B222C4E18E7776E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0b222c4e18e7776e(regime);
                    bencher.iter(|| reference_0b222c4e18e7776e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D831F8EB6B73D50A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d831f8eb6b73d50a(regime);
                    bencher.iter(|| native_d831f8eb6b73d50a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D831F8EB6B73D50A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d831f8eb6b73d50a(regime);
                    bencher.iter(|| reference_d831f8eb6b73d50a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4283B7570A7EABA9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4283b7570a7eaba9(regime);
                    bencher.iter(|| native_4283b7570a7eaba9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4283B7570A7EABA9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4283b7570a7eaba9(regime);
                    bencher.iter(|| reference_4283b7570a7eaba9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A3EAD142B5D167F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a3ead142b5d167f4(regime);
                    bencher.iter(|| native_a3ead142b5d167f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A3EAD142B5D167F4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a3ead142b5d167f4(regime);
                    bencher.iter(|| reference_a3ead142b5d167f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D8390777D61A668E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d8390777d61a668e(regime);
                    bencher.iter(|| native_d8390777d61a668e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D8390777D61A668E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d8390777d61a668e(regime);
                    bencher.iter(|| reference_d8390777d61a668e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_92440C884F3F714B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_92440c884f3f714b(regime);
                    bencher.iter(|| native_92440c884f3f714b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_92440C884F3F714B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_92440c884f3f714b(regime);
                    bencher.iter(|| reference_92440c884f3f714b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F282A4D73393974D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f282a4d73393974d(regime);
                    bencher.iter(|| native_f282a4d73393974d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F282A4D73393974D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f282a4d73393974d(regime);
                    bencher.iter(|| reference_f282a4d73393974d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FFEFC67E17295878.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ffefc67e17295878(regime);
                    bencher.iter(|| native_ffefc67e17295878(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FFEFC67E17295878.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ffefc67e17295878(regime);
                    bencher.iter(|| reference_ffefc67e17295878(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_87A30DAB6610C8F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_87a30dab6610c8f6(regime);
                    bencher.iter(|| native_87a30dab6610c8f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_87A30DAB6610C8F6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_87a30dab6610c8f6(regime);
                    bencher.iter(|| reference_87a30dab6610c8f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6BBCF3B61940AC0A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6bbcf3b61940ac0a(regime);
                    bencher.iter(|| native_6bbcf3b61940ac0a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6BBCF3B61940AC0A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6bbcf3b61940ac0a(regime);
                    bencher.iter(|| reference_6bbcf3b61940ac0a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4F1F95193FD79AC9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4f1f95193fd79ac9(regime);
                    bencher.iter(|| native_4f1f95193fd79ac9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4F1F95193FD79AC9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4f1f95193fd79ac9(regime);
                    bencher.iter(|| reference_4f1f95193fd79ac9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B6A10F48AF555012.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b6a10f48af555012(regime);
                    bencher.iter(|| native_b6a10f48af555012(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B6A10F48AF555012.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b6a10f48af555012(regime);
                    bencher.iter(|| reference_b6a10f48af555012(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2888BCB1194A965D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2888bcb1194a965d(regime);
                    bencher.iter(|| native_2888bcb1194a965d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2888BCB1194A965D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2888bcb1194a965d(regime);
                    bencher.iter(|| reference_2888bcb1194a965d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8FB40A2E4B15B345.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8fb40a2e4b15b345(regime);
                    bencher.iter(|| native_8fb40a2e4b15b345(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8FB40A2E4B15B345.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8fb40a2e4b15b345(regime);
                    bencher.iter(|| reference_8fb40a2e4b15b345(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2818BF1CCDE70A38.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2818bf1ccde70a38(regime);
                    bencher.iter(|| native_2818bf1ccde70a38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2818BF1CCDE70A38.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2818bf1ccde70a38(regime);
                    bencher.iter(|| reference_2818bf1ccde70a38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F70DBB8CAFFE8148.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f70dbb8caffe8148(regime);
                    bencher.iter(|| native_f70dbb8caffe8148(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F70DBB8CAFFE8148.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f70dbb8caffe8148(regime);
                    bencher.iter(|| reference_f70dbb8caffe8148(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_55A703ABDCD4198C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_55a703abdcd4198c(regime);
                    bencher.iter(|| native_55a703abdcd4198c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_55A703ABDCD4198C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_55a703abdcd4198c(regime);
                    bencher.iter(|| reference_55a703abdcd4198c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DFFCC95554604FA0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dffcc95554604fa0(regime);
                    bencher.iter(|| native_dffcc95554604fa0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DFFCC95554604FA0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dffcc95554604fa0(regime);
                    bencher.iter(|| reference_dffcc95554604fa0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_44641044CC3932D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_44641044cc3932d6(regime);
                    bencher.iter(|| native_44641044cc3932d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_44641044CC3932D6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_44641044cc3932d6(regime);
                    bencher.iter(|| reference_44641044cc3932d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_97A4326A403E2C78.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_97a4326a403e2c78(regime);
                    bencher.iter(|| native_97a4326a403e2c78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_97A4326A403E2C78.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_97a4326a403e2c78(regime);
                    bencher.iter(|| reference_97a4326a403e2c78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_63E3D532F57F9A24.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_63e3d532f57f9a24(regime);
                    bencher.iter(|| native_63e3d532f57f9a24(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_63E3D532F57F9A24.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_63e3d532f57f9a24(regime);
                    bencher.iter(|| reference_63e3d532f57f9a24(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_75124390637623FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_75124390637623fd(regime);
                    bencher.iter(|| native_75124390637623fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_75124390637623FD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_75124390637623fd(regime);
                    bencher.iter(|| reference_75124390637623fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CFAB1DC614249CEC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cfab1dc614249cec(regime);
                    bencher.iter(|| native_cfab1dc614249cec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CFAB1DC614249CEC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cfab1dc614249cec(regime);
                    bencher.iter(|| reference_cfab1dc614249cec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BA399A331F10D01A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ba399a331f10d01a(regime);
                    bencher.iter(|| native_ba399a331f10d01a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BA399A331F10D01A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ba399a331f10d01a(regime);
                    bencher.iter(|| reference_ba399a331f10d01a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3053E1843A91C96D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3053e1843a91c96d(regime);
                    bencher.iter(|| native_3053e1843a91c96d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3053E1843A91C96D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3053e1843a91c96d(regime);
                    bencher.iter(|| reference_3053e1843a91c96d(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_46E47D716DB07E34 , REFERENCE_46E47D716DB07E34 , NATIVE_9C96509782BE717E , REFERENCE_9C96509782BE717E , NATIVE_4C0E4D94CFF5382A , REFERENCE_4C0E4D94CFF5382A , NATIVE_5ADF59ED47AD0FB6 , REFERENCE_5ADF59ED47AD0FB6 , NATIVE_22891E109D02CC0D , REFERENCE_22891E109D02CC0D , NATIVE_7CAFDCA6E33B4D2B , REFERENCE_7CAFDCA6E33B4D2B , NATIVE_C139C438ADF821F1 , REFERENCE_C139C438ADF821F1 , NATIVE_0B222C4E18E7776E , REFERENCE_0B222C4E18E7776E , NATIVE_D831F8EB6B73D50A , REFERENCE_D831F8EB6B73D50A , NATIVE_4283B7570A7EABA9 , REFERENCE_4283B7570A7EABA9 , NATIVE_A3EAD142B5D167F4 , REFERENCE_A3EAD142B5D167F4 , NATIVE_D8390777D61A668E , REFERENCE_D8390777D61A668E , NATIVE_92440C884F3F714B , REFERENCE_92440C884F3F714B , NATIVE_F282A4D73393974D , REFERENCE_F282A4D73393974D , NATIVE_FFEFC67E17295878 , REFERENCE_FFEFC67E17295878 , NATIVE_87A30DAB6610C8F6 , REFERENCE_87A30DAB6610C8F6 , NATIVE_6BBCF3B61940AC0A , REFERENCE_6BBCF3B61940AC0A , NATIVE_4F1F95193FD79AC9 , REFERENCE_4F1F95193FD79AC9 , NATIVE_B6A10F48AF555012 , REFERENCE_B6A10F48AF555012 , NATIVE_2888BCB1194A965D , REFERENCE_2888BCB1194A965D , NATIVE_8FB40A2E4B15B345 , REFERENCE_8FB40A2E4B15B345 , NATIVE_2818BF1CCDE70A38 , REFERENCE_2818BF1CCDE70A38 , NATIVE_F70DBB8CAFFE8148 , REFERENCE_F70DBB8CAFFE8148 , NATIVE_55A703ABDCD4198C , REFERENCE_55A703ABDCD4198C , NATIVE_DFFCC95554604FA0 , REFERENCE_DFFCC95554604FA0 , NATIVE_44641044CC3932D6 , REFERENCE_44641044CC3932D6 , NATIVE_97A4326A403E2C78 , REFERENCE_97A4326A403E2C78 , NATIVE_63E3D532F57F9A24 , REFERENCE_63E3D532F57F9A24 , NATIVE_75124390637623FD , REFERENCE_75124390637623FD , NATIVE_CFAB1DC614249CEC , REFERENCE_CFAB1DC614249CEC , NATIVE_BA399A331F10D01A , REFERENCE_BA399A331F10D01A , NATIVE_3053E1843A91C96D , REFERENCE_3053E1843A91C96D] , } , } ,);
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
