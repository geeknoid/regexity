//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_repeat_unicode_001";
regexity::regex!(Native0, "([^@]*)@(.*)", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "([^@]*)@(.*)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(.*)#(.*)", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(.*)#(.*)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(.*) does not export '(.*)'", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(.*) does not export '(.*)'", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "([a-z\\d])(\\w*)", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "([a-z\\d])(\\w*)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "(<strong data-placeholder=\"dependent-github\">)(.*?)(<\\/strong>)",
    dialect = JavaScript
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "(<strong data-placeholder=\"dependent-github\">)(.*?)(<\\/strong>)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "(<strong data-placeholder=\"dependent-npm\">)(.*?)(<\\/strong>)",
    dialect = JavaScript
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "(<strong data-placeholder=\"dependent-npm\">)(.*?)(<\\/strong>)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "(pub const PNPM_VERSION: &str = )\"[^\"]*\"",
    dialect = JavaScript
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "(pub const PNPM_VERSION: &str = )\"[^\"]*\"",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "(\\[\\[package\\]\\]\\nname = \"pnpr\"\\nversion = )\"[^\"]*\"",
    dialect = JavaScript
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "(\\[\\[package\\]\\]\\nname = \"pnpr\"\\nversion = )\"[^\"]*\"",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "[\"'`](webpack\\/lib\\/[^\"'`]+)[\"'`]",
    dialect = JavaScript
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "[\"'`](webpack\\/lib\\/[^\"'`]+)[\"'`]",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "['\"](.*?)['\"]", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "['\"](.*?)['\"]", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "[-0-9A-Za-z]\\s+", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "[-0-9A-Za-z]\\s+", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "[$A-Za-z_][\\w$]*", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "[$A-Za-z_][\\w$]*", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "[/\\\\]playwright[^/\\\\]*[/\\\\]node_modules[/\\\\]",
    dialect = JavaScript
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "[/\\\\]playwright[^/\\\\]*[/\\\\]node_modules[/\\\\]",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "[\\n\\t]+([\\d\\.e\\-\\[\\]]+)",
    dialect = JavaScript
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "[\\n\\t]+([\\d\\.e\\-\\[\\]]+)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\s+(.)(\\w*)", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\s+(.)(\\w*)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "[^@]+@(.*?webview_devtools_remote_?.*)",
    dialect = JavaScript
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "[^@]+@(.*?webview_devtools_remote_?.*)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "\\s+at(.*)", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\s+at(.*)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\d+\\.", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\d+\\.", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\s+class=\"\"", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\s+class=\"\"", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\s+\\n", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\s+\\n", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "[^:]+:.+", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "[^:]+:.+", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\s+as\\s+", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\s+as\\s+", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\s+-\\s+", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\s+-\\s+", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\w+-\\w+", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\w+-\\w+", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\s+OR\\s+", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\s+OR\\s+", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, ".+\\[\\.\\.\\.[^\\]]+\\]", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, ".+\\[\\.\\.\\.[^\\]]+\\]", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\d+\\/\\d+ ", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\d+\\/\\d+ ", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "\\d+\\.\\d+\\.\\d+-(.*)\\.\\d+",
    dialect = JavaScript
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\d+\\.\\d+\\.\\d+-(.*)\\.\\d+", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "[^@]+@.*?webview_devtools_remote_?(\\d*)",
    dialect = JavaScript
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "[^@]+@.*?webview_devtools_remote_?(\\d*)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, ".+\\.[A-Z]?", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, ".+\\.[A-Z]?", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "-+(\\w)", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "-+(\\w)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "\\*{2}([^*]+)\\*{2}", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\*{2}([^*]+)\\*{2}", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2504usize,
        id: "52c4cb5e9465ef4f",
        pattern: "([^@]*)@(.*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/server/firefox/ffPage.ts",
        dialect: "javascript",
        native: Some(native_count_0),
        rust: Some(rust_count_0),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 637usize,
        id: "df9238a93ba97ab0",
        pattern: "(.*)#(.*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/doclint/documentation.js",
        dialect: "javascript",
        native: Some(native_count_1),
        rust: Some(rust_count_1),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 635usize,
        id: "380933e8ded6f00f",
        pattern: "(.*) does not export '(.*)'",
        engine: "ECMAScript RegExp",
        url: "https://github.com/parcel-bundler/parcel/blob/59484858a1a0bcbb71f74088956bb437a2db6505/packages/dev/esm-fuzzer/index.js",
        dialect: "javascript",
        native: Some(native_count_2),
        rust: Some(rust_count_2),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 2558usize,
        id: "571cd3d038336132",
        pattern: "([a-z\\d])(\\w*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/core/AxiosHeaders.js",
        dialect: "javascript",
        native: Some(native_count_3),
        rust: Some(rust_count_3),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 814usize,
        id: "1819878c9eab88e2",
        pattern: "(<strong data-placeholder=\"dependent-github\">)(.*?)(<\\/strong>)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/scripts/release/steps/update-dependents-count.js",
        dialect: "javascript",
        native: Some(native_count_4),
        rust: Some(rust_count_4),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 815usize,
        id: "47f4565061e4da42",
        pattern: "(<strong data-placeholder=\"dependent-npm\">)(.*?)(<\\/strong>)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/scripts/release/steps/update-dependents-count.js",
        dialect: "javascript",
        native: Some(native_count_5),
        rust: Some(rust_count_5),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 3172usize,
        id: "687ba6d7c63a6978",
        pattern: "(pub const PNPM_VERSION: &str = )\"[^\"]*\"",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/.meta-updater/src/index.ts",
        dialect: "javascript",
        native: Some(native_count_6),
        rust: Some(rust_count_6),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 2688usize,
        id: "cb8b2d179565627d",
        pattern: "(\\[\\[package\\]\\]\\nname = \"pnpr\"\\nversion = )\"[^\"]*\"",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/.meta-updater/src/index.ts",
        dialect: "javascript",
        native: Some(native_count_7),
        rust: Some(rust_count_7),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 5332usize,
        id: "971ca7fbfa8fcf3c",
        pattern: "[\"'`](webpack\\/lib\\/[^\"'`]+)[\"'`]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-internal-serializables.js",
        dialect: "javascript",
        native: Some(native_count_8),
        rust: Some(rust_count_8),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 5371usize,
        id: "a1268ca7cab77465",
        pattern: "['\"](.*?)['\"]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-upgrade/src/codemods/css/analyze.ts",
        dialect: "javascript",
        native: Some(native_count_9),
        rust: Some(rust_count_9),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 5430usize,
        id: "1076720859d2a9ce",
        pattern: "[-0-9A-Za-z]\\s+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/util/semver.js",
        dialect: "javascript",
        native: Some(native_count_10),
        rust: Some(rust_count_10),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 5351usize,
        id: "abf231166522db35",
        pattern: "[$A-Za-z_][\\w$]*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/optimize/ConcatenatedModule.js",
        dialect: "javascript",
        native: Some(native_count_11),
        rust: Some(rust_count_11),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 5479usize,
        id: "7d9aea41d9f7168e",
        pattern: "[/\\\\]playwright[^/\\\\]*[/\\\\]node_modules[/\\\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/utils/stackTrace.ts",
        dialect: "javascript",
        native: Some(native_count_12),
        rust: Some(rust_count_12),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 5689usize,
        id: "4217647cd227a7ee",
        pattern: "[\\n\\t]+([\\d\\.e\\-\\[\\]]+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/editor/js/Sidebar.Geometry.js",
        dialect: "javascript",
        native: Some(native_count_13),
        rust: Some(rust_count_13),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 8296usize,
        id: "c23a3cede1728ebe",
        pattern: "\\s+(.)(\\w*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/language-tools/language-server/src/core/utils.ts",
        dialect: "javascript",
        native: Some(native_count_14),
        rust: Some(rust_count_14),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 5926usize,
        id: "046a7c6654f320bb",
        pattern: "[^@]+@(.*?webview_devtools_remote_?.*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/server/android/android.ts",
        dialect: "javascript",
        native: Some(native_count_15),
        rust: Some(rust_count_15),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 8322usize,
        id: "66fa45633f06392f",
        pattern: "\\s+at(.*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-core/src/collectHandles.ts",
        dialect: "javascript",
        native: Some(native_count_16),
        rust: Some(rust_count_16),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 8030usize,
        id: "63b0120c6a1c2e6c",
        pattern: "\\d+\\.",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/react/src/version.ts",
        dialect: "javascript",
        native: Some(native_count_17),
        rust: Some(rust_count_17),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 8323usize,
        id: "a81386e3e3fe2c8e",
        pattern: "\\s+class=\"\"",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/svelte/src/server.ts",
        dialect: "javascript",
        native: Some(native_count_18),
        rust: Some(rust_count_18),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 8319usize,
        id: "eb552b4b7b46b4f3",
        pattern: "\\s+\\n",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/BannerPlugin.js",
        dialect: "javascript",
        native: Some(native_count_19),
        rust: Some(rust_count_19),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 5924usize,
        id: "77aa884e59f1efeb",
        pattern: "[^:]+:.+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/commands/team.js",
        dialect: "javascript",
        native: Some(native_count_20),
        rust: Some(rust_count_20),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 8320usize,
        id: "92c2896241cab8c5",
        pattern: "\\s+as\\s+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/CssParser.js",
        dialect: "javascript",
        native: Some(native_count_21),
        rust: Some(rust_count_21),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 8306usize,
        id: "93622d84f7817096",
        pattern: "\\s+-\\s+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/util/semver.js",
        dialect: "javascript",
        native: Some(native_count_22),
        rust: Some(rust_count_22),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 8386usize,
        id: "b5146b54fd52d506",
        pattern: "\\w+-\\w+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/utils/extract_svelte_ignore.js",
        dialect: "javascript",
        native: Some(native_count_23),
        rust: Some(rust_count_23),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 8314usize,
        id: "d59218ca6cd896ca",
        pattern: "\\s+OR\\s+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/deps/compliance/license-resolver/src/index.ts",
        dialect: "javascript",
        native: Some(native_count_24),
        rust: Some(rust_count_24),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 3549usize,
        id: "7744fa3e956a42a4",
        pattern: ".+\\[\\.\\.\\.[^\\]]+\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/routing/segment.ts",
        dialect: "javascript",
        native: Some(native_count_25),
        rust: Some(rust_count_25),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 8036usize,
        id: "eec68818c399838c",
        pattern: "\\d+\\/\\d+ ",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/ProgressPlugin.js",
        dialect: "javascript",
        native: Some(native_count_26),
        rust: Some(rust_count_26),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 8033usize,
        id: "3dce78d5a21ff56b",
        pattern: "\\d+\\.\\d+\\.\\d+-(.*)\\.\\d+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/scripts/release-channel.js",
        dialect: "javascript",
        native: Some(native_count_27),
        rust: Some(rust_count_27),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 5927usize,
        id: "6131a480c2959a25",
        pattern: "[^@]+@.*?webview_devtools_remote_?(\\d*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/server/android/android.ts",
        dialect: "javascript",
        native: Some(native_count_28),
        rust: Some(rust_count_28),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 3547usize,
        id: "5ed59dd7c841d88b",
        pattern: ".+\\.[A-Z]?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/language-tools/language-server/src/plugins/utils.ts",
        dialect: "javascript",
        native: Some(native_count_29),
        rust: Some(rust_count_29),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 3310usize,
        id: "3ae152641b72ec75",
        pattern: "-+(\\w)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/util/conventions.js",
        dialect: "javascript",
        native: Some(native_count_30),
        rust: Some(rust_count_30),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 6572usize,
        id: "c2ce1b9a91b67923",
        pattern: "\\*{2}([^*]+)\\*{2}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/parcel-bundler/parcel/blob/59484858a1a0bcbb71f74088956bb437a2db6505/packages/core/markdown-ansi/src/markdown-ansi.js",
        dialect: "javascript",
        native: Some(native_count_31),
        rust: Some(rust_count_31),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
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
    fn setup_native_52c4cb5e9465ef4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_52C4CB5E9465EF4F,
        GROUP_NAME,
        "count_javascript_pattern_52c4cb5e9465ef4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_52c4cb5e9465ef4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_52c4cb5e9465ef4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_52c4cb5e9465ef4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_52c4cb5e9465ef4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_52c4cb5e9465ef4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_52c4cb5e9465ef4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_52c4cb5e9465ef4f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_52c4cb5e9465ef4f)]
    #[bench::space_run(args = (8usize), setup = setup_native_52c4cb5e9465ef4f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_52c4cb5e9465ef4f)]
    #[bench::alternating(args = (10usize), setup = setup_native_52c4cb5e9465ef4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_52c4cb5e9465ef4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_52c4cb5e9465ef4f)]
    fn native_52c4cb5e9465ef4f(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_52c4cb5e9465ef4f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_52c4cb5e9465ef4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_52C4CB5E9465EF4F,
        GROUP_NAME,
        "count_rust_pattern_52c4cb5e9465ef4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_52c4cb5e9465ef4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_52c4cb5e9465ef4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_52c4cb5e9465ef4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_52c4cb5e9465ef4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_52c4cb5e9465ef4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_52c4cb5e9465ef4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_52c4cb5e9465ef4f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_52c4cb5e9465ef4f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_52c4cb5e9465ef4f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_52c4cb5e9465ef4f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_52c4cb5e9465ef4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_52c4cb5e9465ef4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_52c4cb5e9465ef4f)]
    fn rust_52c4cb5e9465ef4f(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_52c4cb5e9465ef4f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_52c4cb5e9465ef4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_52C4CB5E9465EF4F,
        GROUP_NAME,
        "count_rust_pattern_52c4cb5e9465ef4f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_52c4cb5e9465ef4f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_52c4cb5e9465ef4f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_52c4cb5e9465ef4f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_52c4cb5e9465ef4f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_52c4cb5e9465ef4f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_52c4cb5e9465ef4f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_52c4cb5e9465ef4f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_52c4cb5e9465ef4f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_52c4cb5e9465ef4f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_52c4cb5e9465ef4f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_52c4cb5e9465ef4f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_52c4cb5e9465ef4f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_52c4cb5e9465ef4f)]
    fn reference_52c4cb5e9465ef4f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_52c4cb5e9465ef4f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_df9238a93ba97ab0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DF9238A93BA97AB0,
        GROUP_NAME,
        "count_javascript_pattern_df9238a93ba97ab0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_df9238a93ba97ab0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_df9238a93ba97ab0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_df9238a93ba97ab0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_df9238a93ba97ab0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_df9238a93ba97ab0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_df9238a93ba97ab0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_df9238a93ba97ab0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_df9238a93ba97ab0)]
    #[bench::space_run(args = (8usize), setup = setup_native_df9238a93ba97ab0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_df9238a93ba97ab0)]
    #[bench::alternating(args = (10usize), setup = setup_native_df9238a93ba97ab0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_df9238a93ba97ab0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_df9238a93ba97ab0)]
    fn native_df9238a93ba97ab0(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_df9238a93ba97ab0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_df9238a93ba97ab0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DF9238A93BA97AB0,
        GROUP_NAME,
        "count_rust_pattern_df9238a93ba97ab0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_df9238a93ba97ab0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_df9238a93ba97ab0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_df9238a93ba97ab0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_df9238a93ba97ab0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_df9238a93ba97ab0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_df9238a93ba97ab0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_df9238a93ba97ab0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_df9238a93ba97ab0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_df9238a93ba97ab0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_df9238a93ba97ab0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_df9238a93ba97ab0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_df9238a93ba97ab0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_df9238a93ba97ab0)]
    fn rust_df9238a93ba97ab0(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_df9238a93ba97ab0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df9238a93ba97ab0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF9238A93BA97AB0,
        GROUP_NAME,
        "count_rust_pattern_df9238a93ba97ab0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df9238a93ba97ab0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df9238a93ba97ab0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df9238a93ba97ab0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df9238a93ba97ab0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df9238a93ba97ab0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df9238a93ba97ab0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df9238a93ba97ab0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df9238a93ba97ab0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df9238a93ba97ab0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df9238a93ba97ab0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df9238a93ba97ab0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df9238a93ba97ab0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df9238a93ba97ab0)]
    fn reference_df9238a93ba97ab0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df9238a93ba97ab0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_380933e8ded6f00f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_380933E8DED6F00F,
        GROUP_NAME,
        "count_javascript_does_not_export_380933e8ded6f00f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_380933e8ded6f00f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_380933e8ded6f00f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_380933e8ded6f00f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_380933e8ded6f00f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_380933e8ded6f00f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_380933e8ded6f00f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_380933e8ded6f00f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_380933e8ded6f00f)]
    #[bench::space_run(args = (8usize), setup = setup_native_380933e8ded6f00f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_380933e8ded6f00f)]
    #[bench::alternating(args = (10usize), setup = setup_native_380933e8ded6f00f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_380933e8ded6f00f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_380933e8ded6f00f)]
    fn native_380933e8ded6f00f(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_380933e8ded6f00f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_380933e8ded6f00f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_380933E8DED6F00F,
        GROUP_NAME,
        "count_rust_does_not_export_380933e8ded6f00f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_380933e8ded6f00f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_380933e8ded6f00f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_380933e8ded6f00f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_380933e8ded6f00f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_380933e8ded6f00f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_380933e8ded6f00f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_380933e8ded6f00f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_380933e8ded6f00f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_380933e8ded6f00f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_380933e8ded6f00f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_380933e8ded6f00f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_380933e8ded6f00f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_380933e8ded6f00f)]
    fn rust_380933e8ded6f00f(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_380933e8ded6f00f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_380933e8ded6f00f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_380933E8DED6F00F,
        GROUP_NAME,
        "count_rust_does_not_export_380933e8ded6f00f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_380933e8ded6f00f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_380933e8ded6f00f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_380933e8ded6f00f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_380933e8ded6f00f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_380933e8ded6f00f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_380933e8ded6f00f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_380933e8ded6f00f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_380933e8ded6f00f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_380933e8ded6f00f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_380933e8ded6f00f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_380933e8ded6f00f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_380933e8ded6f00f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_380933e8ded6f00f)]
    fn reference_380933e8ded6f00f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_380933e8ded6f00f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_571cd3d038336132(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_571CD3D038336132,
        GROUP_NAME,
        "count_javascript_a_z_d_w_571cd3d038336132"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_571cd3d038336132)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_571cd3d038336132)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_571cd3d038336132)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_571cd3d038336132)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_571cd3d038336132)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_571cd3d038336132)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_571cd3d038336132)]
    #[bench::zero_run(args = (7usize), setup = setup_native_571cd3d038336132)]
    #[bench::space_run(args = (8usize), setup = setup_native_571cd3d038336132)]
    #[bench::newline_run(args = (9usize), setup = setup_native_571cd3d038336132)]
    #[bench::alternating(args = (10usize), setup = setup_native_571cd3d038336132)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_571cd3d038336132)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_571cd3d038336132)]
    fn native_571cd3d038336132(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_571cd3d038336132"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_571cd3d038336132(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_571CD3D038336132,
        GROUP_NAME,
        "count_rust_a_z_d_w_571cd3d038336132"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_571cd3d038336132)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_571cd3d038336132)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_571cd3d038336132)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_571cd3d038336132)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_571cd3d038336132)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_571cd3d038336132)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_571cd3d038336132)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_571cd3d038336132)]
    #[bench::space_run(args = (8usize), setup = setup_rust_571cd3d038336132)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_571cd3d038336132)]
    #[bench::alternating(args = (10usize), setup = setup_rust_571cd3d038336132)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_571cd3d038336132)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_571cd3d038336132)]
    fn rust_571cd3d038336132(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_571cd3d038336132"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_571cd3d038336132(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_571CD3D038336132,
        GROUP_NAME,
        "count_rust_a_z_d_w_571cd3d038336132"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_571cd3d038336132)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_571cd3d038336132)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_571cd3d038336132)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_571cd3d038336132)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_571cd3d038336132)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_571cd3d038336132)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_571cd3d038336132)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_571cd3d038336132)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_571cd3d038336132)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_571cd3d038336132)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_571cd3d038336132)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_571cd3d038336132)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_571cd3d038336132)]
    fn reference_571cd3d038336132(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_571cd3d038336132"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1819878c9eab88e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1819878C9EAB88E2,
        GROUP_NAME,
        "count_javascript_strong_data_placeholder_depe_1819878c9eab88e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1819878c9eab88e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1819878c9eab88e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1819878c9eab88e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1819878c9eab88e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1819878c9eab88e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1819878c9eab88e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1819878c9eab88e2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1819878c9eab88e2)]
    #[bench::space_run(args = (8usize), setup = setup_native_1819878c9eab88e2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1819878c9eab88e2)]
    #[bench::alternating(args = (10usize), setup = setup_native_1819878c9eab88e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1819878c9eab88e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1819878c9eab88e2)]
    fn native_1819878c9eab88e2(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1819878c9eab88e2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1819878c9eab88e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1819878C9EAB88E2,
        GROUP_NAME,
        "count_rust_strong_data_placeholder_depe_1819878c9eab88e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1819878c9eab88e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1819878c9eab88e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1819878c9eab88e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1819878c9eab88e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1819878c9eab88e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1819878c9eab88e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1819878c9eab88e2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1819878c9eab88e2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1819878c9eab88e2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1819878c9eab88e2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1819878c9eab88e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1819878c9eab88e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1819878c9eab88e2)]
    fn rust_1819878c9eab88e2(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1819878c9eab88e2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1819878c9eab88e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1819878C9EAB88E2,
        GROUP_NAME,
        "count_rust_strong_data_placeholder_depe_1819878c9eab88e2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1819878c9eab88e2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1819878c9eab88e2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1819878c9eab88e2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1819878c9eab88e2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1819878c9eab88e2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1819878c9eab88e2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1819878c9eab88e2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1819878c9eab88e2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1819878c9eab88e2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1819878c9eab88e2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1819878c9eab88e2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1819878c9eab88e2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1819878c9eab88e2)]
    fn reference_1819878c9eab88e2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1819878c9eab88e2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_47f4565061e4da42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_47F4565061E4DA42,
        GROUP_NAME,
        "count_javascript_strong_data_placeholder_depe_47f4565061e4da42"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_47f4565061e4da42)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_47f4565061e4da42)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_47f4565061e4da42)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_47f4565061e4da42)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_47f4565061e4da42)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_47f4565061e4da42)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_47f4565061e4da42)]
    #[bench::zero_run(args = (7usize), setup = setup_native_47f4565061e4da42)]
    #[bench::space_run(args = (8usize), setup = setup_native_47f4565061e4da42)]
    #[bench::newline_run(args = (9usize), setup = setup_native_47f4565061e4da42)]
    #[bench::alternating(args = (10usize), setup = setup_native_47f4565061e4da42)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_47f4565061e4da42)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_47f4565061e4da42)]
    fn native_47f4565061e4da42(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_47f4565061e4da42"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_47f4565061e4da42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_47F4565061E4DA42,
        GROUP_NAME,
        "count_rust_strong_data_placeholder_depe_47f4565061e4da42"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_47f4565061e4da42)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_47f4565061e4da42)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_47f4565061e4da42)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_47f4565061e4da42)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_47f4565061e4da42)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_47f4565061e4da42)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_47f4565061e4da42)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_47f4565061e4da42)]
    #[bench::space_run(args = (8usize), setup = setup_rust_47f4565061e4da42)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_47f4565061e4da42)]
    #[bench::alternating(args = (10usize), setup = setup_rust_47f4565061e4da42)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_47f4565061e4da42)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_47f4565061e4da42)]
    fn rust_47f4565061e4da42(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_47f4565061e4da42"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_47f4565061e4da42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_47F4565061E4DA42,
        GROUP_NAME,
        "count_rust_strong_data_placeholder_depe_47f4565061e4da42"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_47f4565061e4da42)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_47f4565061e4da42)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_47f4565061e4da42)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_47f4565061e4da42)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_47f4565061e4da42)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_47f4565061e4da42)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_47f4565061e4da42)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_47f4565061e4da42)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_47f4565061e4da42)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_47f4565061e4da42)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_47f4565061e4da42)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_47f4565061e4da42)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_47f4565061e4da42)]
    fn reference_47f4565061e4da42(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_47f4565061e4da42"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_687ba6d7c63a6978(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_687BA6D7C63A6978,
        GROUP_NAME,
        "count_rust_pub_const_pnpm_version_687ba6d7c63a6978"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_687ba6d7c63a6978)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_687ba6d7c63a6978)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_687ba6d7c63a6978)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_687ba6d7c63a6978)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_687ba6d7c63a6978)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_687ba6d7c63a6978)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_687ba6d7c63a6978)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_687ba6d7c63a6978)]
    #[bench::space_run(args = (8usize), setup = setup_rust_687ba6d7c63a6978)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_687ba6d7c63a6978)]
    #[bench::alternating(args = (10usize), setup = setup_rust_687ba6d7c63a6978)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_687ba6d7c63a6978)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_687ba6d7c63a6978)]
    fn rust_687ba6d7c63a6978(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_687ba6d7c63a6978"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_687ba6d7c63a6978(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_687BA6D7C63A6978,
        GROUP_NAME,
        "count_rust_pub_const_pnpm_version_687ba6d7c63a6978"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_687ba6d7c63a6978)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_687ba6d7c63a6978)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_687ba6d7c63a6978)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_687ba6d7c63a6978)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_687ba6d7c63a6978)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_687ba6d7c63a6978)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_687ba6d7c63a6978)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_687ba6d7c63a6978)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_687ba6d7c63a6978)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_687ba6d7c63a6978)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_687ba6d7c63a6978)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_687ba6d7c63a6978)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_687ba6d7c63a6978)]
    fn reference_687ba6d7c63a6978(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_687ba6d7c63a6978"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cb8b2d179565627d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CB8B2D179565627D,
        GROUP_NAME,
        "count_rust_package_nname_pnpr_nversion_cb8b2d179565627d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cb8b2d179565627d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cb8b2d179565627d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cb8b2d179565627d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cb8b2d179565627d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cb8b2d179565627d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cb8b2d179565627d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cb8b2d179565627d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cb8b2d179565627d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cb8b2d179565627d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cb8b2d179565627d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cb8b2d179565627d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cb8b2d179565627d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cb8b2d179565627d)]
    fn rust_cb8b2d179565627d(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cb8b2d179565627d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cb8b2d179565627d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CB8B2D179565627D,
        GROUP_NAME,
        "count_rust_package_nname_pnpr_nversion_cb8b2d179565627d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cb8b2d179565627d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cb8b2d179565627d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cb8b2d179565627d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cb8b2d179565627d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cb8b2d179565627d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cb8b2d179565627d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cb8b2d179565627d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cb8b2d179565627d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cb8b2d179565627d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cb8b2d179565627d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cb8b2d179565627d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cb8b2d179565627d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cb8b2d179565627d)]
    fn reference_cb8b2d179565627d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cb8b2d179565627d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_971ca7fbfa8fcf3c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_971CA7FBFA8FCF3C,
        GROUP_NAME,
        "count_rust_webpack_lib_971ca7fbfa8fcf3c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_971ca7fbfa8fcf3c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_971ca7fbfa8fcf3c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_971ca7fbfa8fcf3c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_971ca7fbfa8fcf3c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_971ca7fbfa8fcf3c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_971ca7fbfa8fcf3c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_971ca7fbfa8fcf3c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_971ca7fbfa8fcf3c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_971ca7fbfa8fcf3c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_971ca7fbfa8fcf3c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_971ca7fbfa8fcf3c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_971ca7fbfa8fcf3c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_971ca7fbfa8fcf3c)]
    fn rust_971ca7fbfa8fcf3c(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_971ca7fbfa8fcf3c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_971ca7fbfa8fcf3c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_971CA7FBFA8FCF3C,
        GROUP_NAME,
        "count_rust_webpack_lib_971ca7fbfa8fcf3c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_971ca7fbfa8fcf3c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_971ca7fbfa8fcf3c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_971ca7fbfa8fcf3c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_971ca7fbfa8fcf3c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_971ca7fbfa8fcf3c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_971ca7fbfa8fcf3c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_971ca7fbfa8fcf3c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_971ca7fbfa8fcf3c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_971ca7fbfa8fcf3c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_971ca7fbfa8fcf3c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_971ca7fbfa8fcf3c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_971ca7fbfa8fcf3c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_971ca7fbfa8fcf3c)]
    fn reference_971ca7fbfa8fcf3c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_971ca7fbfa8fcf3c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a1268ca7cab77465(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A1268CA7CAB77465,
        GROUP_NAME,
        "count_javascript_pattern_a1268ca7cab77465"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a1268ca7cab77465)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a1268ca7cab77465)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a1268ca7cab77465)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a1268ca7cab77465)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a1268ca7cab77465)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a1268ca7cab77465)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a1268ca7cab77465)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a1268ca7cab77465)]
    #[bench::space_run(args = (8usize), setup = setup_native_a1268ca7cab77465)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a1268ca7cab77465)]
    #[bench::alternating(args = (10usize), setup = setup_native_a1268ca7cab77465)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a1268ca7cab77465)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a1268ca7cab77465)]
    fn native_a1268ca7cab77465(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a1268ca7cab77465"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a1268ca7cab77465(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A1268CA7CAB77465,
        GROUP_NAME,
        "count_rust_pattern_a1268ca7cab77465"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a1268ca7cab77465)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a1268ca7cab77465)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a1268ca7cab77465)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a1268ca7cab77465)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a1268ca7cab77465)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a1268ca7cab77465)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a1268ca7cab77465)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a1268ca7cab77465)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a1268ca7cab77465)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a1268ca7cab77465)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a1268ca7cab77465)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a1268ca7cab77465)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a1268ca7cab77465)]
    fn rust_a1268ca7cab77465(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a1268ca7cab77465"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a1268ca7cab77465(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A1268CA7CAB77465,
        GROUP_NAME,
        "count_rust_pattern_a1268ca7cab77465"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a1268ca7cab77465)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a1268ca7cab77465)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a1268ca7cab77465)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a1268ca7cab77465)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a1268ca7cab77465)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a1268ca7cab77465)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a1268ca7cab77465)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a1268ca7cab77465)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a1268ca7cab77465)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a1268ca7cab77465)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a1268ca7cab77465)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a1268ca7cab77465)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a1268ca7cab77465)]
    fn reference_a1268ca7cab77465(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a1268ca7cab77465"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1076720859d2a9ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1076720859D2A9CE,
        GROUP_NAME,
        "count_javascript_0_9a_za_z_1076720859d2a9ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1076720859d2a9ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1076720859d2a9ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1076720859d2a9ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1076720859d2a9ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1076720859d2a9ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1076720859d2a9ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1076720859d2a9ce)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1076720859d2a9ce)]
    #[bench::space_run(args = (8usize), setup = setup_native_1076720859d2a9ce)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1076720859d2a9ce)]
    #[bench::alternating(args = (10usize), setup = setup_native_1076720859d2a9ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1076720859d2a9ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1076720859d2a9ce)]
    fn native_1076720859d2a9ce(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1076720859d2a9ce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1076720859d2a9ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1076720859D2A9CE,
        GROUP_NAME,
        "count_rust_0_9a_za_z_1076720859d2a9ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1076720859d2a9ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1076720859d2a9ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1076720859d2a9ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1076720859d2a9ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1076720859d2a9ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1076720859d2a9ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1076720859d2a9ce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1076720859d2a9ce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1076720859d2a9ce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1076720859d2a9ce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1076720859d2a9ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1076720859d2a9ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1076720859d2a9ce)]
    fn rust_1076720859d2a9ce(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1076720859d2a9ce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1076720859d2a9ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1076720859D2A9CE,
        GROUP_NAME,
        "count_rust_0_9a_za_z_1076720859d2a9ce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1076720859d2a9ce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1076720859d2a9ce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1076720859d2a9ce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1076720859d2a9ce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1076720859d2a9ce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1076720859d2a9ce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1076720859d2a9ce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1076720859d2a9ce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1076720859d2a9ce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1076720859d2a9ce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1076720859d2a9ce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1076720859d2a9ce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1076720859d2a9ce)]
    fn reference_1076720859d2a9ce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1076720859d2a9ce"
        );
        std::hint::black_box(result)
    }
    fn setup_native_abf231166522db35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ABF231166522DB35,
        GROUP_NAME,
        "count_javascript_a_za_z_w_abf231166522db35"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_abf231166522db35)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_abf231166522db35)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_abf231166522db35)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_abf231166522db35)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_abf231166522db35)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_abf231166522db35)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_abf231166522db35)]
    #[bench::zero_run(args = (7usize), setup = setup_native_abf231166522db35)]
    #[bench::space_run(args = (8usize), setup = setup_native_abf231166522db35)]
    #[bench::newline_run(args = (9usize), setup = setup_native_abf231166522db35)]
    #[bench::alternating(args = (10usize), setup = setup_native_abf231166522db35)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_abf231166522db35)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_abf231166522db35)]
    fn native_abf231166522db35(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_abf231166522db35"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_abf231166522db35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ABF231166522DB35,
        GROUP_NAME,
        "count_rust_a_za_z_w_abf231166522db35"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_abf231166522db35)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_abf231166522db35)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_abf231166522db35)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_abf231166522db35)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_abf231166522db35)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_abf231166522db35)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_abf231166522db35)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_abf231166522db35)]
    #[bench::space_run(args = (8usize), setup = setup_rust_abf231166522db35)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_abf231166522db35)]
    #[bench::alternating(args = (10usize), setup = setup_rust_abf231166522db35)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_abf231166522db35)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_abf231166522db35)]
    fn rust_abf231166522db35(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_abf231166522db35"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_abf231166522db35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ABF231166522DB35,
        GROUP_NAME,
        "count_rust_a_za_z_w_abf231166522db35"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_abf231166522db35)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_abf231166522db35)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_abf231166522db35)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_abf231166522db35)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_abf231166522db35)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_abf231166522db35)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_abf231166522db35)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_abf231166522db35)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_abf231166522db35)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_abf231166522db35)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_abf231166522db35)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_abf231166522db35)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_abf231166522db35)]
    fn reference_abf231166522db35(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_abf231166522db35"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7d9aea41d9f7168e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7D9AEA41D9F7168E,
        GROUP_NAME,
        "count_rust_playwright_node_modules_7d9aea41d9f7168e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7d9aea41d9f7168e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7d9aea41d9f7168e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7d9aea41d9f7168e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7d9aea41d9f7168e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7d9aea41d9f7168e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7d9aea41d9f7168e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7d9aea41d9f7168e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7d9aea41d9f7168e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7d9aea41d9f7168e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7d9aea41d9f7168e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7d9aea41d9f7168e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7d9aea41d9f7168e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7d9aea41d9f7168e)]
    fn rust_7d9aea41d9f7168e(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7d9aea41d9f7168e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7d9aea41d9f7168e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7D9AEA41D9F7168E,
        GROUP_NAME,
        "count_rust_playwright_node_modules_7d9aea41d9f7168e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7d9aea41d9f7168e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7d9aea41d9f7168e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7d9aea41d9f7168e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7d9aea41d9f7168e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7d9aea41d9f7168e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7d9aea41d9f7168e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7d9aea41d9f7168e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7d9aea41d9f7168e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7d9aea41d9f7168e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7d9aea41d9f7168e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7d9aea41d9f7168e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7d9aea41d9f7168e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7d9aea41d9f7168e)]
    fn reference_7d9aea41d9f7168e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7d9aea41d9f7168e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4217647cd227a7ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4217647CD227A7EE,
        GROUP_NAME,
        "count_javascript_n_t_d_e_4217647cd227a7ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4217647cd227a7ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4217647cd227a7ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4217647cd227a7ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4217647cd227a7ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4217647cd227a7ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4217647cd227a7ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4217647cd227a7ee)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4217647cd227a7ee)]
    #[bench::space_run(args = (8usize), setup = setup_native_4217647cd227a7ee)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4217647cd227a7ee)]
    #[bench::alternating(args = (10usize), setup = setup_native_4217647cd227a7ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4217647cd227a7ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4217647cd227a7ee)]
    fn native_4217647cd227a7ee(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4217647cd227a7ee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4217647cd227a7ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4217647CD227A7EE,
        GROUP_NAME,
        "count_rust_n_t_d_e_4217647cd227a7ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4217647cd227a7ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4217647cd227a7ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4217647cd227a7ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4217647cd227a7ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4217647cd227a7ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4217647cd227a7ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4217647cd227a7ee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4217647cd227a7ee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4217647cd227a7ee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4217647cd227a7ee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4217647cd227a7ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4217647cd227a7ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4217647cd227a7ee)]
    fn rust_4217647cd227a7ee(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4217647cd227a7ee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4217647cd227a7ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4217647CD227A7EE,
        GROUP_NAME,
        "count_rust_n_t_d_e_4217647cd227a7ee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4217647cd227a7ee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4217647cd227a7ee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4217647cd227a7ee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4217647cd227a7ee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4217647cd227a7ee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4217647cd227a7ee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4217647cd227a7ee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4217647cd227a7ee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4217647cd227a7ee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4217647cd227a7ee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4217647cd227a7ee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4217647cd227a7ee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4217647cd227a7ee)]
    fn reference_4217647cd227a7ee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4217647cd227a7ee"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c23a3cede1728ebe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C23A3CEDE1728EBE,
        GROUP_NAME,
        "count_javascript_s_w_c23a3cede1728ebe"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c23a3cede1728ebe)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c23a3cede1728ebe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c23a3cede1728ebe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c23a3cede1728ebe)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c23a3cede1728ebe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c23a3cede1728ebe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c23a3cede1728ebe)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c23a3cede1728ebe)]
    #[bench::space_run(args = (8usize), setup = setup_native_c23a3cede1728ebe)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c23a3cede1728ebe)]
    #[bench::alternating(args = (10usize), setup = setup_native_c23a3cede1728ebe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c23a3cede1728ebe)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c23a3cede1728ebe)]
    fn native_c23a3cede1728ebe(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c23a3cede1728ebe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c23a3cede1728ebe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C23A3CEDE1728EBE, GROUP_NAME, "count_rust_s_w_c23a3cede1728ebe")]
    #[bench::empty(args = (0usize), setup = setup_rust_c23a3cede1728ebe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c23a3cede1728ebe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c23a3cede1728ebe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c23a3cede1728ebe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c23a3cede1728ebe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c23a3cede1728ebe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c23a3cede1728ebe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c23a3cede1728ebe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c23a3cede1728ebe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c23a3cede1728ebe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c23a3cede1728ebe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c23a3cede1728ebe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c23a3cede1728ebe)]
    fn rust_c23a3cede1728ebe(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c23a3cede1728ebe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c23a3cede1728ebe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C23A3CEDE1728EBE,
        GROUP_NAME,
        "count_rust_s_w_c23a3cede1728ebe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c23a3cede1728ebe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c23a3cede1728ebe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c23a3cede1728ebe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c23a3cede1728ebe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c23a3cede1728ebe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c23a3cede1728ebe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c23a3cede1728ebe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c23a3cede1728ebe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c23a3cede1728ebe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c23a3cede1728ebe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c23a3cede1728ebe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c23a3cede1728ebe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c23a3cede1728ebe)]
    fn reference_c23a3cede1728ebe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c23a3cede1728ebe"
        );
        std::hint::black_box(result)
    }
    fn setup_native_046a7c6654f320bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_046A7C6654F320BB,
        GROUP_NAME,
        "count_javascript_webview_devtools_remote_046a7c6654f320bb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_046a7c6654f320bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_046a7c6654f320bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_046a7c6654f320bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_046a7c6654f320bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_046a7c6654f320bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_046a7c6654f320bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_046a7c6654f320bb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_046a7c6654f320bb)]
    #[bench::space_run(args = (8usize), setup = setup_native_046a7c6654f320bb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_046a7c6654f320bb)]
    #[bench::alternating(args = (10usize), setup = setup_native_046a7c6654f320bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_046a7c6654f320bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_046a7c6654f320bb)]
    fn native_046a7c6654f320bb(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_046a7c6654f320bb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_046a7c6654f320bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_046A7C6654F320BB,
        GROUP_NAME,
        "count_rust_webview_devtools_remote_046a7c6654f320bb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_046a7c6654f320bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_046a7c6654f320bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_046a7c6654f320bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_046a7c6654f320bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_046a7c6654f320bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_046a7c6654f320bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_046a7c6654f320bb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_046a7c6654f320bb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_046a7c6654f320bb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_046a7c6654f320bb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_046a7c6654f320bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_046a7c6654f320bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_046a7c6654f320bb)]
    fn rust_046a7c6654f320bb(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_046a7c6654f320bb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_046a7c6654f320bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_046A7C6654F320BB,
        GROUP_NAME,
        "count_rust_webview_devtools_remote_046a7c6654f320bb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_046a7c6654f320bb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_046a7c6654f320bb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_046a7c6654f320bb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_046a7c6654f320bb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_046a7c6654f320bb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_046a7c6654f320bb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_046a7c6654f320bb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_046a7c6654f320bb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_046a7c6654f320bb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_046a7c6654f320bb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_046a7c6654f320bb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_046a7c6654f320bb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_046a7c6654f320bb)]
    fn reference_046a7c6654f320bb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_046a7c6654f320bb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_66fa45633f06392f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_66FA45633F06392F,
        GROUP_NAME,
        "count_javascript_s_at_66fa45633f06392f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_66fa45633f06392f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_66fa45633f06392f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_66fa45633f06392f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_66fa45633f06392f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_66fa45633f06392f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_66fa45633f06392f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_66fa45633f06392f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_66fa45633f06392f)]
    #[bench::space_run(args = (8usize), setup = setup_native_66fa45633f06392f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_66fa45633f06392f)]
    #[bench::alternating(args = (10usize), setup = setup_native_66fa45633f06392f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_66fa45633f06392f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_66fa45633f06392f)]
    fn native_66fa45633f06392f(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_66fa45633f06392f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_66fa45633f06392f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_66FA45633F06392F, GROUP_NAME, "count_rust_s_at_66fa45633f06392f")]
    #[bench::empty(args = (0usize), setup = setup_rust_66fa45633f06392f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_66fa45633f06392f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_66fa45633f06392f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_66fa45633f06392f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_66fa45633f06392f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_66fa45633f06392f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_66fa45633f06392f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_66fa45633f06392f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_66fa45633f06392f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_66fa45633f06392f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_66fa45633f06392f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_66fa45633f06392f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_66fa45633f06392f)]
    fn rust_66fa45633f06392f(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_66fa45633f06392f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_66fa45633f06392f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_66FA45633F06392F,
        GROUP_NAME,
        "count_rust_s_at_66fa45633f06392f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_66fa45633f06392f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_66fa45633f06392f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_66fa45633f06392f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_66fa45633f06392f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_66fa45633f06392f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_66fa45633f06392f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_66fa45633f06392f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_66fa45633f06392f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_66fa45633f06392f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_66fa45633f06392f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_66fa45633f06392f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_66fa45633f06392f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_66fa45633f06392f)]
    fn reference_66fa45633f06392f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_66fa45633f06392f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_63b0120c6a1c2e6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_63B0120C6A1C2E6C,
        GROUP_NAME,
        "count_javascript_d_63b0120c6a1c2e6c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_63b0120c6a1c2e6c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_63b0120c6a1c2e6c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_63b0120c6a1c2e6c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_63b0120c6a1c2e6c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_63b0120c6a1c2e6c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_63b0120c6a1c2e6c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_63b0120c6a1c2e6c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_63b0120c6a1c2e6c)]
    #[bench::space_run(args = (8usize), setup = setup_native_63b0120c6a1c2e6c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_63b0120c6a1c2e6c)]
    #[bench::alternating(args = (10usize), setup = setup_native_63b0120c6a1c2e6c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_63b0120c6a1c2e6c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_63b0120c6a1c2e6c)]
    fn native_63b0120c6a1c2e6c(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_63b0120c6a1c2e6c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_63b0120c6a1c2e6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_63B0120C6A1C2E6C, GROUP_NAME, "count_rust_d_63b0120c6a1c2e6c")]
    #[bench::empty(args = (0usize), setup = setup_rust_63b0120c6a1c2e6c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_63b0120c6a1c2e6c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_63b0120c6a1c2e6c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_63b0120c6a1c2e6c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_63b0120c6a1c2e6c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_63b0120c6a1c2e6c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_63b0120c6a1c2e6c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_63b0120c6a1c2e6c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_63b0120c6a1c2e6c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_63b0120c6a1c2e6c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_63b0120c6a1c2e6c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_63b0120c6a1c2e6c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_63b0120c6a1c2e6c)]
    fn rust_63b0120c6a1c2e6c(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_63b0120c6a1c2e6c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_63b0120c6a1c2e6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_63B0120C6A1C2E6C,
        GROUP_NAME,
        "count_rust_d_63b0120c6a1c2e6c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_63b0120c6a1c2e6c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_63b0120c6a1c2e6c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_63b0120c6a1c2e6c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_63b0120c6a1c2e6c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_63b0120c6a1c2e6c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_63b0120c6a1c2e6c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_63b0120c6a1c2e6c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_63b0120c6a1c2e6c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_63b0120c6a1c2e6c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_63b0120c6a1c2e6c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_63b0120c6a1c2e6c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_63b0120c6a1c2e6c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_63b0120c6a1c2e6c)]
    fn reference_63b0120c6a1c2e6c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_63b0120c6a1c2e6c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a81386e3e3fe2c8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A81386E3E3FE2C8E,
        GROUP_NAME,
        "count_javascript_s_class_a81386e3e3fe2c8e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a81386e3e3fe2c8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a81386e3e3fe2c8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a81386e3e3fe2c8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a81386e3e3fe2c8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a81386e3e3fe2c8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a81386e3e3fe2c8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a81386e3e3fe2c8e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a81386e3e3fe2c8e)]
    #[bench::space_run(args = (8usize), setup = setup_native_a81386e3e3fe2c8e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a81386e3e3fe2c8e)]
    #[bench::alternating(args = (10usize), setup = setup_native_a81386e3e3fe2c8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a81386e3e3fe2c8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a81386e3e3fe2c8e)]
    fn native_a81386e3e3fe2c8e(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a81386e3e3fe2c8e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a81386e3e3fe2c8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A81386E3E3FE2C8E,
        GROUP_NAME,
        "count_rust_s_class_a81386e3e3fe2c8e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a81386e3e3fe2c8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a81386e3e3fe2c8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a81386e3e3fe2c8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a81386e3e3fe2c8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a81386e3e3fe2c8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a81386e3e3fe2c8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a81386e3e3fe2c8e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a81386e3e3fe2c8e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a81386e3e3fe2c8e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a81386e3e3fe2c8e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a81386e3e3fe2c8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a81386e3e3fe2c8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a81386e3e3fe2c8e)]
    fn rust_a81386e3e3fe2c8e(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a81386e3e3fe2c8e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a81386e3e3fe2c8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A81386E3E3FE2C8E,
        GROUP_NAME,
        "count_rust_s_class_a81386e3e3fe2c8e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a81386e3e3fe2c8e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a81386e3e3fe2c8e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a81386e3e3fe2c8e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a81386e3e3fe2c8e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a81386e3e3fe2c8e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a81386e3e3fe2c8e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a81386e3e3fe2c8e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a81386e3e3fe2c8e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a81386e3e3fe2c8e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a81386e3e3fe2c8e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a81386e3e3fe2c8e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a81386e3e3fe2c8e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a81386e3e3fe2c8e)]
    fn reference_a81386e3e3fe2c8e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a81386e3e3fe2c8e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eb552b4b7b46b4f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EB552B4B7B46B4F3,
        GROUP_NAME,
        "count_javascript_s_n_eb552b4b7b46b4f3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eb552b4b7b46b4f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eb552b4b7b46b4f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eb552b4b7b46b4f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eb552b4b7b46b4f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eb552b4b7b46b4f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eb552b4b7b46b4f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eb552b4b7b46b4f3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eb552b4b7b46b4f3)]
    #[bench::space_run(args = (8usize), setup = setup_native_eb552b4b7b46b4f3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eb552b4b7b46b4f3)]
    #[bench::alternating(args = (10usize), setup = setup_native_eb552b4b7b46b4f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eb552b4b7b46b4f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eb552b4b7b46b4f3)]
    fn native_eb552b4b7b46b4f3(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eb552b4b7b46b4f3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eb552b4b7b46b4f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EB552B4B7B46B4F3, GROUP_NAME, "count_rust_s_n_eb552b4b7b46b4f3")]
    #[bench::empty(args = (0usize), setup = setup_rust_eb552b4b7b46b4f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eb552b4b7b46b4f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eb552b4b7b46b4f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eb552b4b7b46b4f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eb552b4b7b46b4f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eb552b4b7b46b4f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eb552b4b7b46b4f3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eb552b4b7b46b4f3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eb552b4b7b46b4f3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eb552b4b7b46b4f3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eb552b4b7b46b4f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eb552b4b7b46b4f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eb552b4b7b46b4f3)]
    fn rust_eb552b4b7b46b4f3(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eb552b4b7b46b4f3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eb552b4b7b46b4f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EB552B4B7B46B4F3,
        GROUP_NAME,
        "count_rust_s_n_eb552b4b7b46b4f3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eb552b4b7b46b4f3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eb552b4b7b46b4f3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eb552b4b7b46b4f3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eb552b4b7b46b4f3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eb552b4b7b46b4f3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eb552b4b7b46b4f3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eb552b4b7b46b4f3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eb552b4b7b46b4f3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eb552b4b7b46b4f3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eb552b4b7b46b4f3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eb552b4b7b46b4f3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eb552b4b7b46b4f3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eb552b4b7b46b4f3)]
    fn reference_eb552b4b7b46b4f3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eb552b4b7b46b4f3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_77aa884e59f1efeb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_77AA884E59F1EFEB,
        GROUP_NAME,
        "count_javascript_pattern_77aa884e59f1efeb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_77aa884e59f1efeb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_77aa884e59f1efeb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_77aa884e59f1efeb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_77aa884e59f1efeb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_77aa884e59f1efeb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_77aa884e59f1efeb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_77aa884e59f1efeb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_77aa884e59f1efeb)]
    #[bench::space_run(args = (8usize), setup = setup_native_77aa884e59f1efeb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_77aa884e59f1efeb)]
    #[bench::alternating(args = (10usize), setup = setup_native_77aa884e59f1efeb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_77aa884e59f1efeb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_77aa884e59f1efeb)]
    fn native_77aa884e59f1efeb(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_77aa884e59f1efeb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_77aa884e59f1efeb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_77AA884E59F1EFEB,
        GROUP_NAME,
        "count_rust_pattern_77aa884e59f1efeb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_77aa884e59f1efeb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_77aa884e59f1efeb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_77aa884e59f1efeb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_77aa884e59f1efeb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_77aa884e59f1efeb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_77aa884e59f1efeb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_77aa884e59f1efeb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_77aa884e59f1efeb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_77aa884e59f1efeb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_77aa884e59f1efeb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_77aa884e59f1efeb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_77aa884e59f1efeb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_77aa884e59f1efeb)]
    fn rust_77aa884e59f1efeb(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_77aa884e59f1efeb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_77aa884e59f1efeb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_77AA884E59F1EFEB,
        GROUP_NAME,
        "count_rust_pattern_77aa884e59f1efeb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_77aa884e59f1efeb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_77aa884e59f1efeb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_77aa884e59f1efeb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_77aa884e59f1efeb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_77aa884e59f1efeb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_77aa884e59f1efeb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_77aa884e59f1efeb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_77aa884e59f1efeb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_77aa884e59f1efeb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_77aa884e59f1efeb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_77aa884e59f1efeb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_77aa884e59f1efeb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_77aa884e59f1efeb)]
    fn reference_77aa884e59f1efeb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_77aa884e59f1efeb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_92c2896241cab8c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_92C2896241CAB8C5,
        GROUP_NAME,
        "count_javascript_s_as_s_92c2896241cab8c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_92c2896241cab8c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_92c2896241cab8c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_92c2896241cab8c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_92c2896241cab8c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_92c2896241cab8c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_92c2896241cab8c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_92c2896241cab8c5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_92c2896241cab8c5)]
    #[bench::space_run(args = (8usize), setup = setup_native_92c2896241cab8c5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_92c2896241cab8c5)]
    #[bench::alternating(args = (10usize), setup = setup_native_92c2896241cab8c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_92c2896241cab8c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_92c2896241cab8c5)]
    fn native_92c2896241cab8c5(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_92c2896241cab8c5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_92c2896241cab8c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_92C2896241CAB8C5,
        GROUP_NAME,
        "count_rust_s_as_s_92c2896241cab8c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_92c2896241cab8c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_92c2896241cab8c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_92c2896241cab8c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_92c2896241cab8c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_92c2896241cab8c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_92c2896241cab8c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_92c2896241cab8c5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_92c2896241cab8c5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_92c2896241cab8c5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_92c2896241cab8c5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_92c2896241cab8c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_92c2896241cab8c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_92c2896241cab8c5)]
    fn rust_92c2896241cab8c5(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_92c2896241cab8c5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_92c2896241cab8c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_92C2896241CAB8C5,
        GROUP_NAME,
        "count_rust_s_as_s_92c2896241cab8c5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_92c2896241cab8c5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_92c2896241cab8c5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_92c2896241cab8c5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_92c2896241cab8c5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_92c2896241cab8c5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_92c2896241cab8c5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_92c2896241cab8c5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_92c2896241cab8c5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_92c2896241cab8c5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_92c2896241cab8c5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_92c2896241cab8c5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_92c2896241cab8c5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_92c2896241cab8c5)]
    fn reference_92c2896241cab8c5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_92c2896241cab8c5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_93622d84f7817096(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_93622D84F7817096,
        GROUP_NAME,
        "count_javascript_s_s_93622d84f7817096"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_93622d84f7817096)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_93622d84f7817096)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_93622d84f7817096)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_93622d84f7817096)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_93622d84f7817096)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_93622d84f7817096)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_93622d84f7817096)]
    #[bench::zero_run(args = (7usize), setup = setup_native_93622d84f7817096)]
    #[bench::space_run(args = (8usize), setup = setup_native_93622d84f7817096)]
    #[bench::newline_run(args = (9usize), setup = setup_native_93622d84f7817096)]
    #[bench::alternating(args = (10usize), setup = setup_native_93622d84f7817096)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_93622d84f7817096)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_93622d84f7817096)]
    fn native_93622d84f7817096(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_93622d84f7817096"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_93622d84f7817096(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_93622D84F7817096, GROUP_NAME, "count_rust_s_s_93622d84f7817096")]
    #[bench::empty(args = (0usize), setup = setup_rust_93622d84f7817096)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_93622d84f7817096)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_93622d84f7817096)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_93622d84f7817096)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_93622d84f7817096)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_93622d84f7817096)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_93622d84f7817096)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_93622d84f7817096)]
    #[bench::space_run(args = (8usize), setup = setup_rust_93622d84f7817096)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_93622d84f7817096)]
    #[bench::alternating(args = (10usize), setup = setup_rust_93622d84f7817096)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_93622d84f7817096)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_93622d84f7817096)]
    fn rust_93622d84f7817096(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_93622d84f7817096"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_93622d84f7817096(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_93622D84F7817096,
        GROUP_NAME,
        "count_rust_s_s_93622d84f7817096"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_93622d84f7817096)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_93622d84f7817096)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_93622d84f7817096)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_93622d84f7817096)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_93622d84f7817096)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_93622d84f7817096)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_93622d84f7817096)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_93622d84f7817096)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_93622d84f7817096)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_93622d84f7817096)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_93622d84f7817096)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_93622d84f7817096)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_93622d84f7817096)]
    fn reference_93622d84f7817096(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_93622d84f7817096"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b5146b54fd52d506(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B5146B54FD52D506,
        GROUP_NAME,
        "count_javascript_w_w_b5146b54fd52d506"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b5146b54fd52d506)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b5146b54fd52d506)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b5146b54fd52d506)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b5146b54fd52d506)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b5146b54fd52d506)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b5146b54fd52d506)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b5146b54fd52d506)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b5146b54fd52d506)]
    #[bench::space_run(args = (8usize), setup = setup_native_b5146b54fd52d506)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b5146b54fd52d506)]
    #[bench::alternating(args = (10usize), setup = setup_native_b5146b54fd52d506)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b5146b54fd52d506)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b5146b54fd52d506)]
    fn native_b5146b54fd52d506(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b5146b54fd52d506"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b5146b54fd52d506(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B5146B54FD52D506, GROUP_NAME, "count_rust_w_w_b5146b54fd52d506")]
    #[bench::empty(args = (0usize), setup = setup_rust_b5146b54fd52d506)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b5146b54fd52d506)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b5146b54fd52d506)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b5146b54fd52d506)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b5146b54fd52d506)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b5146b54fd52d506)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b5146b54fd52d506)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b5146b54fd52d506)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b5146b54fd52d506)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b5146b54fd52d506)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b5146b54fd52d506)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b5146b54fd52d506)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b5146b54fd52d506)]
    fn rust_b5146b54fd52d506(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b5146b54fd52d506"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b5146b54fd52d506(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B5146B54FD52D506,
        GROUP_NAME,
        "count_rust_w_w_b5146b54fd52d506"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b5146b54fd52d506)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b5146b54fd52d506)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b5146b54fd52d506)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b5146b54fd52d506)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b5146b54fd52d506)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b5146b54fd52d506)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b5146b54fd52d506)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b5146b54fd52d506)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b5146b54fd52d506)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b5146b54fd52d506)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b5146b54fd52d506)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b5146b54fd52d506)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b5146b54fd52d506)]
    fn reference_b5146b54fd52d506(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b5146b54fd52d506"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d59218ca6cd896ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D59218CA6CD896CA,
        GROUP_NAME,
        "count_javascript_s_or_s_d59218ca6cd896ca"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d59218ca6cd896ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d59218ca6cd896ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d59218ca6cd896ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d59218ca6cd896ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d59218ca6cd896ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d59218ca6cd896ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d59218ca6cd896ca)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d59218ca6cd896ca)]
    #[bench::space_run(args = (8usize), setup = setup_native_d59218ca6cd896ca)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d59218ca6cd896ca)]
    #[bench::alternating(args = (10usize), setup = setup_native_d59218ca6cd896ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d59218ca6cd896ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d59218ca6cd896ca)]
    fn native_d59218ca6cd896ca(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d59218ca6cd896ca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d59218ca6cd896ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D59218CA6CD896CA,
        GROUP_NAME,
        "count_rust_s_or_s_d59218ca6cd896ca"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d59218ca6cd896ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d59218ca6cd896ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d59218ca6cd896ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d59218ca6cd896ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d59218ca6cd896ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d59218ca6cd896ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d59218ca6cd896ca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d59218ca6cd896ca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d59218ca6cd896ca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d59218ca6cd896ca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d59218ca6cd896ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d59218ca6cd896ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d59218ca6cd896ca)]
    fn rust_d59218ca6cd896ca(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d59218ca6cd896ca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d59218ca6cd896ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D59218CA6CD896CA,
        GROUP_NAME,
        "count_rust_s_or_s_d59218ca6cd896ca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d59218ca6cd896ca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d59218ca6cd896ca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d59218ca6cd896ca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d59218ca6cd896ca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d59218ca6cd896ca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d59218ca6cd896ca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d59218ca6cd896ca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d59218ca6cd896ca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d59218ca6cd896ca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d59218ca6cd896ca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d59218ca6cd896ca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d59218ca6cd896ca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d59218ca6cd896ca)]
    fn reference_d59218ca6cd896ca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d59218ca6cd896ca"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7744fa3e956a42a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7744FA3E956A42A4,
        GROUP_NAME,
        "count_javascript_pattern_7744fa3e956a42a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7744fa3e956a42a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7744fa3e956a42a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7744fa3e956a42a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7744fa3e956a42a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7744fa3e956a42a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7744fa3e956a42a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7744fa3e956a42a4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7744fa3e956a42a4)]
    #[bench::space_run(args = (8usize), setup = setup_native_7744fa3e956a42a4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7744fa3e956a42a4)]
    #[bench::alternating(args = (10usize), setup = setup_native_7744fa3e956a42a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7744fa3e956a42a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7744fa3e956a42a4)]
    fn native_7744fa3e956a42a4(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7744fa3e956a42a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7744fa3e956a42a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7744FA3E956A42A4,
        GROUP_NAME,
        "count_rust_pattern_7744fa3e956a42a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7744fa3e956a42a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7744fa3e956a42a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7744fa3e956a42a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7744fa3e956a42a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7744fa3e956a42a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7744fa3e956a42a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7744fa3e956a42a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7744fa3e956a42a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7744fa3e956a42a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7744fa3e956a42a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7744fa3e956a42a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7744fa3e956a42a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7744fa3e956a42a4)]
    fn rust_7744fa3e956a42a4(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7744fa3e956a42a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7744fa3e956a42a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7744FA3E956A42A4,
        GROUP_NAME,
        "count_rust_pattern_7744fa3e956a42a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7744fa3e956a42a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7744fa3e956a42a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7744fa3e956a42a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7744fa3e956a42a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7744fa3e956a42a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7744fa3e956a42a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7744fa3e956a42a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7744fa3e956a42a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7744fa3e956a42a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7744fa3e956a42a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7744fa3e956a42a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7744fa3e956a42a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7744fa3e956a42a4)]
    fn reference_7744fa3e956a42a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7744fa3e956a42a4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eec68818c399838c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EEC68818C399838C,
        GROUP_NAME,
        "count_javascript_d_d_eec68818c399838c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eec68818c399838c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eec68818c399838c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eec68818c399838c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eec68818c399838c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eec68818c399838c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eec68818c399838c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eec68818c399838c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eec68818c399838c)]
    #[bench::space_run(args = (8usize), setup = setup_native_eec68818c399838c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eec68818c399838c)]
    #[bench::alternating(args = (10usize), setup = setup_native_eec68818c399838c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eec68818c399838c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eec68818c399838c)]
    fn native_eec68818c399838c(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eec68818c399838c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eec68818c399838c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EEC68818C399838C, GROUP_NAME, "count_rust_d_d_eec68818c399838c")]
    #[bench::empty(args = (0usize), setup = setup_rust_eec68818c399838c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eec68818c399838c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eec68818c399838c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eec68818c399838c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eec68818c399838c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eec68818c399838c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eec68818c399838c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eec68818c399838c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eec68818c399838c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eec68818c399838c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eec68818c399838c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eec68818c399838c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eec68818c399838c)]
    fn rust_eec68818c399838c(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eec68818c399838c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eec68818c399838c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EEC68818C399838C,
        GROUP_NAME,
        "count_rust_d_d_eec68818c399838c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eec68818c399838c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eec68818c399838c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eec68818c399838c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eec68818c399838c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eec68818c399838c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eec68818c399838c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eec68818c399838c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eec68818c399838c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eec68818c399838c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eec68818c399838c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eec68818c399838c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eec68818c399838c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eec68818c399838c)]
    fn reference_eec68818c399838c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eec68818c399838c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3dce78d5a21ff56b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3DCE78D5A21FF56B,
        GROUP_NAME,
        "count_javascript_d_d_d_d_3dce78d5a21ff56b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3dce78d5a21ff56b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3dce78d5a21ff56b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3dce78d5a21ff56b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3dce78d5a21ff56b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3dce78d5a21ff56b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3dce78d5a21ff56b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3dce78d5a21ff56b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3dce78d5a21ff56b)]
    #[bench::space_run(args = (8usize), setup = setup_native_3dce78d5a21ff56b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3dce78d5a21ff56b)]
    #[bench::alternating(args = (10usize), setup = setup_native_3dce78d5a21ff56b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3dce78d5a21ff56b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3dce78d5a21ff56b)]
    fn native_3dce78d5a21ff56b(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3dce78d5a21ff56b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3dce78d5a21ff56b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3DCE78D5A21FF56B,
        GROUP_NAME,
        "count_rust_d_d_d_d_3dce78d5a21ff56b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3dce78d5a21ff56b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3dce78d5a21ff56b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3dce78d5a21ff56b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3dce78d5a21ff56b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3dce78d5a21ff56b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3dce78d5a21ff56b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3dce78d5a21ff56b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3dce78d5a21ff56b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3dce78d5a21ff56b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3dce78d5a21ff56b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3dce78d5a21ff56b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3dce78d5a21ff56b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3dce78d5a21ff56b)]
    fn rust_3dce78d5a21ff56b(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3dce78d5a21ff56b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3dce78d5a21ff56b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3DCE78D5A21FF56B,
        GROUP_NAME,
        "count_rust_d_d_d_d_3dce78d5a21ff56b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3dce78d5a21ff56b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3dce78d5a21ff56b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3dce78d5a21ff56b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3dce78d5a21ff56b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3dce78d5a21ff56b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3dce78d5a21ff56b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3dce78d5a21ff56b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3dce78d5a21ff56b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3dce78d5a21ff56b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3dce78d5a21ff56b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3dce78d5a21ff56b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3dce78d5a21ff56b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3dce78d5a21ff56b)]
    fn reference_3dce78d5a21ff56b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3dce78d5a21ff56b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6131a480c2959a25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6131A480C2959A25,
        GROUP_NAME,
        "count_javascript_webview_devtools_remote_d_6131a480c2959a25"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6131a480c2959a25)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6131a480c2959a25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6131a480c2959a25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6131a480c2959a25)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6131a480c2959a25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6131a480c2959a25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6131a480c2959a25)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6131a480c2959a25)]
    #[bench::space_run(args = (8usize), setup = setup_native_6131a480c2959a25)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6131a480c2959a25)]
    #[bench::alternating(args = (10usize), setup = setup_native_6131a480c2959a25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6131a480c2959a25)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6131a480c2959a25)]
    fn native_6131a480c2959a25(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6131a480c2959a25"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6131a480c2959a25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6131A480C2959A25,
        GROUP_NAME,
        "count_rust_webview_devtools_remote_d_6131a480c2959a25"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6131a480c2959a25)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6131a480c2959a25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6131a480c2959a25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6131a480c2959a25)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6131a480c2959a25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6131a480c2959a25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6131a480c2959a25)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6131a480c2959a25)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6131a480c2959a25)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6131a480c2959a25)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6131a480c2959a25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6131a480c2959a25)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6131a480c2959a25)]
    fn rust_6131a480c2959a25(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6131a480c2959a25"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6131a480c2959a25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6131A480C2959A25,
        GROUP_NAME,
        "count_rust_webview_devtools_remote_d_6131a480c2959a25"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6131a480c2959a25)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6131a480c2959a25)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6131a480c2959a25)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6131a480c2959a25)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6131a480c2959a25)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6131a480c2959a25)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6131a480c2959a25)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6131a480c2959a25)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6131a480c2959a25)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6131a480c2959a25)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6131a480c2959a25)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6131a480c2959a25)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6131a480c2959a25)]
    fn reference_6131a480c2959a25(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6131a480c2959a25"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5ed59dd7c841d88b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5ED59DD7C841D88B,
        GROUP_NAME,
        "count_javascript_a_z_5ed59dd7c841d88b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5ed59dd7c841d88b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5ed59dd7c841d88b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5ed59dd7c841d88b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5ed59dd7c841d88b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5ed59dd7c841d88b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5ed59dd7c841d88b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5ed59dd7c841d88b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5ed59dd7c841d88b)]
    #[bench::space_run(args = (8usize), setup = setup_native_5ed59dd7c841d88b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5ed59dd7c841d88b)]
    #[bench::alternating(args = (10usize), setup = setup_native_5ed59dd7c841d88b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5ed59dd7c841d88b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5ed59dd7c841d88b)]
    fn native_5ed59dd7c841d88b(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5ed59dd7c841d88b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5ed59dd7c841d88b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5ED59DD7C841D88B, GROUP_NAME, "count_rust_a_z_5ed59dd7c841d88b")]
    #[bench::empty(args = (0usize), setup = setup_rust_5ed59dd7c841d88b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5ed59dd7c841d88b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5ed59dd7c841d88b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5ed59dd7c841d88b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5ed59dd7c841d88b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5ed59dd7c841d88b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5ed59dd7c841d88b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5ed59dd7c841d88b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5ed59dd7c841d88b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5ed59dd7c841d88b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5ed59dd7c841d88b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5ed59dd7c841d88b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5ed59dd7c841d88b)]
    fn rust_5ed59dd7c841d88b(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5ed59dd7c841d88b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ed59dd7c841d88b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5ED59DD7C841D88B,
        GROUP_NAME,
        "count_rust_a_z_5ed59dd7c841d88b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ed59dd7c841d88b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ed59dd7c841d88b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ed59dd7c841d88b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ed59dd7c841d88b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ed59dd7c841d88b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ed59dd7c841d88b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ed59dd7c841d88b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ed59dd7c841d88b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ed59dd7c841d88b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ed59dd7c841d88b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ed59dd7c841d88b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ed59dd7c841d88b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ed59dd7c841d88b)]
    fn reference_5ed59dd7c841d88b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ed59dd7c841d88b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3ae152641b72ec75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3AE152641B72EC75,
        GROUP_NAME,
        "count_javascript_w_3ae152641b72ec75"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3ae152641b72ec75)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3ae152641b72ec75)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3ae152641b72ec75)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3ae152641b72ec75)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3ae152641b72ec75)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3ae152641b72ec75)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3ae152641b72ec75)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3ae152641b72ec75)]
    #[bench::space_run(args = (8usize), setup = setup_native_3ae152641b72ec75)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3ae152641b72ec75)]
    #[bench::alternating(args = (10usize), setup = setup_native_3ae152641b72ec75)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3ae152641b72ec75)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3ae152641b72ec75)]
    fn native_3ae152641b72ec75(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3ae152641b72ec75"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3ae152641b72ec75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3AE152641B72EC75, GROUP_NAME, "count_rust_w_3ae152641b72ec75")]
    #[bench::empty(args = (0usize), setup = setup_rust_3ae152641b72ec75)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3ae152641b72ec75)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3ae152641b72ec75)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3ae152641b72ec75)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3ae152641b72ec75)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3ae152641b72ec75)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3ae152641b72ec75)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3ae152641b72ec75)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3ae152641b72ec75)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3ae152641b72ec75)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3ae152641b72ec75)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3ae152641b72ec75)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3ae152641b72ec75)]
    fn rust_3ae152641b72ec75(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3ae152641b72ec75"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3ae152641b72ec75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3AE152641B72EC75,
        GROUP_NAME,
        "count_rust_w_3ae152641b72ec75"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3ae152641b72ec75)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3ae152641b72ec75)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3ae152641b72ec75)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3ae152641b72ec75)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3ae152641b72ec75)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3ae152641b72ec75)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3ae152641b72ec75)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3ae152641b72ec75)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3ae152641b72ec75)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3ae152641b72ec75)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3ae152641b72ec75)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3ae152641b72ec75)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3ae152641b72ec75)]
    fn reference_3ae152641b72ec75(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3ae152641b72ec75"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c2ce1b9a91b67923(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C2CE1B9A91B67923, GROUP_NAME, "count_rust_2_2_c2ce1b9a91b67923")]
    #[bench::empty(args = (0usize), setup = setup_rust_c2ce1b9a91b67923)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c2ce1b9a91b67923)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c2ce1b9a91b67923)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c2ce1b9a91b67923)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c2ce1b9a91b67923)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c2ce1b9a91b67923)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c2ce1b9a91b67923)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c2ce1b9a91b67923)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c2ce1b9a91b67923)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c2ce1b9a91b67923)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c2ce1b9a91b67923)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c2ce1b9a91b67923)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c2ce1b9a91b67923)]
    fn rust_c2ce1b9a91b67923(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c2ce1b9a91b67923"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c2ce1b9a91b67923(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C2CE1B9A91B67923,
        GROUP_NAME,
        "count_rust_2_2_c2ce1b9a91b67923"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c2ce1b9a91b67923)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c2ce1b9a91b67923)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c2ce1b9a91b67923)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c2ce1b9a91b67923)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c2ce1b9a91b67923)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c2ce1b9a91b67923)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c2ce1b9a91b67923)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c2ce1b9a91b67923)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c2ce1b9a91b67923)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c2ce1b9a91b67923)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c2ce1b9a91b67923)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c2ce1b9a91b67923)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c2ce1b9a91b67923)]
    fn reference_c2ce1b9a91b67923(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c2ce1b9a91b67923"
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
                criterion::BenchmarkId::new(NATIVE_52C4CB5E9465EF4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_52c4cb5e9465ef4f(regime);
                    bencher.iter(|| native_52c4cb5e9465ef4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_52C4CB5E9465EF4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_52c4cb5e9465ef4f(regime);
                    bencher.iter(|| rust_52c4cb5e9465ef4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_52C4CB5E9465EF4F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_52c4cb5e9465ef4f(regime);
                    bencher.iter(|| reference_52c4cb5e9465ef4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DF9238A93BA97AB0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_df9238a93ba97ab0(regime);
                    bencher.iter(|| native_df9238a93ba97ab0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DF9238A93BA97AB0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_df9238a93ba97ab0(regime);
                    bencher.iter(|| rust_df9238a93ba97ab0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF9238A93BA97AB0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df9238a93ba97ab0(regime);
                    bencher.iter(|| reference_df9238a93ba97ab0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_380933E8DED6F00F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_380933e8ded6f00f(regime);
                    bencher.iter(|| native_380933e8ded6f00f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_380933E8DED6F00F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_380933e8ded6f00f(regime);
                    bencher.iter(|| rust_380933e8ded6f00f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_380933E8DED6F00F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_380933e8ded6f00f(regime);
                    bencher.iter(|| reference_380933e8ded6f00f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_571CD3D038336132.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_571cd3d038336132(regime);
                    bencher.iter(|| native_571cd3d038336132(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_571CD3D038336132.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_571cd3d038336132(regime);
                    bencher.iter(|| rust_571cd3d038336132(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_571CD3D038336132.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_571cd3d038336132(regime);
                    bencher.iter(|| reference_571cd3d038336132(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1819878C9EAB88E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1819878c9eab88e2(regime);
                    bencher.iter(|| native_1819878c9eab88e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1819878C9EAB88E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1819878c9eab88e2(regime);
                    bencher.iter(|| rust_1819878c9eab88e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1819878C9EAB88E2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1819878c9eab88e2(regime);
                    bencher.iter(|| reference_1819878c9eab88e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_47F4565061E4DA42.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_47f4565061e4da42(regime);
                    bencher.iter(|| native_47f4565061e4da42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_47F4565061E4DA42.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_47f4565061e4da42(regime);
                    bencher.iter(|| rust_47f4565061e4da42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_47F4565061E4DA42.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_47f4565061e4da42(regime);
                    bencher.iter(|| reference_47f4565061e4da42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_687BA6D7C63A6978.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_687ba6d7c63a6978(regime);
                    bencher.iter(|| rust_687ba6d7c63a6978(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_687BA6D7C63A6978.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_687ba6d7c63a6978(regime);
                    bencher.iter(|| reference_687ba6d7c63a6978(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CB8B2D179565627D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cb8b2d179565627d(regime);
                    bencher.iter(|| rust_cb8b2d179565627d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CB8B2D179565627D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cb8b2d179565627d(regime);
                    bencher.iter(|| reference_cb8b2d179565627d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_971CA7FBFA8FCF3C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_971ca7fbfa8fcf3c(regime);
                    bencher.iter(|| rust_971ca7fbfa8fcf3c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_971CA7FBFA8FCF3C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_971ca7fbfa8fcf3c(regime);
                    bencher.iter(|| reference_971ca7fbfa8fcf3c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A1268CA7CAB77465.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a1268ca7cab77465(regime);
                    bencher.iter(|| native_a1268ca7cab77465(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A1268CA7CAB77465.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a1268ca7cab77465(regime);
                    bencher.iter(|| rust_a1268ca7cab77465(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A1268CA7CAB77465.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a1268ca7cab77465(regime);
                    bencher.iter(|| reference_a1268ca7cab77465(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1076720859D2A9CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1076720859d2a9ce(regime);
                    bencher.iter(|| native_1076720859d2a9ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1076720859D2A9CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1076720859d2a9ce(regime);
                    bencher.iter(|| rust_1076720859d2a9ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1076720859D2A9CE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1076720859d2a9ce(regime);
                    bencher.iter(|| reference_1076720859d2a9ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ABF231166522DB35.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_abf231166522db35(regime);
                    bencher.iter(|| native_abf231166522db35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ABF231166522DB35.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_abf231166522db35(regime);
                    bencher.iter(|| rust_abf231166522db35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ABF231166522DB35.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_abf231166522db35(regime);
                    bencher.iter(|| reference_abf231166522db35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7D9AEA41D9F7168E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7d9aea41d9f7168e(regime);
                    bencher.iter(|| rust_7d9aea41d9f7168e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7D9AEA41D9F7168E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7d9aea41d9f7168e(regime);
                    bencher.iter(|| reference_7d9aea41d9f7168e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4217647CD227A7EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4217647cd227a7ee(regime);
                    bencher.iter(|| native_4217647cd227a7ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4217647CD227A7EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4217647cd227a7ee(regime);
                    bencher.iter(|| rust_4217647cd227a7ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4217647CD227A7EE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4217647cd227a7ee(regime);
                    bencher.iter(|| reference_4217647cd227a7ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C23A3CEDE1728EBE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c23a3cede1728ebe(regime);
                    bencher.iter(|| native_c23a3cede1728ebe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C23A3CEDE1728EBE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c23a3cede1728ebe(regime);
                    bencher.iter(|| rust_c23a3cede1728ebe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C23A3CEDE1728EBE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c23a3cede1728ebe(regime);
                    bencher.iter(|| reference_c23a3cede1728ebe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_046A7C6654F320BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_046a7c6654f320bb(regime);
                    bencher.iter(|| native_046a7c6654f320bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_046A7C6654F320BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_046a7c6654f320bb(regime);
                    bencher.iter(|| rust_046a7c6654f320bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_046A7C6654F320BB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_046a7c6654f320bb(regime);
                    bencher.iter(|| reference_046a7c6654f320bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_66FA45633F06392F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_66fa45633f06392f(regime);
                    bencher.iter(|| native_66fa45633f06392f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_66FA45633F06392F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_66fa45633f06392f(regime);
                    bencher.iter(|| rust_66fa45633f06392f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_66FA45633F06392F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_66fa45633f06392f(regime);
                    bencher.iter(|| reference_66fa45633f06392f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_63B0120C6A1C2E6C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_63b0120c6a1c2e6c(regime);
                    bencher.iter(|| native_63b0120c6a1c2e6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_63B0120C6A1C2E6C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_63b0120c6a1c2e6c(regime);
                    bencher.iter(|| rust_63b0120c6a1c2e6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_63B0120C6A1C2E6C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_63b0120c6a1c2e6c(regime);
                    bencher.iter(|| reference_63b0120c6a1c2e6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A81386E3E3FE2C8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a81386e3e3fe2c8e(regime);
                    bencher.iter(|| native_a81386e3e3fe2c8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A81386E3E3FE2C8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a81386e3e3fe2c8e(regime);
                    bencher.iter(|| rust_a81386e3e3fe2c8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A81386E3E3FE2C8E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a81386e3e3fe2c8e(regime);
                    bencher.iter(|| reference_a81386e3e3fe2c8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EB552B4B7B46B4F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eb552b4b7b46b4f3(regime);
                    bencher.iter(|| native_eb552b4b7b46b4f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EB552B4B7B46B4F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eb552b4b7b46b4f3(regime);
                    bencher.iter(|| rust_eb552b4b7b46b4f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EB552B4B7B46B4F3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eb552b4b7b46b4f3(regime);
                    bencher.iter(|| reference_eb552b4b7b46b4f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_77AA884E59F1EFEB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_77aa884e59f1efeb(regime);
                    bencher.iter(|| native_77aa884e59f1efeb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_77AA884E59F1EFEB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_77aa884e59f1efeb(regime);
                    bencher.iter(|| rust_77aa884e59f1efeb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_77AA884E59F1EFEB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_77aa884e59f1efeb(regime);
                    bencher.iter(|| reference_77aa884e59f1efeb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_92C2896241CAB8C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_92c2896241cab8c5(regime);
                    bencher.iter(|| native_92c2896241cab8c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_92C2896241CAB8C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_92c2896241cab8c5(regime);
                    bencher.iter(|| rust_92c2896241cab8c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_92C2896241CAB8C5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_92c2896241cab8c5(regime);
                    bencher.iter(|| reference_92c2896241cab8c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_93622D84F7817096.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_93622d84f7817096(regime);
                    bencher.iter(|| native_93622d84f7817096(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_93622D84F7817096.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_93622d84f7817096(regime);
                    bencher.iter(|| rust_93622d84f7817096(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_93622D84F7817096.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_93622d84f7817096(regime);
                    bencher.iter(|| reference_93622d84f7817096(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B5146B54FD52D506.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b5146b54fd52d506(regime);
                    bencher.iter(|| native_b5146b54fd52d506(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B5146B54FD52D506.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b5146b54fd52d506(regime);
                    bencher.iter(|| rust_b5146b54fd52d506(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B5146B54FD52D506.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b5146b54fd52d506(regime);
                    bencher.iter(|| reference_b5146b54fd52d506(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D59218CA6CD896CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d59218ca6cd896ca(regime);
                    bencher.iter(|| native_d59218ca6cd896ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D59218CA6CD896CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d59218ca6cd896ca(regime);
                    bencher.iter(|| rust_d59218ca6cd896ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D59218CA6CD896CA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d59218ca6cd896ca(regime);
                    bencher.iter(|| reference_d59218ca6cd896ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7744FA3E956A42A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7744fa3e956a42a4(regime);
                    bencher.iter(|| native_7744fa3e956a42a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7744FA3E956A42A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7744fa3e956a42a4(regime);
                    bencher.iter(|| rust_7744fa3e956a42a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7744FA3E956A42A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7744fa3e956a42a4(regime);
                    bencher.iter(|| reference_7744fa3e956a42a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EEC68818C399838C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eec68818c399838c(regime);
                    bencher.iter(|| native_eec68818c399838c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EEC68818C399838C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eec68818c399838c(regime);
                    bencher.iter(|| rust_eec68818c399838c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EEC68818C399838C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eec68818c399838c(regime);
                    bencher.iter(|| reference_eec68818c399838c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3DCE78D5A21FF56B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3dce78d5a21ff56b(regime);
                    bencher.iter(|| native_3dce78d5a21ff56b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3DCE78D5A21FF56B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3dce78d5a21ff56b(regime);
                    bencher.iter(|| rust_3dce78d5a21ff56b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3DCE78D5A21FF56B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3dce78d5a21ff56b(regime);
                    bencher.iter(|| reference_3dce78d5a21ff56b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6131A480C2959A25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6131a480c2959a25(regime);
                    bencher.iter(|| native_6131a480c2959a25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6131A480C2959A25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6131a480c2959a25(regime);
                    bencher.iter(|| rust_6131a480c2959a25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6131A480C2959A25.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6131a480c2959a25(regime);
                    bencher.iter(|| reference_6131a480c2959a25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5ED59DD7C841D88B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5ed59dd7c841d88b(regime);
                    bencher.iter(|| native_5ed59dd7c841d88b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5ED59DD7C841D88B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5ed59dd7c841d88b(regime);
                    bencher.iter(|| rust_5ed59dd7c841d88b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5ED59DD7C841D88B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ed59dd7c841d88b(regime);
                    bencher.iter(|| reference_5ed59dd7c841d88b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3AE152641B72EC75.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3ae152641b72ec75(regime);
                    bencher.iter(|| native_3ae152641b72ec75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3AE152641B72EC75.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3ae152641b72ec75(regime);
                    bencher.iter(|| rust_3ae152641b72ec75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3AE152641B72EC75.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3ae152641b72ec75(regime);
                    bencher.iter(|| reference_3ae152641b72ec75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C2CE1B9A91B67923.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c2ce1b9a91b67923(regime);
                    bencher.iter(|| rust_c2ce1b9a91b67923(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C2CE1B9A91B67923.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c2ce1b9a91b67923(regime);
                    bencher.iter(|| reference_c2ce1b9a91b67923(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_52C4CB5E9465EF4F , RUST_52C4CB5E9465EF4F , REFERENCE_52C4CB5E9465EF4F , NATIVE_DF9238A93BA97AB0 , RUST_DF9238A93BA97AB0 , REFERENCE_DF9238A93BA97AB0 , NATIVE_380933E8DED6F00F , RUST_380933E8DED6F00F , REFERENCE_380933E8DED6F00F , NATIVE_571CD3D038336132 , RUST_571CD3D038336132 , REFERENCE_571CD3D038336132 , NATIVE_1819878C9EAB88E2 , RUST_1819878C9EAB88E2 , REFERENCE_1819878C9EAB88E2 , NATIVE_47F4565061E4DA42 , RUST_47F4565061E4DA42 , REFERENCE_47F4565061E4DA42 , RUST_687BA6D7C63A6978 , REFERENCE_687BA6D7C63A6978 , RUST_CB8B2D179565627D , REFERENCE_CB8B2D179565627D , RUST_971CA7FBFA8FCF3C , REFERENCE_971CA7FBFA8FCF3C , NATIVE_A1268CA7CAB77465 , RUST_A1268CA7CAB77465 , REFERENCE_A1268CA7CAB77465 , NATIVE_1076720859D2A9CE , RUST_1076720859D2A9CE , REFERENCE_1076720859D2A9CE , NATIVE_ABF231166522DB35 , RUST_ABF231166522DB35 , REFERENCE_ABF231166522DB35 , RUST_7D9AEA41D9F7168E , REFERENCE_7D9AEA41D9F7168E , NATIVE_4217647CD227A7EE , RUST_4217647CD227A7EE , REFERENCE_4217647CD227A7EE , NATIVE_C23A3CEDE1728EBE , RUST_C23A3CEDE1728EBE , REFERENCE_C23A3CEDE1728EBE , NATIVE_046A7C6654F320BB , RUST_046A7C6654F320BB , REFERENCE_046A7C6654F320BB , NATIVE_66FA45633F06392F , RUST_66FA45633F06392F , REFERENCE_66FA45633F06392F , NATIVE_63B0120C6A1C2E6C , RUST_63B0120C6A1C2E6C , REFERENCE_63B0120C6A1C2E6C , NATIVE_A81386E3E3FE2C8E , RUST_A81386E3E3FE2C8E , REFERENCE_A81386E3E3FE2C8E , NATIVE_EB552B4B7B46B4F3 , RUST_EB552B4B7B46B4F3 , REFERENCE_EB552B4B7B46B4F3 , NATIVE_77AA884E59F1EFEB , RUST_77AA884E59F1EFEB , REFERENCE_77AA884E59F1EFEB , NATIVE_92C2896241CAB8C5 , RUST_92C2896241CAB8C5 , REFERENCE_92C2896241CAB8C5 , NATIVE_93622D84F7817096 , RUST_93622D84F7817096 , REFERENCE_93622D84F7817096 , NATIVE_B5146B54FD52D506 , RUST_B5146B54FD52D506 , REFERENCE_B5146B54FD52D506 , NATIVE_D59218CA6CD896CA , RUST_D59218CA6CD896CA , REFERENCE_D59218CA6CD896CA , NATIVE_7744FA3E956A42A4 , RUST_7744FA3E956A42A4 , REFERENCE_7744FA3E956A42A4 , NATIVE_EEC68818C399838C , RUST_EEC68818C399838C , REFERENCE_EEC68818C399838C , NATIVE_3DCE78D5A21FF56B , RUST_3DCE78D5A21FF56B , REFERENCE_3DCE78D5A21FF56B , NATIVE_6131A480C2959A25 , RUST_6131A480C2959A25 , REFERENCE_6131A480C2959A25 , NATIVE_5ED59DD7C841D88B , RUST_5ED59DD7C841D88B , REFERENCE_5ED59DD7C841D88B , NATIVE_3AE152641B72EC75 , RUST_3AE152641B72EC75 , REFERENCE_3AE152641B72EC75 , RUST_C2CE1B9A91B67923 , REFERENCE_C2CE1B9A91B67923] , } , } ,);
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
