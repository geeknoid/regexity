//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_nested_repeat_unicode_000";
regexity::regex!(
    Native0,
    "([^:\\s]*[\\w-]+[/\\\\]build[/\\\\][^:\\s]+:)\\d+(?::\\d+)?",
    dialect = JavaScript
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "([^:\\s]*[\\w-]+[/\\\\]build[/\\\\][^:\\s]+:)\\d+(?::\\d+)?",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(?<text>## (?<currentVersion>\\d+\\.\\d+\\.\\d+(-\\d+)?)[\\S\\s]*?)\\n+## (?<previousVersion>\\d+\\.\\d+\\.\\d+)",
    dialect = JavaScript
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "(?<text>## (?<currentVersion>\\d+\\.\\d+\\.\\d+(-\\d+)?)[\\S\\s]*?)\\n+## (?<previousVersion>\\d+\\.\\d+\\.\\d+)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(\\$\\S+?)(\\s+)?\\.{3}", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(\\$\\S+?)(\\s+)?\\.{3}", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(<script(?:\\s+[a-z_:][-\\w:]*(?:\\s*=\\s*(?:\"[^\"]*\"|'[^']*'|[^\"'<>=\\s]+))?)*\\s*>)(.*?)<\\/script>",
    dialect = JavaScript
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "(<script(?:\\s+[a-z_:][-\\w:]*(?:\\s*=\\s*(?:\"[^\"]*\"|'[^']*'|[^\"'<>=\\s]+))?)*\\s*>)(.*?)<\\/script>",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "([a-z_0-9]+)\\s*:\\s*([a-z_0-9]+(?:<[\\s\\S]+?>)?)",
    dialect = JavaScript
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "([a-z_0-9]+)\\s*:\\s*([a-z_0-9]+(?:<[\\s\\S]+?>)?)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "([^\\s,;=]+)\\s*(?:=\\s*([^,;]+))?",
    dialect = JavaScript
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "([^\\s,;=]+)\\s*(?:=\\s*([^,;]+))?", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "([^/@#:.]+(?:\\.[^/@#:.]+)+|localhost):([^#/0-9]+)",
    dialect = JavaScript
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "([^/@#:.]+(?:\\.[^/@#:.]+)+|localhost):([^#/0-9]+)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\d+(\\.\\d+)?%", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\d+(\\.\\d+)?%", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\w+-\\w+(-\\w+)*", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\w+-\\w+(-\\w+)*", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "[^/]+\\[hash(?::\\d+)?\\]", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "[^/]+\\[hash(?::\\d+)?\\]", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "\\s+at (?: \\w+\\(?)?(.+)\\)?",
    dialect = JavaScript
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\s+at (?: \\w+\\(?)?(.+)\\)?", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "(@[\\w-]+\\/)?([^/]+)", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "(@[\\w-]+\\/)?([^/]+)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "(?:at\\s+(.+?)\\s+\\()?(?:(.+?)@)?([^@\\s()]+):(\\d+):(\\d+)",
    dialect = JavaScript
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "(?:at\\s+(.+?)\\s+\\()?(?:(.+?)@)?([^@\\s()]+):(\\d+):(\\d+)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "[+-]?\\d*\\.?\\d+(?:[eE][+-]?\\d+)?",
    dialect = JavaScript
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "[+-]?\\d*\\.?\\d+(?:[eE][+-]?\\d+)?",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\W?\\[hash(?::\\d+)?\\]", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\W?\\[hash(?::\\d+)?\\]", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "iPhone OS (\\d+(_\\d+)?)", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "iPhone OS (\\d+(_\\d+)?)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "iPad; CPU OS (\\d+(_\\d+)?)",
    dialect = JavaScript
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "iPad; CPU OS (\\d+(_\\d+)?)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "Mac OS X (\\d+(_\\d+)?(_\\d+)?)",
    dialect = JavaScript
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "Mac OS X (\\d+(_\\d+)?(_\\d+)?)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "Android (\\d+(\\.\\d+)?(\\.\\d+)?)",
    dialect = JavaScript
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "Android (\\d+(\\.\\d+)?(\\.\\d+)?)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "\\$\\{([^\\\\}]*(?:\\\\.[^\\\\}]*)*)\\}",
    dialect = JavaScript
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "\\$\\{([^\\\\}]*(?:\\\\.[^\\\\}]*)*)\\}",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\.(WC+)(?:\\[(.+)\\])?", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\.(WC+)(?:\\[(.+)\\])?", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    " line (\\d+)(?: > eval line \\d+)* > (eval|Function):\\d+:\\d+",
    dialect = JavaScript
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    " line (\\d+)(?: > eval line \\d+)* > (eval|Function):\\d+:\\d+",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "```(\\w+)(\\s+tab=js-(\\w+))?",
    dialect = JavaScript
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "```(\\w+)(\\s+tab=js-(\\w+))?", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\[(\\w+)(:\\d+)?]", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\[(\\w+)(:\\d+)?]", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "\\[`(\\w+): ([^\\]]+)`\\](?:\\(([^)]*?)\\))?",
    dialect = JavaScript
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "\\[`(\\w+): ([^\\]]+)`\\](?:\\(([^)]*?)\\))?",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "\\[([\\w]+)\\](?:\\(([^)]*?)\\))?",
    dialect = JavaScript
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\[([\\w]+)\\](?:\\(([^)]*?)\\))?", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "__ASTRO_ASSET_IMAGE__([\\w$]+)__(?:_(.*?)__)?",
    dialect = JavaScript
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "__ASTRO_ASSET_IMAGE__([\\w$]+)__(?:_(.*?)__)?",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "\\[([^\\]]*)\\]\\s*(?:readonly\\s+)?attribute\\s+((?:unsigned\\s+)?\\w+\\??)\\s+(\\w+)\\s*;",
    dialect = JavaScript
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "\\[([^\\]]*)\\]\\s*(?:readonly\\s+)?attribute\\s+((?:unsigned\\s+)?\\w+\\??)\\s+(\\w+)\\s*;",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "\\[(BREAKING|HIGHLIGHT|IMPROVEMENT(:\\d+)?)\\]",
    dialect = JavaScript
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "\\[(BREAKING|HIGHLIGHT|IMPROVEMENT(:\\d+)?)\\]",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "Windows\\D+(\\d+(\\.\\d+)?(\\.\\d+)?)",
    dialect = JavaScript
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "Windows\\D+(\\d+(\\.\\d+)?(\\.\\d+)?)",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "@import\\s+(?:url\\(\\s*)?['\"]([^'\"]+)['\"]\\s*\\)?",
    dialect = JavaScript
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "@import\\s+(?:url\\(\\s*)?['\"]([^'\"]+)['\"]\\s*\\)?",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "Node\\.js v\\d+\\.\\d+\\.\\d+(?:-[\\w.]+)?",
    dialect = JavaScript
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "Node\\.js v\\d+\\.\\d+\\.\\d+(?:-[\\w.]+)?",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2490usize,
        id: "c2d73049b13b0a49",
        pattern: "([^:\\s]*[\\w-]+[/\\\\]build[/\\\\][^:\\s]+:)\\d+(?::\\d+)?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/e2e/Utils.ts",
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
        index: 1366usize,
        id: "28a7e707569e6266",
        pattern: "(?<text>## (?<currentVersion>\\d+\\.\\d+\\.\\d+(-\\d+)?)[\\S\\s]*?)\\n+## (?<previousVersion>\\d+\\.\\d+\\.\\d+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/scripts/release-helpers.js",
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
        index: 2581usize,
        id: "554d2eadc3fea514",
        pattern: "(\\$\\S+?)(\\s+)?\\.{3}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-css/parser-postcss.js",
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
        index: 812usize,
        id: "2dfeeedd70accfdc",
        pattern: "(<script(?:\\s+[a-z_:][-\\w:]*(?:\\s*=\\s*(?:\"[^\"]*\"|'[^']*'|[^\"'<>=\\s]+))?)*\\s*>)(.*?)<\\/script>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/optimizer/scan.ts",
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
        index: 2571usize,
        id: "00b4140e83cb2598",
        pattern: "([a-z_0-9]+)\\s*:\\s*([a-z_0-9]+(?:<[\\s\\S]+?>)?)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/renderers/webgpu/nodes/WGSLNodeFunction.js",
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
        index: 2523usize,
        id: "916d1fc50dbaf689",
        pattern: "([^\\s,;=]+)\\s*(?:=\\s*([^,;]+))?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/core/AxiosHeaders.js",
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
        index: 2479usize,
        id: "cb683ee932bb54c0",
        pattern: "([^/@#:.]+(?:\\.[^/@#:.]+)+|localhost):([^#/0-9]+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/sharing/utils.js",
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
        index: 8024usize,
        id: "edcc7fcbde119d28",
        pattern: "\\d+(\\.\\d+)?%",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/1-parse/read/style.js",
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
        index: 8387usize,
        id: "cca9283cd94e7482",
        pattern: "\\w+-\\w+(-\\w+)*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/utils/extract_svelte_ignore.js",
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
        index: 5903usize,
        id: "8ef7482b8c43083d",
        pattern: "[^/]+\\[hash(?::\\d+)?\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/plugin-legacy/src/index.ts",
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
        index: 8321usize,
        id: "8beb38e3fe2537ee",
        pattern: "\\s+at (?: \\w+\\(?)?(.+)\\)?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/internal/client/dev/debug.js",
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
        index: 1784usize,
        id: "f0ffa1baa74df900",
        pattern: "(@[\\w-]+\\/)?([^/]+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/check_deps.js",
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
        index: 1084usize,
        id: "395b452641b2d840",
        pattern: "(?:at\\s+(.+?)\\s+\\()?(?:(.+?)@)?([^@\\s()]+):(\\d+):(\\d+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/nodes/core/StackTrace.js",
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
        index: 5408usize,
        id: "2c3360745c7135a1",
        pattern: "[+-]?\\d*\\.?\\d+(?:[eE][+-]?\\d+)?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/tailwindcss/src/utils/infer-data-type.ts",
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
        index: 7309usize,
        id: "a0b91e89ebcb3069",
        pattern: "\\W?\\[hash(?::\\d+)?\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/plugin-legacy/src/index.ts",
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
        index: 13444usize,
        id: "6334b5fb2eea9906",
        pattern: "iPhone OS (\\d+(_\\d+)?)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/server/chromium/crPage.ts",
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
        index: 13442usize,
        id: "ced20a9fafb13c52",
        pattern: "iPad; CPU OS (\\d+(_\\d+)?)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/server/chromium/crPage.ts",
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
        index: 4961usize,
        id: "30480d3c723cfc5e",
        pattern: "Mac OS X (\\d+(_\\d+)?(_\\d+)?)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/server/chromium/crPage.ts",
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
        index: 4604usize,
        id: "7bfb0f50e8a1ba94",
        pattern: "Android (\\d+(\\.\\d+)?(\\.\\d+)?)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/server/chromium/crPage.ts",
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
        index: 6309usize,
        id: "06e3112f53b77f56",
        pattern: "\\$\\{([^\\\\}]*(?:\\\\.[^\\\\}]*)*)\\}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lodash.js",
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
        index: 6625usize,
        id: "4b3f0ddc025dbd80",
        pattern: "\\.(WC+)(?:\\[(.+)\\])?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/animation/PropertyBinding.js",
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
        index: 239usize,
        id: "5f020eac3118ed99",
        pattern: " line (\\d+)(?: > eval line \\d+)* > (eval|Function):\\d+:\\d+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/parcel-bundler/parcel/blob/59484858a1a0bcbb71f74088956bb437a2db6505/packages/utils/error-overlay/src/utils/parser.js",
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
        index: 13041usize,
        id: "d17f13249cbfc68f",
        pattern: "```(\\w+)(\\s+tab=js-(\\w+))?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/generate_types/index.js",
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
        index: 7367usize,
        id: "89dcc6eeb568d737",
        pattern: "\\[(\\w+)(:\\d+)?]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/src/utils/renderNamePattern.ts",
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
        index: 7429usize,
        id: "2a2fcfd35c85491e",
        pattern: "\\[`(\\w+): ([^\\]]+)`\\](?:\\(([^)]*?)\\))?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/doclint/documentation.js",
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
        index: 7345usize,
        id: "0cd82f05fa4e36a1",
        pattern: "\\[([\\w]+)\\](?:\\(([^)]*?)\\))?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/doclint/documentation.js",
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
        index: 12996usize,
        id: "25702db397593730",
        pattern: "__ASTRO_ASSET_IMAGE__([\\w$]+)__(?:_(.*?)__)?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/assets/vite-plugin-assets.ts",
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
        index: 7352usize,
        id: "13c5a0867ec89647",
        pattern: "\\[([^\\]]*)\\]\\s*(?:readonly\\s+)?attribute\\s+((?:unsigned\\s+)?\\w+\\??)\\s+(\\w+)\\s*;",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-html-data.js",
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
        index: 7333usize,
        id: "56ad6b7cef95a31c",
        pattern: "\\[(BREAKING|HIGHLIGHT|IMPROVEMENT(:\\d+)?)\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/scripts/utilities/changelog.js",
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
        index: 5261usize,
        id: "49c5daa68a8b347d",
        pattern: "Windows\\D+(\\d+(\\.\\d+)?(\\.\\d+)?)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/server/chromium/crPage.ts",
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
        index: 4569usize,
        id: "72e3e0f5d94569b7",
        pattern: "@import\\s+(?:url\\(\\s*)?['\"]([^'\"]+)['\"]\\s*\\)?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/vite-plugin-config-alias/index.ts",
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
        index: 5026usize,
        id: "b52989e5cb60f787",
        pattern: "Node\\.js v\\d+\\.\\d+\\.\\d+(?:-[\\w.]+)?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/e2e/Utils.ts",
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
    fn setup_native_c2d73049b13b0a49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C2D73049B13B0A49,
        GROUP_NAME,
        "count_javascript_s_w_build_s_c2d73049b13b0a49"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c2d73049b13b0a49)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c2d73049b13b0a49)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c2d73049b13b0a49)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c2d73049b13b0a49)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c2d73049b13b0a49)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c2d73049b13b0a49)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c2d73049b13b0a49)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c2d73049b13b0a49)]
    #[bench::space_run(args = (8usize), setup = setup_native_c2d73049b13b0a49)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c2d73049b13b0a49)]
    #[bench::alternating(args = (10usize), setup = setup_native_c2d73049b13b0a49)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c2d73049b13b0a49)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c2d73049b13b0a49)]
    fn native_c2d73049b13b0a49(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c2d73049b13b0a49"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c2d73049b13b0a49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C2D73049B13B0A49,
        GROUP_NAME,
        "count_rust_s_w_build_s_c2d73049b13b0a49"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c2d73049b13b0a49)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c2d73049b13b0a49)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c2d73049b13b0a49)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c2d73049b13b0a49)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c2d73049b13b0a49)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c2d73049b13b0a49)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c2d73049b13b0a49)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c2d73049b13b0a49)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c2d73049b13b0a49)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c2d73049b13b0a49)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c2d73049b13b0a49)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c2d73049b13b0a49)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c2d73049b13b0a49)]
    fn rust_c2d73049b13b0a49(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c2d73049b13b0a49"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c2d73049b13b0a49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C2D73049B13B0A49,
        GROUP_NAME,
        "count_rust_s_w_build_s_c2d73049b13b0a49"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c2d73049b13b0a49)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c2d73049b13b0a49)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c2d73049b13b0a49)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c2d73049b13b0a49)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c2d73049b13b0a49)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c2d73049b13b0a49)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c2d73049b13b0a49)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c2d73049b13b0a49)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c2d73049b13b0a49)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c2d73049b13b0a49)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c2d73049b13b0a49)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c2d73049b13b0a49)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c2d73049b13b0a49)]
    fn reference_c2d73049b13b0a49(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c2d73049b13b0a49"
        );
        std::hint::black_box(result)
    }
    fn setup_native_28a7e707569e6266(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_28A7E707569E6266,
        GROUP_NAME,
        "count_javascript_text_currentversion_d_d_28a7e707569e6266"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_28a7e707569e6266)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_28a7e707569e6266)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_28a7e707569e6266)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_28a7e707569e6266)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_28a7e707569e6266)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_28a7e707569e6266)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_28a7e707569e6266)]
    #[bench::zero_run(args = (7usize), setup = setup_native_28a7e707569e6266)]
    #[bench::space_run(args = (8usize), setup = setup_native_28a7e707569e6266)]
    #[bench::newline_run(args = (9usize), setup = setup_native_28a7e707569e6266)]
    #[bench::alternating(args = (10usize), setup = setup_native_28a7e707569e6266)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_28a7e707569e6266)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_28a7e707569e6266)]
    fn native_28a7e707569e6266(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_28a7e707569e6266"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_28a7e707569e6266(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_28A7E707569E6266,
        GROUP_NAME,
        "count_rust_text_currentversion_d_d_28a7e707569e6266"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_28a7e707569e6266)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_28a7e707569e6266)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_28a7e707569e6266)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_28a7e707569e6266)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_28a7e707569e6266)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_28a7e707569e6266)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_28a7e707569e6266)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_28a7e707569e6266)]
    #[bench::space_run(args = (8usize), setup = setup_rust_28a7e707569e6266)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_28a7e707569e6266)]
    #[bench::alternating(args = (10usize), setup = setup_rust_28a7e707569e6266)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_28a7e707569e6266)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_28a7e707569e6266)]
    fn rust_28a7e707569e6266(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_28a7e707569e6266"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_28a7e707569e6266(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_28A7E707569E6266,
        GROUP_NAME,
        "count_rust_text_currentversion_d_d_28a7e707569e6266"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_28a7e707569e6266)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_28a7e707569e6266)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_28a7e707569e6266)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_28a7e707569e6266)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_28a7e707569e6266)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_28a7e707569e6266)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_28a7e707569e6266)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_28a7e707569e6266)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_28a7e707569e6266)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_28a7e707569e6266)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_28a7e707569e6266)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_28a7e707569e6266)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_28a7e707569e6266)]
    fn reference_28a7e707569e6266(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_28a7e707569e6266"
        );
        std::hint::black_box(result)
    }
    fn setup_native_554d2eadc3fea514(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_554D2EADC3FEA514,
        GROUP_NAME,
        "count_javascript_s_s_3_554d2eadc3fea514"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_554d2eadc3fea514)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_554d2eadc3fea514)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_554d2eadc3fea514)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_554d2eadc3fea514)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_554d2eadc3fea514)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_554d2eadc3fea514)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_554d2eadc3fea514)]
    #[bench::zero_run(args = (7usize), setup = setup_native_554d2eadc3fea514)]
    #[bench::space_run(args = (8usize), setup = setup_native_554d2eadc3fea514)]
    #[bench::newline_run(args = (9usize), setup = setup_native_554d2eadc3fea514)]
    #[bench::alternating(args = (10usize), setup = setup_native_554d2eadc3fea514)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_554d2eadc3fea514)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_554d2eadc3fea514)]
    fn native_554d2eadc3fea514(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_554d2eadc3fea514"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_554d2eadc3fea514(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_554D2EADC3FEA514, GROUP_NAME, "count_rust_s_s_3_554d2eadc3fea514")]
    #[bench::empty(args = (0usize), setup = setup_rust_554d2eadc3fea514)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_554d2eadc3fea514)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_554d2eadc3fea514)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_554d2eadc3fea514)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_554d2eadc3fea514)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_554d2eadc3fea514)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_554d2eadc3fea514)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_554d2eadc3fea514)]
    #[bench::space_run(args = (8usize), setup = setup_rust_554d2eadc3fea514)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_554d2eadc3fea514)]
    #[bench::alternating(args = (10usize), setup = setup_rust_554d2eadc3fea514)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_554d2eadc3fea514)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_554d2eadc3fea514)]
    fn rust_554d2eadc3fea514(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_554d2eadc3fea514"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_554d2eadc3fea514(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_554D2EADC3FEA514,
        GROUP_NAME,
        "count_rust_s_s_3_554d2eadc3fea514"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_554d2eadc3fea514)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_554d2eadc3fea514)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_554d2eadc3fea514)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_554d2eadc3fea514)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_554d2eadc3fea514)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_554d2eadc3fea514)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_554d2eadc3fea514)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_554d2eadc3fea514)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_554d2eadc3fea514)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_554d2eadc3fea514)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_554d2eadc3fea514)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_554d2eadc3fea514)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_554d2eadc3fea514)]
    fn reference_554d2eadc3fea514(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_554d2eadc3fea514"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2dfeeedd70accfdc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2DFEEEDD70ACCFDC,
        GROUP_NAME,
        "count_javascript_script_s_a_z_2dfeeedd70accfdc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2dfeeedd70accfdc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2dfeeedd70accfdc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2dfeeedd70accfdc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2dfeeedd70accfdc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2dfeeedd70accfdc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2dfeeedd70accfdc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2dfeeedd70accfdc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2dfeeedd70accfdc)]
    #[bench::space_run(args = (8usize), setup = setup_native_2dfeeedd70accfdc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2dfeeedd70accfdc)]
    #[bench::alternating(args = (10usize), setup = setup_native_2dfeeedd70accfdc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2dfeeedd70accfdc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2dfeeedd70accfdc)]
    fn native_2dfeeedd70accfdc(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2dfeeedd70accfdc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2dfeeedd70accfdc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2DFEEEDD70ACCFDC,
        GROUP_NAME,
        "count_rust_script_s_a_z_2dfeeedd70accfdc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2dfeeedd70accfdc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2dfeeedd70accfdc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2dfeeedd70accfdc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2dfeeedd70accfdc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2dfeeedd70accfdc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2dfeeedd70accfdc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2dfeeedd70accfdc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2dfeeedd70accfdc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2dfeeedd70accfdc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2dfeeedd70accfdc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2dfeeedd70accfdc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2dfeeedd70accfdc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2dfeeedd70accfdc)]
    fn rust_2dfeeedd70accfdc(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2dfeeedd70accfdc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2dfeeedd70accfdc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2DFEEEDD70ACCFDC,
        GROUP_NAME,
        "count_rust_script_s_a_z_2dfeeedd70accfdc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2dfeeedd70accfdc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2dfeeedd70accfdc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2dfeeedd70accfdc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2dfeeedd70accfdc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2dfeeedd70accfdc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2dfeeedd70accfdc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2dfeeedd70accfdc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2dfeeedd70accfdc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2dfeeedd70accfdc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2dfeeedd70accfdc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2dfeeedd70accfdc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2dfeeedd70accfdc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2dfeeedd70accfdc)]
    fn reference_2dfeeedd70accfdc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2dfeeedd70accfdc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_00b4140e83cb2598(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_00B4140E83CB2598,
        GROUP_NAME,
        "count_javascript_a_z_0_9_00b4140e83cb2598"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_00b4140e83cb2598)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_00b4140e83cb2598)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_00b4140e83cb2598)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_00b4140e83cb2598)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_00b4140e83cb2598)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_00b4140e83cb2598)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_00b4140e83cb2598)]
    #[bench::zero_run(args = (7usize), setup = setup_native_00b4140e83cb2598)]
    #[bench::space_run(args = (8usize), setup = setup_native_00b4140e83cb2598)]
    #[bench::newline_run(args = (9usize), setup = setup_native_00b4140e83cb2598)]
    #[bench::alternating(args = (10usize), setup = setup_native_00b4140e83cb2598)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_00b4140e83cb2598)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_00b4140e83cb2598)]
    fn native_00b4140e83cb2598(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_00b4140e83cb2598"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_00b4140e83cb2598(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_00B4140E83CB2598,
        GROUP_NAME,
        "count_rust_a_z_0_9_00b4140e83cb2598"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_00b4140e83cb2598)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_00b4140e83cb2598)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_00b4140e83cb2598)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_00b4140e83cb2598)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_00b4140e83cb2598)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_00b4140e83cb2598)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_00b4140e83cb2598)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_00b4140e83cb2598)]
    #[bench::space_run(args = (8usize), setup = setup_rust_00b4140e83cb2598)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_00b4140e83cb2598)]
    #[bench::alternating(args = (10usize), setup = setup_rust_00b4140e83cb2598)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_00b4140e83cb2598)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_00b4140e83cb2598)]
    fn rust_00b4140e83cb2598(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_00b4140e83cb2598"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_00b4140e83cb2598(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_00B4140E83CB2598,
        GROUP_NAME,
        "count_rust_a_z_0_9_00b4140e83cb2598"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_00b4140e83cb2598)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_00b4140e83cb2598)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_00b4140e83cb2598)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_00b4140e83cb2598)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_00b4140e83cb2598)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_00b4140e83cb2598)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_00b4140e83cb2598)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_00b4140e83cb2598)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_00b4140e83cb2598)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_00b4140e83cb2598)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_00b4140e83cb2598)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_00b4140e83cb2598)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_00b4140e83cb2598)]
    fn reference_00b4140e83cb2598(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_00b4140e83cb2598"
        );
        std::hint::black_box(result)
    }
    fn setup_native_916d1fc50dbaf689(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_916D1FC50DBAF689,
        GROUP_NAME,
        "count_javascript_s_s_s_916d1fc50dbaf689"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_916d1fc50dbaf689)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_916d1fc50dbaf689)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_916d1fc50dbaf689)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_916d1fc50dbaf689)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_916d1fc50dbaf689)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_916d1fc50dbaf689)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_916d1fc50dbaf689)]
    #[bench::zero_run(args = (7usize), setup = setup_native_916d1fc50dbaf689)]
    #[bench::space_run(args = (8usize), setup = setup_native_916d1fc50dbaf689)]
    #[bench::newline_run(args = (9usize), setup = setup_native_916d1fc50dbaf689)]
    #[bench::alternating(args = (10usize), setup = setup_native_916d1fc50dbaf689)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_916d1fc50dbaf689)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_916d1fc50dbaf689)]
    fn native_916d1fc50dbaf689(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_916d1fc50dbaf689"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_916d1fc50dbaf689(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_916D1FC50DBAF689, GROUP_NAME, "count_rust_s_s_s_916d1fc50dbaf689")]
    #[bench::empty(args = (0usize), setup = setup_rust_916d1fc50dbaf689)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_916d1fc50dbaf689)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_916d1fc50dbaf689)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_916d1fc50dbaf689)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_916d1fc50dbaf689)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_916d1fc50dbaf689)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_916d1fc50dbaf689)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_916d1fc50dbaf689)]
    #[bench::space_run(args = (8usize), setup = setup_rust_916d1fc50dbaf689)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_916d1fc50dbaf689)]
    #[bench::alternating(args = (10usize), setup = setup_rust_916d1fc50dbaf689)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_916d1fc50dbaf689)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_916d1fc50dbaf689)]
    fn rust_916d1fc50dbaf689(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_916d1fc50dbaf689"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_916d1fc50dbaf689(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_916D1FC50DBAF689,
        GROUP_NAME,
        "count_rust_s_s_s_916d1fc50dbaf689"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_916d1fc50dbaf689)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_916d1fc50dbaf689)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_916d1fc50dbaf689)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_916d1fc50dbaf689)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_916d1fc50dbaf689)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_916d1fc50dbaf689)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_916d1fc50dbaf689)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_916d1fc50dbaf689)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_916d1fc50dbaf689)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_916d1fc50dbaf689)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_916d1fc50dbaf689)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_916d1fc50dbaf689)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_916d1fc50dbaf689)]
    fn reference_916d1fc50dbaf689(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_916d1fc50dbaf689"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cb683ee932bb54c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CB683EE932BB54C0,
        GROUP_NAME,
        "count_rust_localhost_0_9_cb683ee932bb54c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cb683ee932bb54c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cb683ee932bb54c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cb683ee932bb54c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cb683ee932bb54c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cb683ee932bb54c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cb683ee932bb54c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cb683ee932bb54c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cb683ee932bb54c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cb683ee932bb54c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cb683ee932bb54c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cb683ee932bb54c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cb683ee932bb54c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cb683ee932bb54c0)]
    fn rust_cb683ee932bb54c0(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cb683ee932bb54c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cb683ee932bb54c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CB683EE932BB54C0,
        GROUP_NAME,
        "count_rust_localhost_0_9_cb683ee932bb54c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cb683ee932bb54c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cb683ee932bb54c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cb683ee932bb54c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cb683ee932bb54c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cb683ee932bb54c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cb683ee932bb54c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cb683ee932bb54c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cb683ee932bb54c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cb683ee932bb54c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cb683ee932bb54c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cb683ee932bb54c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cb683ee932bb54c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cb683ee932bb54c0)]
    fn reference_cb683ee932bb54c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cb683ee932bb54c0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_edcc7fcbde119d28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EDCC7FCBDE119D28,
        GROUP_NAME,
        "count_javascript_d_d_edcc7fcbde119d28"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_edcc7fcbde119d28)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_edcc7fcbde119d28)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_edcc7fcbde119d28)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_edcc7fcbde119d28)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_edcc7fcbde119d28)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_edcc7fcbde119d28)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_edcc7fcbde119d28)]
    #[bench::zero_run(args = (7usize), setup = setup_native_edcc7fcbde119d28)]
    #[bench::space_run(args = (8usize), setup = setup_native_edcc7fcbde119d28)]
    #[bench::newline_run(args = (9usize), setup = setup_native_edcc7fcbde119d28)]
    #[bench::alternating(args = (10usize), setup = setup_native_edcc7fcbde119d28)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_edcc7fcbde119d28)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_edcc7fcbde119d28)]
    fn native_edcc7fcbde119d28(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_edcc7fcbde119d28"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_edcc7fcbde119d28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EDCC7FCBDE119D28, GROUP_NAME, "count_rust_d_d_edcc7fcbde119d28")]
    #[bench::empty(args = (0usize), setup = setup_rust_edcc7fcbde119d28)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_edcc7fcbde119d28)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_edcc7fcbde119d28)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_edcc7fcbde119d28)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_edcc7fcbde119d28)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_edcc7fcbde119d28)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_edcc7fcbde119d28)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_edcc7fcbde119d28)]
    #[bench::space_run(args = (8usize), setup = setup_rust_edcc7fcbde119d28)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_edcc7fcbde119d28)]
    #[bench::alternating(args = (10usize), setup = setup_rust_edcc7fcbde119d28)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_edcc7fcbde119d28)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_edcc7fcbde119d28)]
    fn rust_edcc7fcbde119d28(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_edcc7fcbde119d28"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_edcc7fcbde119d28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EDCC7FCBDE119D28,
        GROUP_NAME,
        "count_rust_d_d_edcc7fcbde119d28"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_edcc7fcbde119d28)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_edcc7fcbde119d28)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_edcc7fcbde119d28)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_edcc7fcbde119d28)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_edcc7fcbde119d28)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_edcc7fcbde119d28)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_edcc7fcbde119d28)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_edcc7fcbde119d28)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_edcc7fcbde119d28)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_edcc7fcbde119d28)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_edcc7fcbde119d28)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_edcc7fcbde119d28)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_edcc7fcbde119d28)]
    fn reference_edcc7fcbde119d28(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_edcc7fcbde119d28"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cca9283cd94e7482(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CCA9283CD94E7482,
        GROUP_NAME,
        "count_javascript_w_w_w_cca9283cd94e7482"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cca9283cd94e7482)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cca9283cd94e7482)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cca9283cd94e7482)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cca9283cd94e7482)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cca9283cd94e7482)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cca9283cd94e7482)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cca9283cd94e7482)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cca9283cd94e7482)]
    #[bench::space_run(args = (8usize), setup = setup_native_cca9283cd94e7482)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cca9283cd94e7482)]
    #[bench::alternating(args = (10usize), setup = setup_native_cca9283cd94e7482)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cca9283cd94e7482)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cca9283cd94e7482)]
    fn native_cca9283cd94e7482(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cca9283cd94e7482"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cca9283cd94e7482(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CCA9283CD94E7482, GROUP_NAME, "count_rust_w_w_w_cca9283cd94e7482")]
    #[bench::empty(args = (0usize), setup = setup_rust_cca9283cd94e7482)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cca9283cd94e7482)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cca9283cd94e7482)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cca9283cd94e7482)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cca9283cd94e7482)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cca9283cd94e7482)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cca9283cd94e7482)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cca9283cd94e7482)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cca9283cd94e7482)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cca9283cd94e7482)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cca9283cd94e7482)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cca9283cd94e7482)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cca9283cd94e7482)]
    fn rust_cca9283cd94e7482(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cca9283cd94e7482"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cca9283cd94e7482(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CCA9283CD94E7482,
        GROUP_NAME,
        "count_rust_w_w_w_cca9283cd94e7482"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cca9283cd94e7482)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cca9283cd94e7482)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cca9283cd94e7482)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cca9283cd94e7482)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cca9283cd94e7482)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cca9283cd94e7482)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cca9283cd94e7482)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cca9283cd94e7482)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cca9283cd94e7482)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cca9283cd94e7482)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cca9283cd94e7482)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cca9283cd94e7482)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cca9283cd94e7482)]
    fn reference_cca9283cd94e7482(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cca9283cd94e7482"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8ef7482b8c43083d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8EF7482B8C43083D,
        GROUP_NAME,
        "count_javascript_hash_d_8ef7482b8c43083d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8ef7482b8c43083d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8ef7482b8c43083d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8ef7482b8c43083d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8ef7482b8c43083d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8ef7482b8c43083d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8ef7482b8c43083d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8ef7482b8c43083d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8ef7482b8c43083d)]
    #[bench::space_run(args = (8usize), setup = setup_native_8ef7482b8c43083d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8ef7482b8c43083d)]
    #[bench::alternating(args = (10usize), setup = setup_native_8ef7482b8c43083d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8ef7482b8c43083d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8ef7482b8c43083d)]
    fn native_8ef7482b8c43083d(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8ef7482b8c43083d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8ef7482b8c43083d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8EF7482B8C43083D,
        GROUP_NAME,
        "count_rust_hash_d_8ef7482b8c43083d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8ef7482b8c43083d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8ef7482b8c43083d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8ef7482b8c43083d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8ef7482b8c43083d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8ef7482b8c43083d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8ef7482b8c43083d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8ef7482b8c43083d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8ef7482b8c43083d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8ef7482b8c43083d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8ef7482b8c43083d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8ef7482b8c43083d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8ef7482b8c43083d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8ef7482b8c43083d)]
    fn rust_8ef7482b8c43083d(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8ef7482b8c43083d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8ef7482b8c43083d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8EF7482B8C43083D,
        GROUP_NAME,
        "count_rust_hash_d_8ef7482b8c43083d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8ef7482b8c43083d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8ef7482b8c43083d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8ef7482b8c43083d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8ef7482b8c43083d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8ef7482b8c43083d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8ef7482b8c43083d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8ef7482b8c43083d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8ef7482b8c43083d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8ef7482b8c43083d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8ef7482b8c43083d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8ef7482b8c43083d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8ef7482b8c43083d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8ef7482b8c43083d)]
    fn reference_8ef7482b8c43083d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8ef7482b8c43083d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8beb38e3fe2537ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8BEB38E3FE2537EE,
        GROUP_NAME,
        "count_javascript_s_at_w_8beb38e3fe2537ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8beb38e3fe2537ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8beb38e3fe2537ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8beb38e3fe2537ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8beb38e3fe2537ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8beb38e3fe2537ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8beb38e3fe2537ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8beb38e3fe2537ee)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8beb38e3fe2537ee)]
    #[bench::space_run(args = (8usize), setup = setup_native_8beb38e3fe2537ee)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8beb38e3fe2537ee)]
    #[bench::alternating(args = (10usize), setup = setup_native_8beb38e3fe2537ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8beb38e3fe2537ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8beb38e3fe2537ee)]
    fn native_8beb38e3fe2537ee(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8beb38e3fe2537ee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8beb38e3fe2537ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8BEB38E3FE2537EE,
        GROUP_NAME,
        "count_rust_s_at_w_8beb38e3fe2537ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8beb38e3fe2537ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8beb38e3fe2537ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8beb38e3fe2537ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8beb38e3fe2537ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8beb38e3fe2537ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8beb38e3fe2537ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8beb38e3fe2537ee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8beb38e3fe2537ee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8beb38e3fe2537ee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8beb38e3fe2537ee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8beb38e3fe2537ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8beb38e3fe2537ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8beb38e3fe2537ee)]
    fn rust_8beb38e3fe2537ee(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8beb38e3fe2537ee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8beb38e3fe2537ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8BEB38E3FE2537EE,
        GROUP_NAME,
        "count_rust_s_at_w_8beb38e3fe2537ee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8beb38e3fe2537ee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8beb38e3fe2537ee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8beb38e3fe2537ee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8beb38e3fe2537ee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8beb38e3fe2537ee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8beb38e3fe2537ee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8beb38e3fe2537ee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8beb38e3fe2537ee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8beb38e3fe2537ee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8beb38e3fe2537ee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8beb38e3fe2537ee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8beb38e3fe2537ee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8beb38e3fe2537ee)]
    fn reference_8beb38e3fe2537ee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8beb38e3fe2537ee"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f0ffa1baa74df900(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F0FFA1BAA74DF900,
        GROUP_NAME,
        "count_javascript_w_f0ffa1baa74df900"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f0ffa1baa74df900)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f0ffa1baa74df900)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f0ffa1baa74df900)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f0ffa1baa74df900)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f0ffa1baa74df900)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f0ffa1baa74df900)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f0ffa1baa74df900)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f0ffa1baa74df900)]
    #[bench::space_run(args = (8usize), setup = setup_native_f0ffa1baa74df900)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f0ffa1baa74df900)]
    #[bench::alternating(args = (10usize), setup = setup_native_f0ffa1baa74df900)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f0ffa1baa74df900)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f0ffa1baa74df900)]
    fn native_f0ffa1baa74df900(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f0ffa1baa74df900"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f0ffa1baa74df900(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F0FFA1BAA74DF900, GROUP_NAME, "count_rust_w_f0ffa1baa74df900")]
    #[bench::empty(args = (0usize), setup = setup_rust_f0ffa1baa74df900)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f0ffa1baa74df900)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f0ffa1baa74df900)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f0ffa1baa74df900)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f0ffa1baa74df900)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f0ffa1baa74df900)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f0ffa1baa74df900)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f0ffa1baa74df900)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f0ffa1baa74df900)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f0ffa1baa74df900)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f0ffa1baa74df900)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f0ffa1baa74df900)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f0ffa1baa74df900)]
    fn rust_f0ffa1baa74df900(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f0ffa1baa74df900"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f0ffa1baa74df900(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F0FFA1BAA74DF900,
        GROUP_NAME,
        "count_rust_w_f0ffa1baa74df900"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f0ffa1baa74df900)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f0ffa1baa74df900)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f0ffa1baa74df900)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f0ffa1baa74df900)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f0ffa1baa74df900)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f0ffa1baa74df900)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f0ffa1baa74df900)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f0ffa1baa74df900)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f0ffa1baa74df900)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f0ffa1baa74df900)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f0ffa1baa74df900)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f0ffa1baa74df900)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f0ffa1baa74df900)]
    fn reference_f0ffa1baa74df900(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f0ffa1baa74df900"
        );
        std::hint::black_box(result)
    }
    fn setup_native_395b452641b2d840(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_395B452641B2D840,
        GROUP_NAME,
        "count_javascript_at_s_s_s_395b452641b2d840"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_395b452641b2d840)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_395b452641b2d840)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_395b452641b2d840)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_395b452641b2d840)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_395b452641b2d840)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_395b452641b2d840)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_395b452641b2d840)]
    #[bench::zero_run(args = (7usize), setup = setup_native_395b452641b2d840)]
    #[bench::space_run(args = (8usize), setup = setup_native_395b452641b2d840)]
    #[bench::newline_run(args = (9usize), setup = setup_native_395b452641b2d840)]
    #[bench::alternating(args = (10usize), setup = setup_native_395b452641b2d840)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_395b452641b2d840)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_395b452641b2d840)]
    fn native_395b452641b2d840(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_395b452641b2d840"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_395b452641b2d840(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_395B452641B2D840,
        GROUP_NAME,
        "count_rust_at_s_s_s_395b452641b2d840"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_395b452641b2d840)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_395b452641b2d840)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_395b452641b2d840)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_395b452641b2d840)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_395b452641b2d840)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_395b452641b2d840)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_395b452641b2d840)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_395b452641b2d840)]
    #[bench::space_run(args = (8usize), setup = setup_rust_395b452641b2d840)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_395b452641b2d840)]
    #[bench::alternating(args = (10usize), setup = setup_rust_395b452641b2d840)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_395b452641b2d840)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_395b452641b2d840)]
    fn rust_395b452641b2d840(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_395b452641b2d840"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_395b452641b2d840(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_395B452641B2D840,
        GROUP_NAME,
        "count_rust_at_s_s_s_395b452641b2d840"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_395b452641b2d840)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_395b452641b2d840)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_395b452641b2d840)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_395b452641b2d840)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_395b452641b2d840)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_395b452641b2d840)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_395b452641b2d840)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_395b452641b2d840)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_395b452641b2d840)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_395b452641b2d840)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_395b452641b2d840)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_395b452641b2d840)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_395b452641b2d840)]
    fn reference_395b452641b2d840(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_395b452641b2d840"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2c3360745c7135a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2C3360745C7135A1,
        GROUP_NAME,
        "count_javascript_d_d_ee_d_2c3360745c7135a1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2c3360745c7135a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2c3360745c7135a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2c3360745c7135a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2c3360745c7135a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2c3360745c7135a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2c3360745c7135a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2c3360745c7135a1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2c3360745c7135a1)]
    #[bench::space_run(args = (8usize), setup = setup_native_2c3360745c7135a1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2c3360745c7135a1)]
    #[bench::alternating(args = (10usize), setup = setup_native_2c3360745c7135a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2c3360745c7135a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2c3360745c7135a1)]
    fn native_2c3360745c7135a1(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2c3360745c7135a1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2c3360745c7135a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2C3360745C7135A1,
        GROUP_NAME,
        "count_rust_d_d_ee_d_2c3360745c7135a1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2c3360745c7135a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2c3360745c7135a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2c3360745c7135a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2c3360745c7135a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2c3360745c7135a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2c3360745c7135a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2c3360745c7135a1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2c3360745c7135a1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2c3360745c7135a1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2c3360745c7135a1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2c3360745c7135a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2c3360745c7135a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2c3360745c7135a1)]
    fn rust_2c3360745c7135a1(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2c3360745c7135a1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2c3360745c7135a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2C3360745C7135A1,
        GROUP_NAME,
        "count_rust_d_d_ee_d_2c3360745c7135a1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2c3360745c7135a1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2c3360745c7135a1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2c3360745c7135a1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2c3360745c7135a1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2c3360745c7135a1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2c3360745c7135a1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2c3360745c7135a1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2c3360745c7135a1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2c3360745c7135a1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2c3360745c7135a1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2c3360745c7135a1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2c3360745c7135a1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2c3360745c7135a1)]
    fn reference_2c3360745c7135a1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2c3360745c7135a1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a0b91e89ebcb3069(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A0B91E89EBCB3069,
        GROUP_NAME,
        "count_javascript_w_hash_d_a0b91e89ebcb3069"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a0b91e89ebcb3069)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a0b91e89ebcb3069)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a0b91e89ebcb3069)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a0b91e89ebcb3069)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a0b91e89ebcb3069)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a0b91e89ebcb3069)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a0b91e89ebcb3069)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a0b91e89ebcb3069)]
    #[bench::space_run(args = (8usize), setup = setup_native_a0b91e89ebcb3069)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a0b91e89ebcb3069)]
    #[bench::alternating(args = (10usize), setup = setup_native_a0b91e89ebcb3069)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a0b91e89ebcb3069)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a0b91e89ebcb3069)]
    fn native_a0b91e89ebcb3069(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a0b91e89ebcb3069"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a0b91e89ebcb3069(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A0B91E89EBCB3069,
        GROUP_NAME,
        "count_rust_w_hash_d_a0b91e89ebcb3069"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a0b91e89ebcb3069)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a0b91e89ebcb3069)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a0b91e89ebcb3069)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a0b91e89ebcb3069)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a0b91e89ebcb3069)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a0b91e89ebcb3069)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a0b91e89ebcb3069)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a0b91e89ebcb3069)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a0b91e89ebcb3069)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a0b91e89ebcb3069)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a0b91e89ebcb3069)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a0b91e89ebcb3069)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a0b91e89ebcb3069)]
    fn rust_a0b91e89ebcb3069(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a0b91e89ebcb3069"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a0b91e89ebcb3069(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A0B91E89EBCB3069,
        GROUP_NAME,
        "count_rust_w_hash_d_a0b91e89ebcb3069"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a0b91e89ebcb3069)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a0b91e89ebcb3069)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a0b91e89ebcb3069)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a0b91e89ebcb3069)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a0b91e89ebcb3069)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a0b91e89ebcb3069)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a0b91e89ebcb3069)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a0b91e89ebcb3069)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a0b91e89ebcb3069)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a0b91e89ebcb3069)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a0b91e89ebcb3069)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a0b91e89ebcb3069)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a0b91e89ebcb3069)]
    fn reference_a0b91e89ebcb3069(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a0b91e89ebcb3069"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6334b5fb2eea9906(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6334B5FB2EEA9906,
        GROUP_NAME,
        "count_javascript_iphone_os_d_d_6334b5fb2eea9906"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6334b5fb2eea9906)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6334b5fb2eea9906)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6334b5fb2eea9906)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6334b5fb2eea9906)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6334b5fb2eea9906)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6334b5fb2eea9906)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6334b5fb2eea9906)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6334b5fb2eea9906)]
    #[bench::space_run(args = (8usize), setup = setup_native_6334b5fb2eea9906)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6334b5fb2eea9906)]
    #[bench::alternating(args = (10usize), setup = setup_native_6334b5fb2eea9906)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6334b5fb2eea9906)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6334b5fb2eea9906)]
    fn native_6334b5fb2eea9906(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6334b5fb2eea9906"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6334b5fb2eea9906(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6334B5FB2EEA9906,
        GROUP_NAME,
        "count_rust_iphone_os_d_d_6334b5fb2eea9906"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6334b5fb2eea9906)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6334b5fb2eea9906)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6334b5fb2eea9906)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6334b5fb2eea9906)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6334b5fb2eea9906)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6334b5fb2eea9906)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6334b5fb2eea9906)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6334b5fb2eea9906)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6334b5fb2eea9906)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6334b5fb2eea9906)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6334b5fb2eea9906)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6334b5fb2eea9906)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6334b5fb2eea9906)]
    fn rust_6334b5fb2eea9906(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6334b5fb2eea9906"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6334b5fb2eea9906(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6334B5FB2EEA9906,
        GROUP_NAME,
        "count_rust_iphone_os_d_d_6334b5fb2eea9906"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6334b5fb2eea9906)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6334b5fb2eea9906)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6334b5fb2eea9906)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6334b5fb2eea9906)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6334b5fb2eea9906)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6334b5fb2eea9906)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6334b5fb2eea9906)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6334b5fb2eea9906)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6334b5fb2eea9906)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6334b5fb2eea9906)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6334b5fb2eea9906)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6334b5fb2eea9906)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6334b5fb2eea9906)]
    fn reference_6334b5fb2eea9906(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6334b5fb2eea9906"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ced20a9fafb13c52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CED20A9FAFB13C52,
        GROUP_NAME,
        "count_javascript_ipad_cpu_os_d_ced20a9fafb13c52"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ced20a9fafb13c52)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ced20a9fafb13c52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ced20a9fafb13c52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ced20a9fafb13c52)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ced20a9fafb13c52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ced20a9fafb13c52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ced20a9fafb13c52)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ced20a9fafb13c52)]
    #[bench::space_run(args = (8usize), setup = setup_native_ced20a9fafb13c52)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ced20a9fafb13c52)]
    #[bench::alternating(args = (10usize), setup = setup_native_ced20a9fafb13c52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ced20a9fafb13c52)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ced20a9fafb13c52)]
    fn native_ced20a9fafb13c52(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ced20a9fafb13c52"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ced20a9fafb13c52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CED20A9FAFB13C52,
        GROUP_NAME,
        "count_rust_ipad_cpu_os_d_ced20a9fafb13c52"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ced20a9fafb13c52)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ced20a9fafb13c52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ced20a9fafb13c52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ced20a9fafb13c52)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ced20a9fafb13c52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ced20a9fafb13c52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ced20a9fafb13c52)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ced20a9fafb13c52)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ced20a9fafb13c52)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ced20a9fafb13c52)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ced20a9fafb13c52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ced20a9fafb13c52)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ced20a9fafb13c52)]
    fn rust_ced20a9fafb13c52(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ced20a9fafb13c52"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ced20a9fafb13c52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CED20A9FAFB13C52,
        GROUP_NAME,
        "count_rust_ipad_cpu_os_d_ced20a9fafb13c52"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ced20a9fafb13c52)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ced20a9fafb13c52)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ced20a9fafb13c52)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ced20a9fafb13c52)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ced20a9fafb13c52)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ced20a9fafb13c52)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ced20a9fafb13c52)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ced20a9fafb13c52)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ced20a9fafb13c52)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ced20a9fafb13c52)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ced20a9fafb13c52)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ced20a9fafb13c52)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ced20a9fafb13c52)]
    fn reference_ced20a9fafb13c52(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ced20a9fafb13c52"
        );
        std::hint::black_box(result)
    }
    fn setup_native_30480d3c723cfc5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_30480D3C723CFC5E,
        GROUP_NAME,
        "count_javascript_mac_os_x_d_30480d3c723cfc5e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_30480d3c723cfc5e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_30480d3c723cfc5e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_30480d3c723cfc5e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_30480d3c723cfc5e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_30480d3c723cfc5e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_30480d3c723cfc5e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_30480d3c723cfc5e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_30480d3c723cfc5e)]
    #[bench::space_run(args = (8usize), setup = setup_native_30480d3c723cfc5e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_30480d3c723cfc5e)]
    #[bench::alternating(args = (10usize), setup = setup_native_30480d3c723cfc5e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_30480d3c723cfc5e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_30480d3c723cfc5e)]
    fn native_30480d3c723cfc5e(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_30480d3c723cfc5e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_30480d3c723cfc5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_30480D3C723CFC5E,
        GROUP_NAME,
        "count_rust_mac_os_x_d_30480d3c723cfc5e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_30480d3c723cfc5e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_30480d3c723cfc5e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_30480d3c723cfc5e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_30480d3c723cfc5e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_30480d3c723cfc5e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_30480d3c723cfc5e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_30480d3c723cfc5e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_30480d3c723cfc5e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_30480d3c723cfc5e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_30480d3c723cfc5e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_30480d3c723cfc5e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_30480d3c723cfc5e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_30480d3c723cfc5e)]
    fn rust_30480d3c723cfc5e(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_30480d3c723cfc5e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_30480d3c723cfc5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_30480D3C723CFC5E,
        GROUP_NAME,
        "count_rust_mac_os_x_d_30480d3c723cfc5e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_30480d3c723cfc5e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_30480d3c723cfc5e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_30480d3c723cfc5e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_30480d3c723cfc5e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_30480d3c723cfc5e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_30480d3c723cfc5e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_30480d3c723cfc5e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_30480d3c723cfc5e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_30480d3c723cfc5e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_30480d3c723cfc5e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_30480d3c723cfc5e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_30480d3c723cfc5e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_30480d3c723cfc5e)]
    fn reference_30480d3c723cfc5e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_30480d3c723cfc5e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7bfb0f50e8a1ba94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7BFB0F50E8A1BA94,
        GROUP_NAME,
        "count_javascript_android_d_d_d_7bfb0f50e8a1ba94"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7bfb0f50e8a1ba94)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7bfb0f50e8a1ba94)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7bfb0f50e8a1ba94)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7bfb0f50e8a1ba94)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7bfb0f50e8a1ba94)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7bfb0f50e8a1ba94)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7bfb0f50e8a1ba94)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7bfb0f50e8a1ba94)]
    #[bench::space_run(args = (8usize), setup = setup_native_7bfb0f50e8a1ba94)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7bfb0f50e8a1ba94)]
    #[bench::alternating(args = (10usize), setup = setup_native_7bfb0f50e8a1ba94)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7bfb0f50e8a1ba94)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7bfb0f50e8a1ba94)]
    fn native_7bfb0f50e8a1ba94(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7bfb0f50e8a1ba94"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7bfb0f50e8a1ba94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7BFB0F50E8A1BA94,
        GROUP_NAME,
        "count_rust_android_d_d_d_7bfb0f50e8a1ba94"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7bfb0f50e8a1ba94)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7bfb0f50e8a1ba94)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7bfb0f50e8a1ba94)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7bfb0f50e8a1ba94)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7bfb0f50e8a1ba94)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7bfb0f50e8a1ba94)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7bfb0f50e8a1ba94)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7bfb0f50e8a1ba94)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7bfb0f50e8a1ba94)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7bfb0f50e8a1ba94)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7bfb0f50e8a1ba94)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7bfb0f50e8a1ba94)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7bfb0f50e8a1ba94)]
    fn rust_7bfb0f50e8a1ba94(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7bfb0f50e8a1ba94"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7bfb0f50e8a1ba94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7BFB0F50E8A1BA94,
        GROUP_NAME,
        "count_rust_android_d_d_d_7bfb0f50e8a1ba94"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7bfb0f50e8a1ba94)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7bfb0f50e8a1ba94)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7bfb0f50e8a1ba94)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7bfb0f50e8a1ba94)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7bfb0f50e8a1ba94)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7bfb0f50e8a1ba94)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7bfb0f50e8a1ba94)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7bfb0f50e8a1ba94)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7bfb0f50e8a1ba94)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7bfb0f50e8a1ba94)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7bfb0f50e8a1ba94)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7bfb0f50e8a1ba94)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7bfb0f50e8a1ba94)]
    fn reference_7bfb0f50e8a1ba94(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7bfb0f50e8a1ba94"
        );
        std::hint::black_box(result)
    }
    fn setup_native_06e3112f53b77f56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_06E3112F53B77F56,
        GROUP_NAME,
        "count_javascript_pattern_06e3112f53b77f56"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_06e3112f53b77f56)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_06e3112f53b77f56)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_06e3112f53b77f56)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_06e3112f53b77f56)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_06e3112f53b77f56)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_06e3112f53b77f56)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_06e3112f53b77f56)]
    #[bench::zero_run(args = (7usize), setup = setup_native_06e3112f53b77f56)]
    #[bench::space_run(args = (8usize), setup = setup_native_06e3112f53b77f56)]
    #[bench::newline_run(args = (9usize), setup = setup_native_06e3112f53b77f56)]
    #[bench::alternating(args = (10usize), setup = setup_native_06e3112f53b77f56)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_06e3112f53b77f56)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_06e3112f53b77f56)]
    fn native_06e3112f53b77f56(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_06e3112f53b77f56"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_06e3112f53b77f56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_06E3112F53B77F56,
        GROUP_NAME,
        "count_rust_pattern_06e3112f53b77f56"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_06e3112f53b77f56)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_06e3112f53b77f56)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_06e3112f53b77f56)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_06e3112f53b77f56)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_06e3112f53b77f56)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_06e3112f53b77f56)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_06e3112f53b77f56)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_06e3112f53b77f56)]
    #[bench::space_run(args = (8usize), setup = setup_rust_06e3112f53b77f56)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_06e3112f53b77f56)]
    #[bench::alternating(args = (10usize), setup = setup_rust_06e3112f53b77f56)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_06e3112f53b77f56)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_06e3112f53b77f56)]
    fn rust_06e3112f53b77f56(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_06e3112f53b77f56"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_06e3112f53b77f56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_06E3112F53B77F56,
        GROUP_NAME,
        "count_rust_pattern_06e3112f53b77f56"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_06e3112f53b77f56)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_06e3112f53b77f56)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_06e3112f53b77f56)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_06e3112f53b77f56)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_06e3112f53b77f56)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_06e3112f53b77f56)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_06e3112f53b77f56)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_06e3112f53b77f56)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_06e3112f53b77f56)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_06e3112f53b77f56)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_06e3112f53b77f56)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_06e3112f53b77f56)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_06e3112f53b77f56)]
    fn reference_06e3112f53b77f56(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_06e3112f53b77f56"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4b3f0ddc025dbd80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4B3F0DDC025DBD80,
        GROUP_NAME,
        "count_javascript_wc_4b3f0ddc025dbd80"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4b3f0ddc025dbd80)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4b3f0ddc025dbd80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4b3f0ddc025dbd80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4b3f0ddc025dbd80)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4b3f0ddc025dbd80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4b3f0ddc025dbd80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4b3f0ddc025dbd80)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4b3f0ddc025dbd80)]
    #[bench::space_run(args = (8usize), setup = setup_native_4b3f0ddc025dbd80)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4b3f0ddc025dbd80)]
    #[bench::alternating(args = (10usize), setup = setup_native_4b3f0ddc025dbd80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4b3f0ddc025dbd80)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4b3f0ddc025dbd80)]
    fn native_4b3f0ddc025dbd80(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4b3f0ddc025dbd80"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4b3f0ddc025dbd80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4B3F0DDC025DBD80, GROUP_NAME, "count_rust_wc_4b3f0ddc025dbd80")]
    #[bench::empty(args = (0usize), setup = setup_rust_4b3f0ddc025dbd80)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4b3f0ddc025dbd80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4b3f0ddc025dbd80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4b3f0ddc025dbd80)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4b3f0ddc025dbd80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4b3f0ddc025dbd80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4b3f0ddc025dbd80)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4b3f0ddc025dbd80)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4b3f0ddc025dbd80)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4b3f0ddc025dbd80)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4b3f0ddc025dbd80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4b3f0ddc025dbd80)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4b3f0ddc025dbd80)]
    fn rust_4b3f0ddc025dbd80(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4b3f0ddc025dbd80"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4b3f0ddc025dbd80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4B3F0DDC025DBD80,
        GROUP_NAME,
        "count_rust_wc_4b3f0ddc025dbd80"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4b3f0ddc025dbd80)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4b3f0ddc025dbd80)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4b3f0ddc025dbd80)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4b3f0ddc025dbd80)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4b3f0ddc025dbd80)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4b3f0ddc025dbd80)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4b3f0ddc025dbd80)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4b3f0ddc025dbd80)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4b3f0ddc025dbd80)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4b3f0ddc025dbd80)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4b3f0ddc025dbd80)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4b3f0ddc025dbd80)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4b3f0ddc025dbd80)]
    fn reference_4b3f0ddc025dbd80(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4b3f0ddc025dbd80"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5f020eac3118ed99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5F020EAC3118ED99,
        GROUP_NAME,
        "count_javascript_line_d_eval_line_5f020eac3118ed99"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5f020eac3118ed99)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5f020eac3118ed99)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5f020eac3118ed99)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5f020eac3118ed99)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5f020eac3118ed99)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5f020eac3118ed99)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5f020eac3118ed99)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5f020eac3118ed99)]
    #[bench::space_run(args = (8usize), setup = setup_native_5f020eac3118ed99)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5f020eac3118ed99)]
    #[bench::alternating(args = (10usize), setup = setup_native_5f020eac3118ed99)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5f020eac3118ed99)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5f020eac3118ed99)]
    fn native_5f020eac3118ed99(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5f020eac3118ed99"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5f020eac3118ed99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5F020EAC3118ED99,
        GROUP_NAME,
        "count_rust_line_d_eval_line_5f020eac3118ed99"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5f020eac3118ed99)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5f020eac3118ed99)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5f020eac3118ed99)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5f020eac3118ed99)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5f020eac3118ed99)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5f020eac3118ed99)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5f020eac3118ed99)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5f020eac3118ed99)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5f020eac3118ed99)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5f020eac3118ed99)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5f020eac3118ed99)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5f020eac3118ed99)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5f020eac3118ed99)]
    fn rust_5f020eac3118ed99(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5f020eac3118ed99"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5f020eac3118ed99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5F020EAC3118ED99,
        GROUP_NAME,
        "count_rust_line_d_eval_line_5f020eac3118ed99"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5f020eac3118ed99)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5f020eac3118ed99)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5f020eac3118ed99)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5f020eac3118ed99)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5f020eac3118ed99)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5f020eac3118ed99)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5f020eac3118ed99)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5f020eac3118ed99)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5f020eac3118ed99)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5f020eac3118ed99)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5f020eac3118ed99)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5f020eac3118ed99)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5f020eac3118ed99)]
    fn reference_5f020eac3118ed99(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5f020eac3118ed99"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d17f13249cbfc68f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D17F13249CBFC68F,
        GROUP_NAME,
        "count_javascript_w_s_tab_js_d17f13249cbfc68f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d17f13249cbfc68f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d17f13249cbfc68f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d17f13249cbfc68f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d17f13249cbfc68f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d17f13249cbfc68f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d17f13249cbfc68f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d17f13249cbfc68f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d17f13249cbfc68f)]
    #[bench::space_run(args = (8usize), setup = setup_native_d17f13249cbfc68f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d17f13249cbfc68f)]
    #[bench::alternating(args = (10usize), setup = setup_native_d17f13249cbfc68f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d17f13249cbfc68f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d17f13249cbfc68f)]
    fn native_d17f13249cbfc68f(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d17f13249cbfc68f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d17f13249cbfc68f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D17F13249CBFC68F,
        GROUP_NAME,
        "count_rust_w_s_tab_js_d17f13249cbfc68f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d17f13249cbfc68f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d17f13249cbfc68f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d17f13249cbfc68f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d17f13249cbfc68f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d17f13249cbfc68f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d17f13249cbfc68f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d17f13249cbfc68f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d17f13249cbfc68f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d17f13249cbfc68f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d17f13249cbfc68f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d17f13249cbfc68f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d17f13249cbfc68f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d17f13249cbfc68f)]
    fn rust_d17f13249cbfc68f(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d17f13249cbfc68f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d17f13249cbfc68f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D17F13249CBFC68F,
        GROUP_NAME,
        "count_rust_w_s_tab_js_d17f13249cbfc68f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d17f13249cbfc68f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d17f13249cbfc68f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d17f13249cbfc68f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d17f13249cbfc68f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d17f13249cbfc68f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d17f13249cbfc68f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d17f13249cbfc68f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d17f13249cbfc68f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d17f13249cbfc68f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d17f13249cbfc68f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d17f13249cbfc68f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d17f13249cbfc68f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d17f13249cbfc68f)]
    fn reference_d17f13249cbfc68f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d17f13249cbfc68f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_89dcc6eeb568d737(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_89DCC6EEB568D737,
        GROUP_NAME,
        "count_javascript_w_d_89dcc6eeb568d737"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_89dcc6eeb568d737)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_89dcc6eeb568d737)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_89dcc6eeb568d737)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_89dcc6eeb568d737)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_89dcc6eeb568d737)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_89dcc6eeb568d737)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_89dcc6eeb568d737)]
    #[bench::zero_run(args = (7usize), setup = setup_native_89dcc6eeb568d737)]
    #[bench::space_run(args = (8usize), setup = setup_native_89dcc6eeb568d737)]
    #[bench::newline_run(args = (9usize), setup = setup_native_89dcc6eeb568d737)]
    #[bench::alternating(args = (10usize), setup = setup_native_89dcc6eeb568d737)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_89dcc6eeb568d737)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_89dcc6eeb568d737)]
    fn native_89dcc6eeb568d737(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_89dcc6eeb568d737"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_89dcc6eeb568d737(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_89DCC6EEB568D737, GROUP_NAME, "count_rust_w_d_89dcc6eeb568d737")]
    #[bench::empty(args = (0usize), setup = setup_rust_89dcc6eeb568d737)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_89dcc6eeb568d737)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_89dcc6eeb568d737)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_89dcc6eeb568d737)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_89dcc6eeb568d737)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_89dcc6eeb568d737)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_89dcc6eeb568d737)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_89dcc6eeb568d737)]
    #[bench::space_run(args = (8usize), setup = setup_rust_89dcc6eeb568d737)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_89dcc6eeb568d737)]
    #[bench::alternating(args = (10usize), setup = setup_rust_89dcc6eeb568d737)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_89dcc6eeb568d737)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_89dcc6eeb568d737)]
    fn rust_89dcc6eeb568d737(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_89dcc6eeb568d737"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_89dcc6eeb568d737(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_89DCC6EEB568D737,
        GROUP_NAME,
        "count_rust_w_d_89dcc6eeb568d737"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_89dcc6eeb568d737)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_89dcc6eeb568d737)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_89dcc6eeb568d737)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_89dcc6eeb568d737)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_89dcc6eeb568d737)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_89dcc6eeb568d737)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_89dcc6eeb568d737)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_89dcc6eeb568d737)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_89dcc6eeb568d737)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_89dcc6eeb568d737)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_89dcc6eeb568d737)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_89dcc6eeb568d737)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_89dcc6eeb568d737)]
    fn reference_89dcc6eeb568d737(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_89dcc6eeb568d737"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2a2fcfd35c85491e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2A2FCFD35C85491E,
        GROUP_NAME,
        "count_javascript_w_2a2fcfd35c85491e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2a2fcfd35c85491e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2a2fcfd35c85491e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2a2fcfd35c85491e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2a2fcfd35c85491e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2a2fcfd35c85491e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2a2fcfd35c85491e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2a2fcfd35c85491e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2a2fcfd35c85491e)]
    #[bench::space_run(args = (8usize), setup = setup_native_2a2fcfd35c85491e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2a2fcfd35c85491e)]
    #[bench::alternating(args = (10usize), setup = setup_native_2a2fcfd35c85491e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2a2fcfd35c85491e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2a2fcfd35c85491e)]
    fn native_2a2fcfd35c85491e(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2a2fcfd35c85491e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2a2fcfd35c85491e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2A2FCFD35C85491E, GROUP_NAME, "count_rust_w_2a2fcfd35c85491e")]
    #[bench::empty(args = (0usize), setup = setup_rust_2a2fcfd35c85491e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2a2fcfd35c85491e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2a2fcfd35c85491e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2a2fcfd35c85491e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2a2fcfd35c85491e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2a2fcfd35c85491e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2a2fcfd35c85491e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2a2fcfd35c85491e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2a2fcfd35c85491e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2a2fcfd35c85491e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2a2fcfd35c85491e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2a2fcfd35c85491e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2a2fcfd35c85491e)]
    fn rust_2a2fcfd35c85491e(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2a2fcfd35c85491e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2a2fcfd35c85491e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2A2FCFD35C85491E,
        GROUP_NAME,
        "count_rust_w_2a2fcfd35c85491e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2a2fcfd35c85491e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2a2fcfd35c85491e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2a2fcfd35c85491e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2a2fcfd35c85491e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2a2fcfd35c85491e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2a2fcfd35c85491e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2a2fcfd35c85491e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2a2fcfd35c85491e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2a2fcfd35c85491e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2a2fcfd35c85491e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2a2fcfd35c85491e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2a2fcfd35c85491e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2a2fcfd35c85491e)]
    fn reference_2a2fcfd35c85491e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2a2fcfd35c85491e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0cd82f05fa4e36a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0CD82F05FA4E36A1,
        GROUP_NAME,
        "count_javascript_w_0cd82f05fa4e36a1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0cd82f05fa4e36a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0cd82f05fa4e36a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0cd82f05fa4e36a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0cd82f05fa4e36a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0cd82f05fa4e36a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0cd82f05fa4e36a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0cd82f05fa4e36a1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0cd82f05fa4e36a1)]
    #[bench::space_run(args = (8usize), setup = setup_native_0cd82f05fa4e36a1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0cd82f05fa4e36a1)]
    #[bench::alternating(args = (10usize), setup = setup_native_0cd82f05fa4e36a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0cd82f05fa4e36a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0cd82f05fa4e36a1)]
    fn native_0cd82f05fa4e36a1(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0cd82f05fa4e36a1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0cd82f05fa4e36a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0CD82F05FA4E36A1, GROUP_NAME, "count_rust_w_0cd82f05fa4e36a1")]
    #[bench::empty(args = (0usize), setup = setup_rust_0cd82f05fa4e36a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0cd82f05fa4e36a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0cd82f05fa4e36a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0cd82f05fa4e36a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0cd82f05fa4e36a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0cd82f05fa4e36a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0cd82f05fa4e36a1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0cd82f05fa4e36a1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0cd82f05fa4e36a1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0cd82f05fa4e36a1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0cd82f05fa4e36a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0cd82f05fa4e36a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0cd82f05fa4e36a1)]
    fn rust_0cd82f05fa4e36a1(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0cd82f05fa4e36a1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0cd82f05fa4e36a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0CD82F05FA4E36A1,
        GROUP_NAME,
        "count_rust_w_0cd82f05fa4e36a1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0cd82f05fa4e36a1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0cd82f05fa4e36a1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0cd82f05fa4e36a1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0cd82f05fa4e36a1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0cd82f05fa4e36a1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0cd82f05fa4e36a1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0cd82f05fa4e36a1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0cd82f05fa4e36a1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0cd82f05fa4e36a1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0cd82f05fa4e36a1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0cd82f05fa4e36a1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0cd82f05fa4e36a1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0cd82f05fa4e36a1)]
    fn reference_0cd82f05fa4e36a1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0cd82f05fa4e36a1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_25702db397593730(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_25702DB397593730,
        GROUP_NAME,
        "count_javascript_astro_asset_image_w_25702db397593730"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_25702db397593730)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_25702db397593730)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_25702db397593730)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_25702db397593730)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_25702db397593730)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_25702db397593730)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_25702db397593730)]
    #[bench::zero_run(args = (7usize), setup = setup_native_25702db397593730)]
    #[bench::space_run(args = (8usize), setup = setup_native_25702db397593730)]
    #[bench::newline_run(args = (9usize), setup = setup_native_25702db397593730)]
    #[bench::alternating(args = (10usize), setup = setup_native_25702db397593730)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_25702db397593730)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_25702db397593730)]
    fn native_25702db397593730(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_25702db397593730"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_25702db397593730(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_25702DB397593730,
        GROUP_NAME,
        "count_rust_astro_asset_image_w_25702db397593730"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_25702db397593730)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_25702db397593730)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_25702db397593730)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_25702db397593730)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_25702db397593730)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_25702db397593730)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_25702db397593730)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_25702db397593730)]
    #[bench::space_run(args = (8usize), setup = setup_rust_25702db397593730)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_25702db397593730)]
    #[bench::alternating(args = (10usize), setup = setup_rust_25702db397593730)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_25702db397593730)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_25702db397593730)]
    fn rust_25702db397593730(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_25702db397593730"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_25702db397593730(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_25702DB397593730,
        GROUP_NAME,
        "count_rust_astro_asset_image_w_25702db397593730"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_25702db397593730)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_25702db397593730)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_25702db397593730)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_25702db397593730)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_25702db397593730)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_25702db397593730)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_25702db397593730)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_25702db397593730)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_25702db397593730)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_25702db397593730)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_25702db397593730)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_25702db397593730)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_25702db397593730)]
    fn reference_25702db397593730(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_25702db397593730"
        );
        std::hint::black_box(result)
    }
    fn setup_native_13c5a0867ec89647(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_13C5A0867EC89647,
        GROUP_NAME,
        "count_javascript_s_readonly_s_attribute_13c5a0867ec89647"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_13c5a0867ec89647)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_13c5a0867ec89647)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_13c5a0867ec89647)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_13c5a0867ec89647)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_13c5a0867ec89647)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_13c5a0867ec89647)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_13c5a0867ec89647)]
    #[bench::zero_run(args = (7usize), setup = setup_native_13c5a0867ec89647)]
    #[bench::space_run(args = (8usize), setup = setup_native_13c5a0867ec89647)]
    #[bench::newline_run(args = (9usize), setup = setup_native_13c5a0867ec89647)]
    #[bench::alternating(args = (10usize), setup = setup_native_13c5a0867ec89647)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_13c5a0867ec89647)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_13c5a0867ec89647)]
    fn native_13c5a0867ec89647(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_13c5a0867ec89647"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_13c5a0867ec89647(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_13C5A0867EC89647,
        GROUP_NAME,
        "count_rust_s_readonly_s_attribute_13c5a0867ec89647"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_13c5a0867ec89647)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_13c5a0867ec89647)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_13c5a0867ec89647)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_13c5a0867ec89647)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_13c5a0867ec89647)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_13c5a0867ec89647)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_13c5a0867ec89647)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_13c5a0867ec89647)]
    #[bench::space_run(args = (8usize), setup = setup_rust_13c5a0867ec89647)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_13c5a0867ec89647)]
    #[bench::alternating(args = (10usize), setup = setup_rust_13c5a0867ec89647)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_13c5a0867ec89647)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_13c5a0867ec89647)]
    fn rust_13c5a0867ec89647(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_13c5a0867ec89647"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_13c5a0867ec89647(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_13C5A0867EC89647,
        GROUP_NAME,
        "count_rust_s_readonly_s_attribute_13c5a0867ec89647"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_13c5a0867ec89647)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_13c5a0867ec89647)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_13c5a0867ec89647)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_13c5a0867ec89647)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_13c5a0867ec89647)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_13c5a0867ec89647)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_13c5a0867ec89647)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_13c5a0867ec89647)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_13c5a0867ec89647)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_13c5a0867ec89647)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_13c5a0867ec89647)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_13c5a0867ec89647)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_13c5a0867ec89647)]
    fn reference_13c5a0867ec89647(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_13c5a0867ec89647"
        );
        std::hint::black_box(result)
    }
    fn setup_native_56ad6b7cef95a31c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_56AD6B7CEF95A31C,
        GROUP_NAME,
        "count_javascript_breaking_highlight_improveme_56ad6b7cef95a31c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_56ad6b7cef95a31c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_56ad6b7cef95a31c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_56ad6b7cef95a31c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_56ad6b7cef95a31c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_56ad6b7cef95a31c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_56ad6b7cef95a31c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_56ad6b7cef95a31c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_56ad6b7cef95a31c)]
    #[bench::space_run(args = (8usize), setup = setup_native_56ad6b7cef95a31c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_56ad6b7cef95a31c)]
    #[bench::alternating(args = (10usize), setup = setup_native_56ad6b7cef95a31c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_56ad6b7cef95a31c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_56ad6b7cef95a31c)]
    fn native_56ad6b7cef95a31c(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_56ad6b7cef95a31c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_56ad6b7cef95a31c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_56AD6B7CEF95A31C,
        GROUP_NAME,
        "count_rust_breaking_highlight_improveme_56ad6b7cef95a31c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_56ad6b7cef95a31c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_56ad6b7cef95a31c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_56ad6b7cef95a31c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_56ad6b7cef95a31c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_56ad6b7cef95a31c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_56ad6b7cef95a31c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_56ad6b7cef95a31c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_56ad6b7cef95a31c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_56ad6b7cef95a31c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_56ad6b7cef95a31c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_56ad6b7cef95a31c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_56ad6b7cef95a31c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_56ad6b7cef95a31c)]
    fn rust_56ad6b7cef95a31c(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_56ad6b7cef95a31c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_56ad6b7cef95a31c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_56AD6B7CEF95A31C,
        GROUP_NAME,
        "count_rust_breaking_highlight_improveme_56ad6b7cef95a31c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_56ad6b7cef95a31c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_56ad6b7cef95a31c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_56ad6b7cef95a31c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_56ad6b7cef95a31c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_56ad6b7cef95a31c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_56ad6b7cef95a31c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_56ad6b7cef95a31c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_56ad6b7cef95a31c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_56ad6b7cef95a31c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_56ad6b7cef95a31c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_56ad6b7cef95a31c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_56ad6b7cef95a31c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_56ad6b7cef95a31c)]
    fn reference_56ad6b7cef95a31c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_56ad6b7cef95a31c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_49c5daa68a8b347d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_49C5DAA68A8B347D,
        GROUP_NAME,
        "count_javascript_windows_d_d_d_49c5daa68a8b347d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_49c5daa68a8b347d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_49c5daa68a8b347d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_49c5daa68a8b347d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_49c5daa68a8b347d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_49c5daa68a8b347d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_49c5daa68a8b347d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_49c5daa68a8b347d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_49c5daa68a8b347d)]
    #[bench::space_run(args = (8usize), setup = setup_native_49c5daa68a8b347d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_49c5daa68a8b347d)]
    #[bench::alternating(args = (10usize), setup = setup_native_49c5daa68a8b347d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_49c5daa68a8b347d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_49c5daa68a8b347d)]
    fn native_49c5daa68a8b347d(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_49c5daa68a8b347d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_49c5daa68a8b347d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_49C5DAA68A8B347D,
        GROUP_NAME,
        "count_rust_windows_d_d_d_49c5daa68a8b347d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_49c5daa68a8b347d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_49c5daa68a8b347d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_49c5daa68a8b347d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_49c5daa68a8b347d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_49c5daa68a8b347d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_49c5daa68a8b347d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_49c5daa68a8b347d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_49c5daa68a8b347d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_49c5daa68a8b347d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_49c5daa68a8b347d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_49c5daa68a8b347d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_49c5daa68a8b347d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_49c5daa68a8b347d)]
    fn rust_49c5daa68a8b347d(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_49c5daa68a8b347d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_49c5daa68a8b347d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_49C5DAA68A8B347D,
        GROUP_NAME,
        "count_rust_windows_d_d_d_49c5daa68a8b347d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_49c5daa68a8b347d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_49c5daa68a8b347d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_49c5daa68a8b347d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_49c5daa68a8b347d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_49c5daa68a8b347d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_49c5daa68a8b347d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_49c5daa68a8b347d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_49c5daa68a8b347d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_49c5daa68a8b347d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_49c5daa68a8b347d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_49c5daa68a8b347d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_49c5daa68a8b347d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_49c5daa68a8b347d)]
    fn reference_49c5daa68a8b347d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_49c5daa68a8b347d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_72e3e0f5d94569b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_72E3E0F5D94569B7,
        GROUP_NAME,
        "count_javascript_import_s_url_s_72e3e0f5d94569b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_72e3e0f5d94569b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_72e3e0f5d94569b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_72e3e0f5d94569b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_72e3e0f5d94569b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_72e3e0f5d94569b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_72e3e0f5d94569b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_72e3e0f5d94569b7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_72e3e0f5d94569b7)]
    #[bench::space_run(args = (8usize), setup = setup_native_72e3e0f5d94569b7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_72e3e0f5d94569b7)]
    #[bench::alternating(args = (10usize), setup = setup_native_72e3e0f5d94569b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_72e3e0f5d94569b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_72e3e0f5d94569b7)]
    fn native_72e3e0f5d94569b7(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_72e3e0f5d94569b7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_72e3e0f5d94569b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_72E3E0F5D94569B7,
        GROUP_NAME,
        "count_rust_import_s_url_s_72e3e0f5d94569b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_72e3e0f5d94569b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_72e3e0f5d94569b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_72e3e0f5d94569b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_72e3e0f5d94569b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_72e3e0f5d94569b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_72e3e0f5d94569b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_72e3e0f5d94569b7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_72e3e0f5d94569b7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_72e3e0f5d94569b7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_72e3e0f5d94569b7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_72e3e0f5d94569b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_72e3e0f5d94569b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_72e3e0f5d94569b7)]
    fn rust_72e3e0f5d94569b7(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_72e3e0f5d94569b7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_72e3e0f5d94569b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_72E3E0F5D94569B7,
        GROUP_NAME,
        "count_rust_import_s_url_s_72e3e0f5d94569b7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_72e3e0f5d94569b7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_72e3e0f5d94569b7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_72e3e0f5d94569b7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_72e3e0f5d94569b7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_72e3e0f5d94569b7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_72e3e0f5d94569b7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_72e3e0f5d94569b7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_72e3e0f5d94569b7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_72e3e0f5d94569b7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_72e3e0f5d94569b7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_72e3e0f5d94569b7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_72e3e0f5d94569b7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_72e3e0f5d94569b7)]
    fn reference_72e3e0f5d94569b7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_72e3e0f5d94569b7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b52989e5cb60f787(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B52989E5CB60F787,
        GROUP_NAME,
        "count_javascript_node_js_v_d_b52989e5cb60f787"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b52989e5cb60f787)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b52989e5cb60f787)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b52989e5cb60f787)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b52989e5cb60f787)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b52989e5cb60f787)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b52989e5cb60f787)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b52989e5cb60f787)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b52989e5cb60f787)]
    #[bench::space_run(args = (8usize), setup = setup_native_b52989e5cb60f787)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b52989e5cb60f787)]
    #[bench::alternating(args = (10usize), setup = setup_native_b52989e5cb60f787)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b52989e5cb60f787)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b52989e5cb60f787)]
    fn native_b52989e5cb60f787(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b52989e5cb60f787"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b52989e5cb60f787(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B52989E5CB60F787,
        GROUP_NAME,
        "count_rust_node_js_v_d_b52989e5cb60f787"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b52989e5cb60f787)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b52989e5cb60f787)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b52989e5cb60f787)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b52989e5cb60f787)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b52989e5cb60f787)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b52989e5cb60f787)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b52989e5cb60f787)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b52989e5cb60f787)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b52989e5cb60f787)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b52989e5cb60f787)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b52989e5cb60f787)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b52989e5cb60f787)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b52989e5cb60f787)]
    fn rust_b52989e5cb60f787(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b52989e5cb60f787"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b52989e5cb60f787(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B52989E5CB60F787,
        GROUP_NAME,
        "count_rust_node_js_v_d_b52989e5cb60f787"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b52989e5cb60f787)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b52989e5cb60f787)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b52989e5cb60f787)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b52989e5cb60f787)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b52989e5cb60f787)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b52989e5cb60f787)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b52989e5cb60f787)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b52989e5cb60f787)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b52989e5cb60f787)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b52989e5cb60f787)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b52989e5cb60f787)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b52989e5cb60f787)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b52989e5cb60f787)]
    fn reference_b52989e5cb60f787(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b52989e5cb60f787"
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
                criterion::BenchmarkId::new(NATIVE_C2D73049B13B0A49.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c2d73049b13b0a49(regime);
                    bencher.iter(|| native_c2d73049b13b0a49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C2D73049B13B0A49.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c2d73049b13b0a49(regime);
                    bencher.iter(|| rust_c2d73049b13b0a49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C2D73049B13B0A49.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c2d73049b13b0a49(regime);
                    bencher.iter(|| reference_c2d73049b13b0a49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_28A7E707569E6266.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_28a7e707569e6266(regime);
                    bencher.iter(|| native_28a7e707569e6266(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_28A7E707569E6266.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_28a7e707569e6266(regime);
                    bencher.iter(|| rust_28a7e707569e6266(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_28A7E707569E6266.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_28a7e707569e6266(regime);
                    bencher.iter(|| reference_28a7e707569e6266(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_554D2EADC3FEA514.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_554d2eadc3fea514(regime);
                    bencher.iter(|| native_554d2eadc3fea514(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_554D2EADC3FEA514.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_554d2eadc3fea514(regime);
                    bencher.iter(|| rust_554d2eadc3fea514(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_554D2EADC3FEA514.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_554d2eadc3fea514(regime);
                    bencher.iter(|| reference_554d2eadc3fea514(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2DFEEEDD70ACCFDC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2dfeeedd70accfdc(regime);
                    bencher.iter(|| native_2dfeeedd70accfdc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2DFEEEDD70ACCFDC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2dfeeedd70accfdc(regime);
                    bencher.iter(|| rust_2dfeeedd70accfdc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2DFEEEDD70ACCFDC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2dfeeedd70accfdc(regime);
                    bencher.iter(|| reference_2dfeeedd70accfdc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_00B4140E83CB2598.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_00b4140e83cb2598(regime);
                    bencher.iter(|| native_00b4140e83cb2598(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_00B4140E83CB2598.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_00b4140e83cb2598(regime);
                    bencher.iter(|| rust_00b4140e83cb2598(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_00B4140E83CB2598.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_00b4140e83cb2598(regime);
                    bencher.iter(|| reference_00b4140e83cb2598(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_916D1FC50DBAF689.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_916d1fc50dbaf689(regime);
                    bencher.iter(|| native_916d1fc50dbaf689(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_916D1FC50DBAF689.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_916d1fc50dbaf689(regime);
                    bencher.iter(|| rust_916d1fc50dbaf689(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_916D1FC50DBAF689.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_916d1fc50dbaf689(regime);
                    bencher.iter(|| reference_916d1fc50dbaf689(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CB683EE932BB54C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cb683ee932bb54c0(regime);
                    bencher.iter(|| rust_cb683ee932bb54c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CB683EE932BB54C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cb683ee932bb54c0(regime);
                    bencher.iter(|| reference_cb683ee932bb54c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EDCC7FCBDE119D28.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_edcc7fcbde119d28(regime);
                    bencher.iter(|| native_edcc7fcbde119d28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EDCC7FCBDE119D28.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_edcc7fcbde119d28(regime);
                    bencher.iter(|| rust_edcc7fcbde119d28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EDCC7FCBDE119D28.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_edcc7fcbde119d28(regime);
                    bencher.iter(|| reference_edcc7fcbde119d28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CCA9283CD94E7482.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cca9283cd94e7482(regime);
                    bencher.iter(|| native_cca9283cd94e7482(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CCA9283CD94E7482.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cca9283cd94e7482(regime);
                    bencher.iter(|| rust_cca9283cd94e7482(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CCA9283CD94E7482.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cca9283cd94e7482(regime);
                    bencher.iter(|| reference_cca9283cd94e7482(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8EF7482B8C43083D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8ef7482b8c43083d(regime);
                    bencher.iter(|| native_8ef7482b8c43083d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8EF7482B8C43083D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8ef7482b8c43083d(regime);
                    bencher.iter(|| rust_8ef7482b8c43083d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8EF7482B8C43083D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8ef7482b8c43083d(regime);
                    bencher.iter(|| reference_8ef7482b8c43083d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8BEB38E3FE2537EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8beb38e3fe2537ee(regime);
                    bencher.iter(|| native_8beb38e3fe2537ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8BEB38E3FE2537EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8beb38e3fe2537ee(regime);
                    bencher.iter(|| rust_8beb38e3fe2537ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8BEB38E3FE2537EE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8beb38e3fe2537ee(regime);
                    bencher.iter(|| reference_8beb38e3fe2537ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F0FFA1BAA74DF900.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f0ffa1baa74df900(regime);
                    bencher.iter(|| native_f0ffa1baa74df900(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F0FFA1BAA74DF900.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f0ffa1baa74df900(regime);
                    bencher.iter(|| rust_f0ffa1baa74df900(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F0FFA1BAA74DF900.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f0ffa1baa74df900(regime);
                    bencher.iter(|| reference_f0ffa1baa74df900(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_395B452641B2D840.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_395b452641b2d840(regime);
                    bencher.iter(|| native_395b452641b2d840(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_395B452641B2D840.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_395b452641b2d840(regime);
                    bencher.iter(|| rust_395b452641b2d840(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_395B452641B2D840.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_395b452641b2d840(regime);
                    bencher.iter(|| reference_395b452641b2d840(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2C3360745C7135A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2c3360745c7135a1(regime);
                    bencher.iter(|| native_2c3360745c7135a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2C3360745C7135A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2c3360745c7135a1(regime);
                    bencher.iter(|| rust_2c3360745c7135a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2C3360745C7135A1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2c3360745c7135a1(regime);
                    bencher.iter(|| reference_2c3360745c7135a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A0B91E89EBCB3069.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a0b91e89ebcb3069(regime);
                    bencher.iter(|| native_a0b91e89ebcb3069(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A0B91E89EBCB3069.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a0b91e89ebcb3069(regime);
                    bencher.iter(|| rust_a0b91e89ebcb3069(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A0B91E89EBCB3069.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a0b91e89ebcb3069(regime);
                    bencher.iter(|| reference_a0b91e89ebcb3069(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6334B5FB2EEA9906.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6334b5fb2eea9906(regime);
                    bencher.iter(|| native_6334b5fb2eea9906(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6334B5FB2EEA9906.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6334b5fb2eea9906(regime);
                    bencher.iter(|| rust_6334b5fb2eea9906(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6334B5FB2EEA9906.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6334b5fb2eea9906(regime);
                    bencher.iter(|| reference_6334b5fb2eea9906(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CED20A9FAFB13C52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ced20a9fafb13c52(regime);
                    bencher.iter(|| native_ced20a9fafb13c52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CED20A9FAFB13C52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ced20a9fafb13c52(regime);
                    bencher.iter(|| rust_ced20a9fafb13c52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CED20A9FAFB13C52.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ced20a9fafb13c52(regime);
                    bencher.iter(|| reference_ced20a9fafb13c52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_30480D3C723CFC5E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_30480d3c723cfc5e(regime);
                    bencher.iter(|| native_30480d3c723cfc5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_30480D3C723CFC5E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_30480d3c723cfc5e(regime);
                    bencher.iter(|| rust_30480d3c723cfc5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_30480D3C723CFC5E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_30480d3c723cfc5e(regime);
                    bencher.iter(|| reference_30480d3c723cfc5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7BFB0F50E8A1BA94.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7bfb0f50e8a1ba94(regime);
                    bencher.iter(|| native_7bfb0f50e8a1ba94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7BFB0F50E8A1BA94.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7bfb0f50e8a1ba94(regime);
                    bencher.iter(|| rust_7bfb0f50e8a1ba94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7BFB0F50E8A1BA94.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7bfb0f50e8a1ba94(regime);
                    bencher.iter(|| reference_7bfb0f50e8a1ba94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_06E3112F53B77F56.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_06e3112f53b77f56(regime);
                    bencher.iter(|| native_06e3112f53b77f56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_06E3112F53B77F56.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_06e3112f53b77f56(regime);
                    bencher.iter(|| rust_06e3112f53b77f56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_06E3112F53B77F56.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_06e3112f53b77f56(regime);
                    bencher.iter(|| reference_06e3112f53b77f56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4B3F0DDC025DBD80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4b3f0ddc025dbd80(regime);
                    bencher.iter(|| native_4b3f0ddc025dbd80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4B3F0DDC025DBD80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4b3f0ddc025dbd80(regime);
                    bencher.iter(|| rust_4b3f0ddc025dbd80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4B3F0DDC025DBD80.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4b3f0ddc025dbd80(regime);
                    bencher.iter(|| reference_4b3f0ddc025dbd80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5F020EAC3118ED99.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5f020eac3118ed99(regime);
                    bencher.iter(|| native_5f020eac3118ed99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5F020EAC3118ED99.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5f020eac3118ed99(regime);
                    bencher.iter(|| rust_5f020eac3118ed99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5F020EAC3118ED99.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5f020eac3118ed99(regime);
                    bencher.iter(|| reference_5f020eac3118ed99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D17F13249CBFC68F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d17f13249cbfc68f(regime);
                    bencher.iter(|| native_d17f13249cbfc68f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D17F13249CBFC68F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d17f13249cbfc68f(regime);
                    bencher.iter(|| rust_d17f13249cbfc68f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D17F13249CBFC68F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d17f13249cbfc68f(regime);
                    bencher.iter(|| reference_d17f13249cbfc68f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_89DCC6EEB568D737.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_89dcc6eeb568d737(regime);
                    bencher.iter(|| native_89dcc6eeb568d737(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_89DCC6EEB568D737.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_89dcc6eeb568d737(regime);
                    bencher.iter(|| rust_89dcc6eeb568d737(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_89DCC6EEB568D737.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_89dcc6eeb568d737(regime);
                    bencher.iter(|| reference_89dcc6eeb568d737(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2A2FCFD35C85491E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2a2fcfd35c85491e(regime);
                    bencher.iter(|| native_2a2fcfd35c85491e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2A2FCFD35C85491E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2a2fcfd35c85491e(regime);
                    bencher.iter(|| rust_2a2fcfd35c85491e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2A2FCFD35C85491E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2a2fcfd35c85491e(regime);
                    bencher.iter(|| reference_2a2fcfd35c85491e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0CD82F05FA4E36A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0cd82f05fa4e36a1(regime);
                    bencher.iter(|| native_0cd82f05fa4e36a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0CD82F05FA4E36A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0cd82f05fa4e36a1(regime);
                    bencher.iter(|| rust_0cd82f05fa4e36a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0CD82F05FA4E36A1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0cd82f05fa4e36a1(regime);
                    bencher.iter(|| reference_0cd82f05fa4e36a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_25702DB397593730.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_25702db397593730(regime);
                    bencher.iter(|| native_25702db397593730(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_25702DB397593730.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_25702db397593730(regime);
                    bencher.iter(|| rust_25702db397593730(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_25702DB397593730.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_25702db397593730(regime);
                    bencher.iter(|| reference_25702db397593730(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_13C5A0867EC89647.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_13c5a0867ec89647(regime);
                    bencher.iter(|| native_13c5a0867ec89647(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_13C5A0867EC89647.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_13c5a0867ec89647(regime);
                    bencher.iter(|| rust_13c5a0867ec89647(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_13C5A0867EC89647.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_13c5a0867ec89647(regime);
                    bencher.iter(|| reference_13c5a0867ec89647(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_56AD6B7CEF95A31C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_56ad6b7cef95a31c(regime);
                    bencher.iter(|| native_56ad6b7cef95a31c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_56AD6B7CEF95A31C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_56ad6b7cef95a31c(regime);
                    bencher.iter(|| rust_56ad6b7cef95a31c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_56AD6B7CEF95A31C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_56ad6b7cef95a31c(regime);
                    bencher.iter(|| reference_56ad6b7cef95a31c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_49C5DAA68A8B347D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_49c5daa68a8b347d(regime);
                    bencher.iter(|| native_49c5daa68a8b347d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_49C5DAA68A8B347D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_49c5daa68a8b347d(regime);
                    bencher.iter(|| rust_49c5daa68a8b347d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_49C5DAA68A8B347D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_49c5daa68a8b347d(regime);
                    bencher.iter(|| reference_49c5daa68a8b347d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_72E3E0F5D94569B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_72e3e0f5d94569b7(regime);
                    bencher.iter(|| native_72e3e0f5d94569b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_72E3E0F5D94569B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_72e3e0f5d94569b7(regime);
                    bencher.iter(|| rust_72e3e0f5d94569b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_72E3E0F5D94569B7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_72e3e0f5d94569b7(regime);
                    bencher.iter(|| reference_72e3e0f5d94569b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B52989E5CB60F787.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b52989e5cb60f787(regime);
                    bencher.iter(|| native_b52989e5cb60f787(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B52989E5CB60F787.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b52989e5cb60f787(regime);
                    bencher.iter(|| rust_b52989e5cb60f787(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B52989E5CB60F787.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b52989e5cb60f787(regime);
                    bencher.iter(|| reference_b52989e5cb60f787(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_C2D73049B13B0A49 , RUST_C2D73049B13B0A49 , REFERENCE_C2D73049B13B0A49 , NATIVE_28A7E707569E6266 , RUST_28A7E707569E6266 , REFERENCE_28A7E707569E6266 , NATIVE_554D2EADC3FEA514 , RUST_554D2EADC3FEA514 , REFERENCE_554D2EADC3FEA514 , NATIVE_2DFEEEDD70ACCFDC , RUST_2DFEEEDD70ACCFDC , REFERENCE_2DFEEEDD70ACCFDC , NATIVE_00B4140E83CB2598 , RUST_00B4140E83CB2598 , REFERENCE_00B4140E83CB2598 , NATIVE_916D1FC50DBAF689 , RUST_916D1FC50DBAF689 , REFERENCE_916D1FC50DBAF689 , RUST_CB683EE932BB54C0 , REFERENCE_CB683EE932BB54C0 , NATIVE_EDCC7FCBDE119D28 , RUST_EDCC7FCBDE119D28 , REFERENCE_EDCC7FCBDE119D28 , NATIVE_CCA9283CD94E7482 , RUST_CCA9283CD94E7482 , REFERENCE_CCA9283CD94E7482 , NATIVE_8EF7482B8C43083D , RUST_8EF7482B8C43083D , REFERENCE_8EF7482B8C43083D , NATIVE_8BEB38E3FE2537EE , RUST_8BEB38E3FE2537EE , REFERENCE_8BEB38E3FE2537EE , NATIVE_F0FFA1BAA74DF900 , RUST_F0FFA1BAA74DF900 , REFERENCE_F0FFA1BAA74DF900 , NATIVE_395B452641B2D840 , RUST_395B452641B2D840 , REFERENCE_395B452641B2D840 , NATIVE_2C3360745C7135A1 , RUST_2C3360745C7135A1 , REFERENCE_2C3360745C7135A1 , NATIVE_A0B91E89EBCB3069 , RUST_A0B91E89EBCB3069 , REFERENCE_A0B91E89EBCB3069 , NATIVE_6334B5FB2EEA9906 , RUST_6334B5FB2EEA9906 , REFERENCE_6334B5FB2EEA9906 , NATIVE_CED20A9FAFB13C52 , RUST_CED20A9FAFB13C52 , REFERENCE_CED20A9FAFB13C52 , NATIVE_30480D3C723CFC5E , RUST_30480D3C723CFC5E , REFERENCE_30480D3C723CFC5E , NATIVE_7BFB0F50E8A1BA94 , RUST_7BFB0F50E8A1BA94 , REFERENCE_7BFB0F50E8A1BA94 , NATIVE_06E3112F53B77F56 , RUST_06E3112F53B77F56 , REFERENCE_06E3112F53B77F56 , NATIVE_4B3F0DDC025DBD80 , RUST_4B3F0DDC025DBD80 , REFERENCE_4B3F0DDC025DBD80 , NATIVE_5F020EAC3118ED99 , RUST_5F020EAC3118ED99 , REFERENCE_5F020EAC3118ED99 , NATIVE_D17F13249CBFC68F , RUST_D17F13249CBFC68F , REFERENCE_D17F13249CBFC68F , NATIVE_89DCC6EEB568D737 , RUST_89DCC6EEB568D737 , REFERENCE_89DCC6EEB568D737 , NATIVE_2A2FCFD35C85491E , RUST_2A2FCFD35C85491E , REFERENCE_2A2FCFD35C85491E , NATIVE_0CD82F05FA4E36A1 , RUST_0CD82F05FA4E36A1 , REFERENCE_0CD82F05FA4E36A1 , NATIVE_25702DB397593730 , RUST_25702DB397593730 , REFERENCE_25702DB397593730 , NATIVE_13C5A0867EC89647 , RUST_13C5A0867EC89647 , REFERENCE_13C5A0867EC89647 , NATIVE_56AD6B7CEF95A31C , RUST_56AD6B7CEF95A31C , REFERENCE_56AD6B7CEF95A31C , NATIVE_49C5DAA68A8B347D , RUST_49C5DAA68A8B347D , REFERENCE_49C5DAA68A8B347D , NATIVE_72E3E0F5D94569B7 , RUST_72E3E0F5D94569B7 , REFERENCE_72E3E0F5D94569B7 , NATIVE_B52989E5CB60F787 , RUST_B52989E5CB60F787 , REFERENCE_B52989E5CB60F787] , } , } ,);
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
