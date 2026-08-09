//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_alternation_unicode_anchored_000";
regexity::regex!(
    Native0,
    "(^[^a-zA-Z_$]|[^a-zA-Z0-9_$])",
    dialect = JavaScript
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(^[^a-zA-Z_$]|[^a-zA-Z0-9_$])", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(\"[^\"]*\"|\"[^\"]*$|\\S+)", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(\"[^\"]*\"|\"[^\"]*$|\\S+)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(\\.[^.]+)(\\?|$)", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(\\.[^.]+)(\\?|$)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "( {2,})(?: [+*{?]|[^+*{?]|$)",
    dialect = JavaScript
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "( {2,})(?: [+*{?]|[^+*{?]|$)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "(__e\\(.*?\\)|\\b__t\\)) \\+\\n'';",
    dialect = JavaScript
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(__e\\(.*?\\)|\\b__t\\)) \\+\\n'';", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(^|\\s+)\\/\\/([^\\n\\r]*)", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(^|\\s+)\\/\\/([^\\n\\r]*)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "(^|[^\\\\])(\\\\\\\\)*([\"'`])",
    dialect = JavaScript
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(^|[^\\\\])(\\\\\\\\)*([\"'`])", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "(^|[^\\\\])(\\\\\\\\)*\\\\(['\"`])",
    dialect = JavaScript
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(^|[^\\\\])(\\\\\\\\)*\\\\(['\"`])", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(^|[^\\w./-])#(\\d+)", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(^|[^\\w./-])#(\\d+)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "(^|\\W)webpack[A-Z][A-Za-z]+:",
    dialect = JavaScript
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "(^|\\W)webpack[A-Z][A-Za-z]+:", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "(^|\\/)([^/]*(?:\\?|$))", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "(^|\\/)([^/]*(?:\\?|$))", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "(^|\\/)[^/]+?@", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "(^|\\/)[^/]+?@", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "(^|\\/)[^/]*$", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "(^|\\/)[^/]*$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "(\\\\+|^|.)(\\*+|_+)($|.)", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "(\\\\+|^|.)(\\*+|_+)($|.)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "(!|^)[^!]*$", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "(!|^)[^!]*$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "(@rollup\\/plugin-|rollup-plugin-)(.+)$",
    dialect = JavaScript
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "(@rollup\\/plugin-|rollup-plugin-)(.+)$",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "(\\.tar\\.gz|\\.tgz|\\/[^.]+)$",
    dialect = JavaScript
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "(\\.tar\\.gz|\\.tgz|\\/[^.]+)$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^([+-]?(?:\\d+\\.?\\d*|\\.\\d+))(%?)$",
    dialect = JavaScript
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^([+-]?(?:\\d+\\.?\\d*|\\.\\d+))(%?)$",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^([+-]?(?:\\d+\\.?\\d*|\\.\\d+))(?:deg)?$",
    dialect = JavaScript
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^([+-]?(?:\\d+\\.?\\d*|\\.\\d+))(?:deg)?$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^(-?(?:\\d+\\.?\\d*|\\.\\d+))([a-z%]*)$",
    dialect = JavaScript
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "^(-?(?:\\d+\\.?\\d*|\\.\\d+))([a-z%]*)$",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^(@[^@/]+)(@|$)", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^(@[^@/]+)(@|$)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "^(git(?:\\+(?:https|ssh))?:\\/\\/.*(?:\\.git)?)#(.*)$",
    dialect = JavaScript
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "^(git(?:\\+(?:https|ssh))?:\\/\\/.*(?:\\.git)?)#(.*)$",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^(.+)\\/(0|[1-9]\\d{0,2})$", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^(.+)\\/(0|[1-9]\\d{0,2})$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^(.*)-(expected|actual|diff)\\.png$",
    dialect = JavaScript
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^(.*)-(expected|actual|diff)\\.png$",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^([^.]*)(?:\\.(.+)|)", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^([^.]*)(?:\\.(.+)|)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^((-?\\d)|--)", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^((-?\\d)|--)", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^(\\{%.*?%\\}|\\{\\{.*?\\}\\})",
    dialect = JavaScript
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^(\\{%.*?%\\}|\\{\\{.*?\\}\\})", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^(vscode-.*-languageservice|jsonc-parser)",
    dialect = JavaScript
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^(vscode-.*-languageservice|jsonc-parser)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "^(HTML\\w*Collection|NodeList)$",
    dialect = JavaScript
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^(HTML\\w*Collection|NodeList)$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^(-|1.|\\*) ", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^(-|1.|\\*) ", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^(-|--)[^-]", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^(-|--)[^-]", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^(min|max)-(.+)$", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^(min|max)-(.+)$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2904usize,
        id: "748e043196f898b4",
        pattern: "(^[^a-zA-Z_$]|[^a-zA-Z0-9_$])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/patterns.js",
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
        index: 505usize,
        id: "013baf8126fdf620",
        pattern: "(\"[^\"]*\"|\"[^\"]*$|\\S+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/html-reporter/src/filter.ts",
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
        index: 2620usize,
        id: "4e94c44ce45377a9",
        pattern: "(\\.[^.]+)(\\?|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/NormalModuleFactory.js",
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
        index: 497usize,
        id: "35f531b660e66f70",
        pattern: "( {2,})(?: [+*{?]|[^+*{?]|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-regex-spaces.js",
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
        index: 2981usize,
        id: "7a2f0c4db5e7ae66",
        pattern: "(__e\\(.*?\\)|\\b__t\\)) \\+\\n'';",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lodash.js",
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
        index: 2976usize,
        id: "58ae9c26be1acf81",
        pattern: "(^|\\s+)\\/\\/([^\\n\\r]*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-docblock/src/index.ts",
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
        index: 2944usize,
        id: "8aef7557127e2c37",
        pattern: "(^|[^\\\\])(\\\\\\\\)*([\"'`])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/stringUtils.ts",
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
        index: 2945usize,
        id: "267b7c21c839c0a5",
        pattern: "(^|[^\\\\])(\\\\\\\\)*\\\\(['\"`])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/stringUtils.ts",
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
        index: 2950usize,
        id: "370afa1c0ec47790",
        pattern: "(^|[^\\w./-])#(\\d+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/.husky/reject-bare-issue-refs.mjs",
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
        index: 2964usize,
        id: "fbf30aa549c997ed",
        pattern: "(^|\\W)webpack[A-Z][A-Za-z]+:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/util/magicComment.js",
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
        index: 2957usize,
        id: "053c1e3148ee47fc",
        pattern: "(^|\\/)([^/]*(?:\\?|$))",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/config/defaults.js",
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
        index: 2959usize,
        id: "ac316ed414b27024",
        pattern: "(^|\\/)[^/]+?@",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/rollupLicensePlugin.ts",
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
        index: 2958usize,
        id: "73f7df4e2b968c84",
        pattern: "(^|\\/)[^/]*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/arborist/lib/shrinkwrap.js",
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
        index: 2700usize,
        id: "b6602d519f01b9e6",
        pattern: "(\\\\+|^|.)(\\*+|_+)($|.)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-markdown/print/word.js",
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
        index: 500usize,
        id: "746aba168b9819f6",
        pattern: "(!|^)[^!]*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/Compilation.js",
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
        index: 1789usize,
        id: "0fe764e981c2488e",
        pattern: "(@rollup\\/plugin-|rollup-plugin-)(.+)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/cli/run/commandPlugins.ts",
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
        index: 2631usize,
        id: "0b8bfbb9a688669f",
        pattern: "(\\.tar\\.gz|\\.tgz|\\/[^.]+)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-http/sources/urlUtils.ts",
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
        index: 9622usize,
        id: "05fff2a8951c28f1",
        pattern: "^([+-]?(?:\\d+\\.?\\d*|\\.\\d+))(%?)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 9623usize,
        id: "e70be35d1eca2035",
        pattern: "^([+-]?(?:\\d+\\.?\\d*|\\.\\d+))(?:deg)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 8827usize,
        id: "5ed75894d081df0f",
        pattern: "^(-?(?:\\d+\\.?\\d*|\\.\\d+))([a-z%]*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 9520usize,
        id: "a39f3e6fb1899c1b",
        pattern: "^(@[^@/]+)(@|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-dlx/sources/commands/create.ts",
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
        index: 10149usize,
        id: "eca3413dc3fafa72",
        pattern: "^(git(?:\\+(?:https|ssh))?:\\/\\/.*(?:\\.git)?)#(.*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-core/sources/LegacyMigrationResolver.ts",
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
        index: 8920usize,
        id: "018bc072b798724c",
        pattern: "^(.+)\\/(0|[1-9]\\d{0,2})$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/helpers/shouldBypassProxy.js",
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
        index: 8847usize,
        id: "91b103fc8521c18e",
        pattern: "^(.*)-(expected|actual|diff)\\.png$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/trace-viewer/src/ui/attachmentsTab.tsx",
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
        index: 9772usize,
        id: "7a0d20d7c408d9a4",
        pattern: "^([^.]*)(?:\\.(.+)|)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/event.js",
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
        index: 8759usize,
        id: "3913b8d542ded529",
        pattern: "^((-?\\d)|--)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/dependencies/CssIcssExportDependency.js",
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
        index: 10092usize,
        id: "901178f7384d04b2",
        pattern: "^(\\{%.*?%\\}|\\{\\{.*?\\}\\})",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-markdown/parse/unified-plugins/liquid.js",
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
        index: 10283usize,
        id: "91132cabc818b7ec",
        pattern: "^(vscode-.*-languageservice|jsonc-parser)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/language-tools/vscode/scripts/build.mjs",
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
        index: 9560usize,
        id: "e96a9b2503fbac0c",
        pattern: "^(HTML\\w*Collection|NodeList)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/pretty-format/src/plugins/DOMCollection.ts",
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
        index: 8837usize,
        id: "14b3c0ec77e6dffc",
        pattern: "^(-|1.|\\*) ",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/markdown.js",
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
        index: 8835usize,
        id: "6f0d88fe1e352600",
        pattern: "^(-|--)[^-]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/tools/cli-client/minimist.ts",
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
        index: 10228usize,
        id: "69c9280ad31d5b71",
        pattern: "^(min|max)-(.+)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
    fn setup_rust_748e043196f898b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_748E043196F898B4,
        GROUP_NAME,
        "count_rust_a_za_z_a_748e043196f898b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_748e043196f898b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_748e043196f898b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_748e043196f898b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_748e043196f898b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_748e043196f898b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_748e043196f898b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_748e043196f898b4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_748e043196f898b4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_748e043196f898b4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_748e043196f898b4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_748e043196f898b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_748e043196f898b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_748e043196f898b4)]
    fn rust_748e043196f898b4(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_748e043196f898b4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_748e043196f898b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_748E043196F898B4,
        GROUP_NAME,
        "count_rust_a_za_z_a_748e043196f898b4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_748e043196f898b4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_748e043196f898b4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_748e043196f898b4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_748e043196f898b4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_748e043196f898b4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_748e043196f898b4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_748e043196f898b4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_748e043196f898b4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_748e043196f898b4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_748e043196f898b4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_748e043196f898b4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_748e043196f898b4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_748e043196f898b4)]
    fn reference_748e043196f898b4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_748e043196f898b4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_013baf8126fdf620(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_013BAF8126FDF620,
        GROUP_NAME,
        "count_javascript_s_013baf8126fdf620"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_013baf8126fdf620)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_013baf8126fdf620)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_013baf8126fdf620)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_013baf8126fdf620)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_013baf8126fdf620)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_013baf8126fdf620)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_013baf8126fdf620)]
    #[bench::zero_run(args = (7usize), setup = setup_native_013baf8126fdf620)]
    #[bench::space_run(args = (8usize), setup = setup_native_013baf8126fdf620)]
    #[bench::newline_run(args = (9usize), setup = setup_native_013baf8126fdf620)]
    #[bench::alternating(args = (10usize), setup = setup_native_013baf8126fdf620)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_013baf8126fdf620)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_013baf8126fdf620)]
    fn native_013baf8126fdf620(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_013baf8126fdf620"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_013baf8126fdf620(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_013BAF8126FDF620, GROUP_NAME, "count_rust_s_013baf8126fdf620")]
    #[bench::empty(args = (0usize), setup = setup_rust_013baf8126fdf620)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_013baf8126fdf620)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_013baf8126fdf620)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_013baf8126fdf620)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_013baf8126fdf620)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_013baf8126fdf620)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_013baf8126fdf620)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_013baf8126fdf620)]
    #[bench::space_run(args = (8usize), setup = setup_rust_013baf8126fdf620)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_013baf8126fdf620)]
    #[bench::alternating(args = (10usize), setup = setup_rust_013baf8126fdf620)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_013baf8126fdf620)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_013baf8126fdf620)]
    fn rust_013baf8126fdf620(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_013baf8126fdf620"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_013baf8126fdf620(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_013BAF8126FDF620,
        GROUP_NAME,
        "count_rust_s_013baf8126fdf620"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_013baf8126fdf620)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_013baf8126fdf620)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_013baf8126fdf620)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_013baf8126fdf620)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_013baf8126fdf620)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_013baf8126fdf620)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_013baf8126fdf620)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_013baf8126fdf620)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_013baf8126fdf620)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_013baf8126fdf620)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_013baf8126fdf620)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_013baf8126fdf620)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_013baf8126fdf620)]
    fn reference_013baf8126fdf620(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_013baf8126fdf620"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4e94c44ce45377a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4E94C44CE45377A9,
        GROUP_NAME,
        "count_rust_pattern_4e94c44ce45377a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4e94c44ce45377a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4e94c44ce45377a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4e94c44ce45377a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4e94c44ce45377a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4e94c44ce45377a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4e94c44ce45377a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4e94c44ce45377a9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4e94c44ce45377a9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4e94c44ce45377a9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4e94c44ce45377a9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4e94c44ce45377a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4e94c44ce45377a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4e94c44ce45377a9)]
    fn rust_4e94c44ce45377a9(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4e94c44ce45377a9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4e94c44ce45377a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4E94C44CE45377A9,
        GROUP_NAME,
        "count_rust_pattern_4e94c44ce45377a9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4e94c44ce45377a9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4e94c44ce45377a9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4e94c44ce45377a9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4e94c44ce45377a9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4e94c44ce45377a9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4e94c44ce45377a9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4e94c44ce45377a9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4e94c44ce45377a9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4e94c44ce45377a9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4e94c44ce45377a9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4e94c44ce45377a9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4e94c44ce45377a9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4e94c44ce45377a9)]
    fn reference_4e94c44ce45377a9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4e94c44ce45377a9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_35f531b660e66f70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_35F531B660E66F70, GROUP_NAME, "count_rust_2_35f531b660e66f70")]
    #[bench::empty(args = (0usize), setup = setup_rust_35f531b660e66f70)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_35f531b660e66f70)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_35f531b660e66f70)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_35f531b660e66f70)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_35f531b660e66f70)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_35f531b660e66f70)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_35f531b660e66f70)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_35f531b660e66f70)]
    #[bench::space_run(args = (8usize), setup = setup_rust_35f531b660e66f70)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_35f531b660e66f70)]
    #[bench::alternating(args = (10usize), setup = setup_rust_35f531b660e66f70)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_35f531b660e66f70)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_35f531b660e66f70)]
    fn rust_35f531b660e66f70(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_35f531b660e66f70"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_35f531b660e66f70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_35F531B660E66F70,
        GROUP_NAME,
        "count_rust_2_35f531b660e66f70"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_35f531b660e66f70)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_35f531b660e66f70)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_35f531b660e66f70)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_35f531b660e66f70)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_35f531b660e66f70)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_35f531b660e66f70)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_35f531b660e66f70)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_35f531b660e66f70)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_35f531b660e66f70)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_35f531b660e66f70)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_35f531b660e66f70)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_35f531b660e66f70)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_35f531b660e66f70)]
    fn reference_35f531b660e66f70(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_35f531b660e66f70"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7a2f0c4db5e7ae66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7A2F0C4DB5E7AE66,
        GROUP_NAME,
        "count_javascript_e_b_t_n_7a2f0c4db5e7ae66"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7a2f0c4db5e7ae66)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7a2f0c4db5e7ae66)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7a2f0c4db5e7ae66)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7a2f0c4db5e7ae66)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7a2f0c4db5e7ae66)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7a2f0c4db5e7ae66)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7a2f0c4db5e7ae66)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7a2f0c4db5e7ae66)]
    #[bench::space_run(args = (8usize), setup = setup_native_7a2f0c4db5e7ae66)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7a2f0c4db5e7ae66)]
    #[bench::alternating(args = (10usize), setup = setup_native_7a2f0c4db5e7ae66)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7a2f0c4db5e7ae66)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7a2f0c4db5e7ae66)]
    fn native_7a2f0c4db5e7ae66(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7a2f0c4db5e7ae66"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a2f0c4db5e7ae66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7A2F0C4DB5E7AE66,
        GROUP_NAME,
        "count_rust_e_b_t_n_7a2f0c4db5e7ae66"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7a2f0c4db5e7ae66)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a2f0c4db5e7ae66)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a2f0c4db5e7ae66)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a2f0c4db5e7ae66)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a2f0c4db5e7ae66)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a2f0c4db5e7ae66)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a2f0c4db5e7ae66)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a2f0c4db5e7ae66)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a2f0c4db5e7ae66)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a2f0c4db5e7ae66)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a2f0c4db5e7ae66)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a2f0c4db5e7ae66)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a2f0c4db5e7ae66)]
    fn rust_7a2f0c4db5e7ae66(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a2f0c4db5e7ae66"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a2f0c4db5e7ae66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A2F0C4DB5E7AE66,
        GROUP_NAME,
        "count_rust_e_b_t_n_7a2f0c4db5e7ae66"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a2f0c4db5e7ae66)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a2f0c4db5e7ae66)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a2f0c4db5e7ae66)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a2f0c4db5e7ae66)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a2f0c4db5e7ae66)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a2f0c4db5e7ae66)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a2f0c4db5e7ae66)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a2f0c4db5e7ae66)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a2f0c4db5e7ae66)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a2f0c4db5e7ae66)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a2f0c4db5e7ae66)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a2f0c4db5e7ae66)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a2f0c4db5e7ae66)]
    fn reference_7a2f0c4db5e7ae66(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a2f0c4db5e7ae66"
        );
        std::hint::black_box(result)
    }
    fn setup_native_58ae9c26be1acf81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_58AE9C26BE1ACF81,
        GROUP_NAME,
        "count_javascript_s_n_r_58ae9c26be1acf81"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_58ae9c26be1acf81)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_58ae9c26be1acf81)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_58ae9c26be1acf81)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_58ae9c26be1acf81)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_58ae9c26be1acf81)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_58ae9c26be1acf81)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_58ae9c26be1acf81)]
    #[bench::zero_run(args = (7usize), setup = setup_native_58ae9c26be1acf81)]
    #[bench::space_run(args = (8usize), setup = setup_native_58ae9c26be1acf81)]
    #[bench::newline_run(args = (9usize), setup = setup_native_58ae9c26be1acf81)]
    #[bench::alternating(args = (10usize), setup = setup_native_58ae9c26be1acf81)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_58ae9c26be1acf81)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_58ae9c26be1acf81)]
    fn native_58ae9c26be1acf81(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_58ae9c26be1acf81"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_58ae9c26be1acf81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_58AE9C26BE1ACF81, GROUP_NAME, "count_rust_s_n_r_58ae9c26be1acf81")]
    #[bench::empty(args = (0usize), setup = setup_rust_58ae9c26be1acf81)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_58ae9c26be1acf81)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_58ae9c26be1acf81)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_58ae9c26be1acf81)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_58ae9c26be1acf81)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_58ae9c26be1acf81)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_58ae9c26be1acf81)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_58ae9c26be1acf81)]
    #[bench::space_run(args = (8usize), setup = setup_rust_58ae9c26be1acf81)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_58ae9c26be1acf81)]
    #[bench::alternating(args = (10usize), setup = setup_rust_58ae9c26be1acf81)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_58ae9c26be1acf81)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_58ae9c26be1acf81)]
    fn rust_58ae9c26be1acf81(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_58ae9c26be1acf81"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_58ae9c26be1acf81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_58AE9C26BE1ACF81,
        GROUP_NAME,
        "count_rust_s_n_r_58ae9c26be1acf81"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_58ae9c26be1acf81)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_58ae9c26be1acf81)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_58ae9c26be1acf81)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_58ae9c26be1acf81)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_58ae9c26be1acf81)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_58ae9c26be1acf81)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_58ae9c26be1acf81)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_58ae9c26be1acf81)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_58ae9c26be1acf81)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_58ae9c26be1acf81)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_58ae9c26be1acf81)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_58ae9c26be1acf81)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_58ae9c26be1acf81)]
    fn reference_58ae9c26be1acf81(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_58ae9c26be1acf81"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8aef7557127e2c37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8AEF7557127E2C37,
        GROUP_NAME,
        "count_rust_pattern_8aef7557127e2c37"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8aef7557127e2c37)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8aef7557127e2c37)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8aef7557127e2c37)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8aef7557127e2c37)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8aef7557127e2c37)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8aef7557127e2c37)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8aef7557127e2c37)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8aef7557127e2c37)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8aef7557127e2c37)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8aef7557127e2c37)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8aef7557127e2c37)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8aef7557127e2c37)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8aef7557127e2c37)]
    fn rust_8aef7557127e2c37(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8aef7557127e2c37"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8aef7557127e2c37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8AEF7557127E2C37,
        GROUP_NAME,
        "count_rust_pattern_8aef7557127e2c37"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8aef7557127e2c37)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8aef7557127e2c37)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8aef7557127e2c37)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8aef7557127e2c37)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8aef7557127e2c37)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8aef7557127e2c37)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8aef7557127e2c37)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8aef7557127e2c37)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8aef7557127e2c37)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8aef7557127e2c37)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8aef7557127e2c37)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8aef7557127e2c37)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8aef7557127e2c37)]
    fn reference_8aef7557127e2c37(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8aef7557127e2c37"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_267b7c21c839c0a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_267B7C21C839C0A5,
        GROUP_NAME,
        "count_rust_pattern_267b7c21c839c0a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_267b7c21c839c0a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_267b7c21c839c0a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_267b7c21c839c0a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_267b7c21c839c0a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_267b7c21c839c0a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_267b7c21c839c0a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_267b7c21c839c0a5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_267b7c21c839c0a5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_267b7c21c839c0a5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_267b7c21c839c0a5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_267b7c21c839c0a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_267b7c21c839c0a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_267b7c21c839c0a5)]
    fn rust_267b7c21c839c0a5(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_267b7c21c839c0a5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_267b7c21c839c0a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_267B7C21C839C0A5,
        GROUP_NAME,
        "count_rust_pattern_267b7c21c839c0a5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_267b7c21c839c0a5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_267b7c21c839c0a5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_267b7c21c839c0a5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_267b7c21c839c0a5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_267b7c21c839c0a5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_267b7c21c839c0a5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_267b7c21c839c0a5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_267b7c21c839c0a5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_267b7c21c839c0a5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_267b7c21c839c0a5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_267b7c21c839c0a5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_267b7c21c839c0a5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_267b7c21c839c0a5)]
    fn reference_267b7c21c839c0a5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_267b7c21c839c0a5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_370afa1c0ec47790(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_370AFA1C0EC47790,
        GROUP_NAME,
        "count_javascript_w_d_370afa1c0ec47790"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_370afa1c0ec47790)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_370afa1c0ec47790)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_370afa1c0ec47790)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_370afa1c0ec47790)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_370afa1c0ec47790)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_370afa1c0ec47790)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_370afa1c0ec47790)]
    #[bench::zero_run(args = (7usize), setup = setup_native_370afa1c0ec47790)]
    #[bench::space_run(args = (8usize), setup = setup_native_370afa1c0ec47790)]
    #[bench::newline_run(args = (9usize), setup = setup_native_370afa1c0ec47790)]
    #[bench::alternating(args = (10usize), setup = setup_native_370afa1c0ec47790)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_370afa1c0ec47790)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_370afa1c0ec47790)]
    fn native_370afa1c0ec47790(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_370afa1c0ec47790"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_370afa1c0ec47790(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_370AFA1C0EC47790, GROUP_NAME, "count_rust_w_d_370afa1c0ec47790")]
    #[bench::empty(args = (0usize), setup = setup_rust_370afa1c0ec47790)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_370afa1c0ec47790)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_370afa1c0ec47790)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_370afa1c0ec47790)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_370afa1c0ec47790)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_370afa1c0ec47790)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_370afa1c0ec47790)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_370afa1c0ec47790)]
    #[bench::space_run(args = (8usize), setup = setup_rust_370afa1c0ec47790)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_370afa1c0ec47790)]
    #[bench::alternating(args = (10usize), setup = setup_rust_370afa1c0ec47790)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_370afa1c0ec47790)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_370afa1c0ec47790)]
    fn rust_370afa1c0ec47790(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_370afa1c0ec47790"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_370afa1c0ec47790(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_370AFA1C0EC47790,
        GROUP_NAME,
        "count_rust_w_d_370afa1c0ec47790"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_370afa1c0ec47790)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_370afa1c0ec47790)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_370afa1c0ec47790)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_370afa1c0ec47790)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_370afa1c0ec47790)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_370afa1c0ec47790)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_370afa1c0ec47790)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_370afa1c0ec47790)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_370afa1c0ec47790)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_370afa1c0ec47790)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_370afa1c0ec47790)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_370afa1c0ec47790)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_370afa1c0ec47790)]
    fn reference_370afa1c0ec47790(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_370afa1c0ec47790"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fbf30aa549c997ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FBF30AA549C997ED,
        GROUP_NAME,
        "count_javascript_w_webpack_a_z_fbf30aa549c997ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fbf30aa549c997ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fbf30aa549c997ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fbf30aa549c997ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fbf30aa549c997ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fbf30aa549c997ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fbf30aa549c997ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fbf30aa549c997ed)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fbf30aa549c997ed)]
    #[bench::space_run(args = (8usize), setup = setup_native_fbf30aa549c997ed)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fbf30aa549c997ed)]
    #[bench::alternating(args = (10usize), setup = setup_native_fbf30aa549c997ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fbf30aa549c997ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fbf30aa549c997ed)]
    fn native_fbf30aa549c997ed(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fbf30aa549c997ed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fbf30aa549c997ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FBF30AA549C997ED,
        GROUP_NAME,
        "count_rust_w_webpack_a_z_fbf30aa549c997ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fbf30aa549c997ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fbf30aa549c997ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fbf30aa549c997ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fbf30aa549c997ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fbf30aa549c997ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fbf30aa549c997ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fbf30aa549c997ed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fbf30aa549c997ed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fbf30aa549c997ed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fbf30aa549c997ed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fbf30aa549c997ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fbf30aa549c997ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fbf30aa549c997ed)]
    fn rust_fbf30aa549c997ed(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fbf30aa549c997ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fbf30aa549c997ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FBF30AA549C997ED,
        GROUP_NAME,
        "count_rust_w_webpack_a_z_fbf30aa549c997ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fbf30aa549c997ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fbf30aa549c997ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fbf30aa549c997ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fbf30aa549c997ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fbf30aa549c997ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fbf30aa549c997ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fbf30aa549c997ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fbf30aa549c997ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fbf30aa549c997ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fbf30aa549c997ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fbf30aa549c997ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fbf30aa549c997ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fbf30aa549c997ed)]
    fn reference_fbf30aa549c997ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fbf30aa549c997ed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_053c1e3148ee47fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_053C1E3148EE47FC,
        GROUP_NAME,
        "count_rust_pattern_053c1e3148ee47fc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_053c1e3148ee47fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_053c1e3148ee47fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_053c1e3148ee47fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_053c1e3148ee47fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_053c1e3148ee47fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_053c1e3148ee47fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_053c1e3148ee47fc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_053c1e3148ee47fc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_053c1e3148ee47fc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_053c1e3148ee47fc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_053c1e3148ee47fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_053c1e3148ee47fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_053c1e3148ee47fc)]
    fn rust_053c1e3148ee47fc(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_053c1e3148ee47fc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_053c1e3148ee47fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_053C1E3148EE47FC,
        GROUP_NAME,
        "count_rust_pattern_053c1e3148ee47fc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_053c1e3148ee47fc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_053c1e3148ee47fc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_053c1e3148ee47fc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_053c1e3148ee47fc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_053c1e3148ee47fc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_053c1e3148ee47fc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_053c1e3148ee47fc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_053c1e3148ee47fc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_053c1e3148ee47fc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_053c1e3148ee47fc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_053c1e3148ee47fc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_053c1e3148ee47fc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_053c1e3148ee47fc)]
    fn reference_053c1e3148ee47fc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_053c1e3148ee47fc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ac316ed414b27024(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AC316ED414B27024,
        GROUP_NAME,
        "count_rust_pattern_ac316ed414b27024"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ac316ed414b27024)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ac316ed414b27024)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ac316ed414b27024)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ac316ed414b27024)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ac316ed414b27024)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ac316ed414b27024)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ac316ed414b27024)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ac316ed414b27024)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ac316ed414b27024)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ac316ed414b27024)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ac316ed414b27024)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ac316ed414b27024)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ac316ed414b27024)]
    fn rust_ac316ed414b27024(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ac316ed414b27024"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ac316ed414b27024(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AC316ED414B27024,
        GROUP_NAME,
        "count_rust_pattern_ac316ed414b27024"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ac316ed414b27024)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ac316ed414b27024)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ac316ed414b27024)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ac316ed414b27024)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ac316ed414b27024)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ac316ed414b27024)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ac316ed414b27024)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ac316ed414b27024)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ac316ed414b27024)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ac316ed414b27024)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ac316ed414b27024)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ac316ed414b27024)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ac316ed414b27024)]
    fn reference_ac316ed414b27024(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ac316ed414b27024"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_73f7df4e2b968c84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_73F7DF4E2B968C84,
        GROUP_NAME,
        "count_rust_pattern_73f7df4e2b968c84"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_73f7df4e2b968c84)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_73f7df4e2b968c84)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_73f7df4e2b968c84)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_73f7df4e2b968c84)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_73f7df4e2b968c84)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_73f7df4e2b968c84)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_73f7df4e2b968c84)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_73f7df4e2b968c84)]
    #[bench::space_run(args = (8usize), setup = setup_rust_73f7df4e2b968c84)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_73f7df4e2b968c84)]
    #[bench::alternating(args = (10usize), setup = setup_rust_73f7df4e2b968c84)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_73f7df4e2b968c84)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_73f7df4e2b968c84)]
    fn rust_73f7df4e2b968c84(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_73f7df4e2b968c84"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_73f7df4e2b968c84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_73F7DF4E2B968C84,
        GROUP_NAME,
        "count_rust_pattern_73f7df4e2b968c84"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_73f7df4e2b968c84)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_73f7df4e2b968c84)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_73f7df4e2b968c84)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_73f7df4e2b968c84)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_73f7df4e2b968c84)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_73f7df4e2b968c84)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_73f7df4e2b968c84)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_73f7df4e2b968c84)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_73f7df4e2b968c84)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_73f7df4e2b968c84)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_73f7df4e2b968c84)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_73f7df4e2b968c84)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_73f7df4e2b968c84)]
    fn reference_73f7df4e2b968c84(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_73f7df4e2b968c84"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b6602d519f01b9e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B6602D519F01B9E6,
        GROUP_NAME,
        "count_javascript_pattern_b6602d519f01b9e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b6602d519f01b9e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b6602d519f01b9e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b6602d519f01b9e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b6602d519f01b9e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b6602d519f01b9e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b6602d519f01b9e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b6602d519f01b9e6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b6602d519f01b9e6)]
    #[bench::space_run(args = (8usize), setup = setup_native_b6602d519f01b9e6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b6602d519f01b9e6)]
    #[bench::alternating(args = (10usize), setup = setup_native_b6602d519f01b9e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b6602d519f01b9e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b6602d519f01b9e6)]
    fn native_b6602d519f01b9e6(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b6602d519f01b9e6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b6602d519f01b9e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B6602D519F01B9E6,
        GROUP_NAME,
        "count_rust_pattern_b6602d519f01b9e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b6602d519f01b9e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b6602d519f01b9e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b6602d519f01b9e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b6602d519f01b9e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b6602d519f01b9e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b6602d519f01b9e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b6602d519f01b9e6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b6602d519f01b9e6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b6602d519f01b9e6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b6602d519f01b9e6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b6602d519f01b9e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b6602d519f01b9e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b6602d519f01b9e6)]
    fn rust_b6602d519f01b9e6(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b6602d519f01b9e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b6602d519f01b9e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B6602D519F01B9E6,
        GROUP_NAME,
        "count_rust_pattern_b6602d519f01b9e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b6602d519f01b9e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b6602d519f01b9e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b6602d519f01b9e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b6602d519f01b9e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b6602d519f01b9e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b6602d519f01b9e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b6602d519f01b9e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b6602d519f01b9e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b6602d519f01b9e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b6602d519f01b9e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b6602d519f01b9e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b6602d519f01b9e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b6602d519f01b9e6)]
    fn reference_b6602d519f01b9e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b6602d519f01b9e6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_746aba168b9819f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_746ABA168B9819F6,
        GROUP_NAME,
        "count_rust_pattern_746aba168b9819f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_746aba168b9819f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_746aba168b9819f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_746aba168b9819f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_746aba168b9819f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_746aba168b9819f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_746aba168b9819f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_746aba168b9819f6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_746aba168b9819f6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_746aba168b9819f6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_746aba168b9819f6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_746aba168b9819f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_746aba168b9819f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_746aba168b9819f6)]
    fn rust_746aba168b9819f6(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_746aba168b9819f6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_746aba168b9819f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_746ABA168B9819F6,
        GROUP_NAME,
        "count_rust_pattern_746aba168b9819f6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_746aba168b9819f6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_746aba168b9819f6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_746aba168b9819f6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_746aba168b9819f6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_746aba168b9819f6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_746aba168b9819f6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_746aba168b9819f6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_746aba168b9819f6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_746aba168b9819f6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_746aba168b9819f6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_746aba168b9819f6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_746aba168b9819f6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_746aba168b9819f6)]
    fn reference_746aba168b9819f6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_746aba168b9819f6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0fe764e981c2488e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0FE764E981C2488E,
        GROUP_NAME,
        "count_javascript_rollup_plugin_rollup_plugin_0fe764e981c2488e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0fe764e981c2488e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0fe764e981c2488e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0fe764e981c2488e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0fe764e981c2488e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0fe764e981c2488e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0fe764e981c2488e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0fe764e981c2488e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0fe764e981c2488e)]
    #[bench::space_run(args = (8usize), setup = setup_native_0fe764e981c2488e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0fe764e981c2488e)]
    #[bench::alternating(args = (10usize), setup = setup_native_0fe764e981c2488e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0fe764e981c2488e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0fe764e981c2488e)]
    fn native_0fe764e981c2488e(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0fe764e981c2488e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0fe764e981c2488e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0FE764E981C2488E,
        GROUP_NAME,
        "count_rust_rollup_plugin_rollup_plugin_0fe764e981c2488e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0fe764e981c2488e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0fe764e981c2488e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0fe764e981c2488e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0fe764e981c2488e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0fe764e981c2488e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0fe764e981c2488e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0fe764e981c2488e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0fe764e981c2488e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0fe764e981c2488e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0fe764e981c2488e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0fe764e981c2488e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0fe764e981c2488e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0fe764e981c2488e)]
    fn rust_0fe764e981c2488e(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0fe764e981c2488e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0fe764e981c2488e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0FE764E981C2488E,
        GROUP_NAME,
        "count_rust_rollup_plugin_rollup_plugin_0fe764e981c2488e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0fe764e981c2488e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0fe764e981c2488e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0fe764e981c2488e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0fe764e981c2488e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0fe764e981c2488e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0fe764e981c2488e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0fe764e981c2488e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0fe764e981c2488e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0fe764e981c2488e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0fe764e981c2488e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0fe764e981c2488e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0fe764e981c2488e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0fe764e981c2488e)]
    fn reference_0fe764e981c2488e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0fe764e981c2488e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0b8bfbb9a688669f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0B8BFBB9A688669F,
        GROUP_NAME,
        "count_rust_tar_gz_tgz_0b8bfbb9a688669f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0b8bfbb9a688669f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0b8bfbb9a688669f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0b8bfbb9a688669f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0b8bfbb9a688669f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0b8bfbb9a688669f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0b8bfbb9a688669f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0b8bfbb9a688669f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0b8bfbb9a688669f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0b8bfbb9a688669f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0b8bfbb9a688669f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0b8bfbb9a688669f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0b8bfbb9a688669f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0b8bfbb9a688669f)]
    fn rust_0b8bfbb9a688669f(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0b8bfbb9a688669f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0b8bfbb9a688669f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0B8BFBB9A688669F,
        GROUP_NAME,
        "count_rust_tar_gz_tgz_0b8bfbb9a688669f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0b8bfbb9a688669f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0b8bfbb9a688669f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0b8bfbb9a688669f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0b8bfbb9a688669f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0b8bfbb9a688669f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0b8bfbb9a688669f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0b8bfbb9a688669f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0b8bfbb9a688669f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0b8bfbb9a688669f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0b8bfbb9a688669f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0b8bfbb9a688669f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0b8bfbb9a688669f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0b8bfbb9a688669f)]
    fn reference_0b8bfbb9a688669f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0b8bfbb9a688669f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_05fff2a8951c28f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_05FFF2A8951C28F1,
        GROUP_NAME,
        "count_javascript_d_d_d_05fff2a8951c28f1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_05fff2a8951c28f1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_05fff2a8951c28f1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_05fff2a8951c28f1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_05fff2a8951c28f1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_05fff2a8951c28f1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_05fff2a8951c28f1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_05fff2a8951c28f1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_05fff2a8951c28f1)]
    #[bench::space_run(args = (8usize), setup = setup_native_05fff2a8951c28f1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_05fff2a8951c28f1)]
    #[bench::alternating(args = (10usize), setup = setup_native_05fff2a8951c28f1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_05fff2a8951c28f1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_05fff2a8951c28f1)]
    fn native_05fff2a8951c28f1(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_05fff2a8951c28f1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_05fff2a8951c28f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_05FFF2A8951C28F1, GROUP_NAME, "count_rust_d_d_d_05fff2a8951c28f1")]
    #[bench::empty(args = (0usize), setup = setup_rust_05fff2a8951c28f1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_05fff2a8951c28f1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_05fff2a8951c28f1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_05fff2a8951c28f1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_05fff2a8951c28f1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_05fff2a8951c28f1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_05fff2a8951c28f1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_05fff2a8951c28f1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_05fff2a8951c28f1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_05fff2a8951c28f1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_05fff2a8951c28f1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_05fff2a8951c28f1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_05fff2a8951c28f1)]
    fn rust_05fff2a8951c28f1(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_05fff2a8951c28f1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_05fff2a8951c28f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_05FFF2A8951C28F1,
        GROUP_NAME,
        "count_rust_d_d_d_05fff2a8951c28f1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_05fff2a8951c28f1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_05fff2a8951c28f1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_05fff2a8951c28f1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_05fff2a8951c28f1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_05fff2a8951c28f1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_05fff2a8951c28f1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_05fff2a8951c28f1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_05fff2a8951c28f1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_05fff2a8951c28f1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_05fff2a8951c28f1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_05fff2a8951c28f1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_05fff2a8951c28f1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_05fff2a8951c28f1)]
    fn reference_05fff2a8951c28f1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_05fff2a8951c28f1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e70be35d1eca2035(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E70BE35D1ECA2035,
        GROUP_NAME,
        "count_javascript_d_d_d_deg_e70be35d1eca2035"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e70be35d1eca2035)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e70be35d1eca2035)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e70be35d1eca2035)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e70be35d1eca2035)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e70be35d1eca2035)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e70be35d1eca2035)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e70be35d1eca2035)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e70be35d1eca2035)]
    #[bench::space_run(args = (8usize), setup = setup_native_e70be35d1eca2035)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e70be35d1eca2035)]
    #[bench::alternating(args = (10usize), setup = setup_native_e70be35d1eca2035)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e70be35d1eca2035)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e70be35d1eca2035)]
    fn native_e70be35d1eca2035(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e70be35d1eca2035"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e70be35d1eca2035(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E70BE35D1ECA2035,
        GROUP_NAME,
        "count_rust_d_d_d_deg_e70be35d1eca2035"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e70be35d1eca2035)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e70be35d1eca2035)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e70be35d1eca2035)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e70be35d1eca2035)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e70be35d1eca2035)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e70be35d1eca2035)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e70be35d1eca2035)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e70be35d1eca2035)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e70be35d1eca2035)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e70be35d1eca2035)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e70be35d1eca2035)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e70be35d1eca2035)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e70be35d1eca2035)]
    fn rust_e70be35d1eca2035(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e70be35d1eca2035"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e70be35d1eca2035(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E70BE35D1ECA2035,
        GROUP_NAME,
        "count_rust_d_d_d_deg_e70be35d1eca2035"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e70be35d1eca2035)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e70be35d1eca2035)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e70be35d1eca2035)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e70be35d1eca2035)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e70be35d1eca2035)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e70be35d1eca2035)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e70be35d1eca2035)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e70be35d1eca2035)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e70be35d1eca2035)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e70be35d1eca2035)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e70be35d1eca2035)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e70be35d1eca2035)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e70be35d1eca2035)]
    fn reference_e70be35d1eca2035(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e70be35d1eca2035"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5ed75894d081df0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5ED75894D081DF0F,
        GROUP_NAME,
        "count_javascript_d_d_d_a_5ed75894d081df0f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5ed75894d081df0f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5ed75894d081df0f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5ed75894d081df0f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5ed75894d081df0f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5ed75894d081df0f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5ed75894d081df0f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5ed75894d081df0f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5ed75894d081df0f)]
    #[bench::space_run(args = (8usize), setup = setup_native_5ed75894d081df0f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5ed75894d081df0f)]
    #[bench::alternating(args = (10usize), setup = setup_native_5ed75894d081df0f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5ed75894d081df0f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5ed75894d081df0f)]
    fn native_5ed75894d081df0f(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5ed75894d081df0f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5ed75894d081df0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5ED75894D081DF0F,
        GROUP_NAME,
        "count_rust_d_d_d_a_5ed75894d081df0f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5ed75894d081df0f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5ed75894d081df0f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5ed75894d081df0f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5ed75894d081df0f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5ed75894d081df0f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5ed75894d081df0f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5ed75894d081df0f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5ed75894d081df0f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5ed75894d081df0f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5ed75894d081df0f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5ed75894d081df0f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5ed75894d081df0f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5ed75894d081df0f)]
    fn rust_5ed75894d081df0f(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5ed75894d081df0f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ed75894d081df0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5ED75894D081DF0F,
        GROUP_NAME,
        "count_rust_d_d_d_a_5ed75894d081df0f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ed75894d081df0f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ed75894d081df0f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ed75894d081df0f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ed75894d081df0f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ed75894d081df0f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ed75894d081df0f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ed75894d081df0f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ed75894d081df0f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ed75894d081df0f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ed75894d081df0f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ed75894d081df0f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ed75894d081df0f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ed75894d081df0f)]
    fn reference_5ed75894d081df0f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ed75894d081df0f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a39f3e6fb1899c1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A39F3E6FB1899C1B,
        GROUP_NAME,
        "count_rust_pattern_a39f3e6fb1899c1b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a39f3e6fb1899c1b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a39f3e6fb1899c1b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a39f3e6fb1899c1b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a39f3e6fb1899c1b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a39f3e6fb1899c1b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a39f3e6fb1899c1b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a39f3e6fb1899c1b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a39f3e6fb1899c1b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a39f3e6fb1899c1b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a39f3e6fb1899c1b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a39f3e6fb1899c1b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a39f3e6fb1899c1b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a39f3e6fb1899c1b)]
    fn rust_a39f3e6fb1899c1b(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a39f3e6fb1899c1b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a39f3e6fb1899c1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A39F3E6FB1899C1B,
        GROUP_NAME,
        "count_rust_pattern_a39f3e6fb1899c1b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a39f3e6fb1899c1b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a39f3e6fb1899c1b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a39f3e6fb1899c1b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a39f3e6fb1899c1b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a39f3e6fb1899c1b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a39f3e6fb1899c1b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a39f3e6fb1899c1b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a39f3e6fb1899c1b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a39f3e6fb1899c1b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a39f3e6fb1899c1b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a39f3e6fb1899c1b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a39f3e6fb1899c1b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a39f3e6fb1899c1b)]
    fn reference_a39f3e6fb1899c1b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a39f3e6fb1899c1b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eca3413dc3fafa72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ECA3413DC3FAFA72,
        GROUP_NAME,
        "count_javascript_git_https_ssh_git_eca3413dc3fafa72"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eca3413dc3fafa72)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eca3413dc3fafa72)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eca3413dc3fafa72)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eca3413dc3fafa72)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eca3413dc3fafa72)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eca3413dc3fafa72)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eca3413dc3fafa72)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eca3413dc3fafa72)]
    #[bench::space_run(args = (8usize), setup = setup_native_eca3413dc3fafa72)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eca3413dc3fafa72)]
    #[bench::alternating(args = (10usize), setup = setup_native_eca3413dc3fafa72)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eca3413dc3fafa72)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eca3413dc3fafa72)]
    fn native_eca3413dc3fafa72(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eca3413dc3fafa72"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eca3413dc3fafa72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ECA3413DC3FAFA72,
        GROUP_NAME,
        "count_rust_git_https_ssh_git_eca3413dc3fafa72"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eca3413dc3fafa72)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eca3413dc3fafa72)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eca3413dc3fafa72)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eca3413dc3fafa72)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eca3413dc3fafa72)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eca3413dc3fafa72)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eca3413dc3fafa72)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eca3413dc3fafa72)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eca3413dc3fafa72)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eca3413dc3fafa72)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eca3413dc3fafa72)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eca3413dc3fafa72)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eca3413dc3fafa72)]
    fn rust_eca3413dc3fafa72(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eca3413dc3fafa72"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eca3413dc3fafa72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ECA3413DC3FAFA72,
        GROUP_NAME,
        "count_rust_git_https_ssh_git_eca3413dc3fafa72"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eca3413dc3fafa72)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eca3413dc3fafa72)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eca3413dc3fafa72)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eca3413dc3fafa72)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eca3413dc3fafa72)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eca3413dc3fafa72)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eca3413dc3fafa72)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eca3413dc3fafa72)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eca3413dc3fafa72)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eca3413dc3fafa72)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eca3413dc3fafa72)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eca3413dc3fafa72)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eca3413dc3fafa72)]
    fn reference_eca3413dc3fafa72(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eca3413dc3fafa72"
        );
        std::hint::black_box(result)
    }
    fn setup_native_018bc072b798724c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_018BC072B798724C,
        GROUP_NAME,
        "count_javascript_0_1_9_d_018bc072b798724c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_018bc072b798724c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_018bc072b798724c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_018bc072b798724c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_018bc072b798724c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_018bc072b798724c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_018bc072b798724c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_018bc072b798724c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_018bc072b798724c)]
    #[bench::space_run(args = (8usize), setup = setup_native_018bc072b798724c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_018bc072b798724c)]
    #[bench::alternating(args = (10usize), setup = setup_native_018bc072b798724c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_018bc072b798724c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_018bc072b798724c)]
    fn native_018bc072b798724c(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_018bc072b798724c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_018bc072b798724c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_018BC072B798724C,
        GROUP_NAME,
        "count_rust_0_1_9_d_018bc072b798724c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_018bc072b798724c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_018bc072b798724c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_018bc072b798724c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_018bc072b798724c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_018bc072b798724c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_018bc072b798724c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_018bc072b798724c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_018bc072b798724c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_018bc072b798724c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_018bc072b798724c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_018bc072b798724c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_018bc072b798724c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_018bc072b798724c)]
    fn rust_018bc072b798724c(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_018bc072b798724c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_018bc072b798724c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_018BC072B798724C,
        GROUP_NAME,
        "count_rust_0_1_9_d_018bc072b798724c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_018bc072b798724c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_018bc072b798724c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_018bc072b798724c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_018bc072b798724c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_018bc072b798724c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_018bc072b798724c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_018bc072b798724c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_018bc072b798724c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_018bc072b798724c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_018bc072b798724c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_018bc072b798724c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_018bc072b798724c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_018bc072b798724c)]
    fn reference_018bc072b798724c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_018bc072b798724c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_91b103fc8521c18e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_91B103FC8521C18E,
        GROUP_NAME,
        "count_javascript_expected_actual_diff_png_91b103fc8521c18e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_91b103fc8521c18e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_91b103fc8521c18e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_91b103fc8521c18e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_91b103fc8521c18e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_91b103fc8521c18e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_91b103fc8521c18e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_91b103fc8521c18e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_91b103fc8521c18e)]
    #[bench::space_run(args = (8usize), setup = setup_native_91b103fc8521c18e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_91b103fc8521c18e)]
    #[bench::alternating(args = (10usize), setup = setup_native_91b103fc8521c18e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_91b103fc8521c18e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_91b103fc8521c18e)]
    fn native_91b103fc8521c18e(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_91b103fc8521c18e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_91b103fc8521c18e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_91B103FC8521C18E,
        GROUP_NAME,
        "count_rust_expected_actual_diff_png_91b103fc8521c18e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_91b103fc8521c18e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_91b103fc8521c18e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_91b103fc8521c18e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_91b103fc8521c18e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_91b103fc8521c18e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_91b103fc8521c18e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_91b103fc8521c18e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_91b103fc8521c18e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_91b103fc8521c18e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_91b103fc8521c18e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_91b103fc8521c18e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_91b103fc8521c18e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_91b103fc8521c18e)]
    fn rust_91b103fc8521c18e(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_91b103fc8521c18e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_91b103fc8521c18e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_91B103FC8521C18E,
        GROUP_NAME,
        "count_rust_expected_actual_diff_png_91b103fc8521c18e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_91b103fc8521c18e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_91b103fc8521c18e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_91b103fc8521c18e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_91b103fc8521c18e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_91b103fc8521c18e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_91b103fc8521c18e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_91b103fc8521c18e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_91b103fc8521c18e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_91b103fc8521c18e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_91b103fc8521c18e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_91b103fc8521c18e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_91b103fc8521c18e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_91b103fc8521c18e)]
    fn reference_91b103fc8521c18e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_91b103fc8521c18e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7a0d20d7c408d9a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7A0D20D7C408D9A4,
        GROUP_NAME,
        "count_javascript_pattern_7a0d20d7c408d9a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7a0d20d7c408d9a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7a0d20d7c408d9a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7a0d20d7c408d9a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7a0d20d7c408d9a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7a0d20d7c408d9a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7a0d20d7c408d9a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7a0d20d7c408d9a4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7a0d20d7c408d9a4)]
    #[bench::space_run(args = (8usize), setup = setup_native_7a0d20d7c408d9a4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7a0d20d7c408d9a4)]
    #[bench::alternating(args = (10usize), setup = setup_native_7a0d20d7c408d9a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7a0d20d7c408d9a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7a0d20d7c408d9a4)]
    fn native_7a0d20d7c408d9a4(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7a0d20d7c408d9a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a0d20d7c408d9a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7A0D20D7C408D9A4,
        GROUP_NAME,
        "count_rust_pattern_7a0d20d7c408d9a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7a0d20d7c408d9a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a0d20d7c408d9a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a0d20d7c408d9a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a0d20d7c408d9a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a0d20d7c408d9a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a0d20d7c408d9a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a0d20d7c408d9a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a0d20d7c408d9a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a0d20d7c408d9a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a0d20d7c408d9a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a0d20d7c408d9a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a0d20d7c408d9a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a0d20d7c408d9a4)]
    fn rust_7a0d20d7c408d9a4(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a0d20d7c408d9a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a0d20d7c408d9a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A0D20D7C408D9A4,
        GROUP_NAME,
        "count_rust_pattern_7a0d20d7c408d9a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a0d20d7c408d9a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a0d20d7c408d9a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a0d20d7c408d9a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a0d20d7c408d9a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a0d20d7c408d9a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a0d20d7c408d9a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a0d20d7c408d9a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a0d20d7c408d9a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a0d20d7c408d9a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a0d20d7c408d9a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a0d20d7c408d9a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a0d20d7c408d9a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a0d20d7c408d9a4)]
    fn reference_7a0d20d7c408d9a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a0d20d7c408d9a4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3913b8d542ded529(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3913B8D542DED529,
        GROUP_NAME,
        "count_javascript_d_3913b8d542ded529"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3913b8d542ded529)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3913b8d542ded529)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3913b8d542ded529)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3913b8d542ded529)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3913b8d542ded529)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3913b8d542ded529)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3913b8d542ded529)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3913b8d542ded529)]
    #[bench::space_run(args = (8usize), setup = setup_native_3913b8d542ded529)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3913b8d542ded529)]
    #[bench::alternating(args = (10usize), setup = setup_native_3913b8d542ded529)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3913b8d542ded529)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3913b8d542ded529)]
    fn native_3913b8d542ded529(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3913b8d542ded529"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3913b8d542ded529(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3913B8D542DED529, GROUP_NAME, "count_rust_d_3913b8d542ded529")]
    #[bench::empty(args = (0usize), setup = setup_rust_3913b8d542ded529)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3913b8d542ded529)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3913b8d542ded529)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3913b8d542ded529)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3913b8d542ded529)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3913b8d542ded529)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3913b8d542ded529)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3913b8d542ded529)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3913b8d542ded529)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3913b8d542ded529)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3913b8d542ded529)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3913b8d542ded529)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3913b8d542ded529)]
    fn rust_3913b8d542ded529(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3913b8d542ded529"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3913b8d542ded529(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3913B8D542DED529,
        GROUP_NAME,
        "count_rust_d_3913b8d542ded529"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3913b8d542ded529)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3913b8d542ded529)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3913b8d542ded529)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3913b8d542ded529)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3913b8d542ded529)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3913b8d542ded529)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3913b8d542ded529)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3913b8d542ded529)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3913b8d542ded529)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3913b8d542ded529)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3913b8d542ded529)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3913b8d542ded529)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3913b8d542ded529)]
    fn reference_3913b8d542ded529(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3913b8d542ded529"
        );
        std::hint::black_box(result)
    }
    fn setup_native_901178f7384d04b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_901178F7384D04B2,
        GROUP_NAME,
        "count_javascript_pattern_901178f7384d04b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_901178f7384d04b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_901178f7384d04b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_901178f7384d04b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_901178f7384d04b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_901178f7384d04b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_901178f7384d04b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_901178f7384d04b2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_901178f7384d04b2)]
    #[bench::space_run(args = (8usize), setup = setup_native_901178f7384d04b2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_901178f7384d04b2)]
    #[bench::alternating(args = (10usize), setup = setup_native_901178f7384d04b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_901178f7384d04b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_901178f7384d04b2)]
    fn native_901178f7384d04b2(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_901178f7384d04b2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_901178f7384d04b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_901178F7384D04B2,
        GROUP_NAME,
        "count_rust_pattern_901178f7384d04b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_901178f7384d04b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_901178f7384d04b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_901178f7384d04b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_901178f7384d04b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_901178f7384d04b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_901178f7384d04b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_901178f7384d04b2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_901178f7384d04b2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_901178f7384d04b2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_901178f7384d04b2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_901178f7384d04b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_901178f7384d04b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_901178f7384d04b2)]
    fn rust_901178f7384d04b2(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_901178f7384d04b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_901178f7384d04b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_901178F7384D04B2,
        GROUP_NAME,
        "count_rust_pattern_901178f7384d04b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_901178f7384d04b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_901178f7384d04b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_901178f7384d04b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_901178f7384d04b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_901178f7384d04b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_901178f7384d04b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_901178f7384d04b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_901178f7384d04b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_901178f7384d04b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_901178f7384d04b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_901178f7384d04b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_901178f7384d04b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_901178f7384d04b2)]
    fn reference_901178f7384d04b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_901178f7384d04b2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_91132cabc818b7ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_91132CABC818B7EC,
        GROUP_NAME,
        "count_javascript_vscode_languageservice_jsonc_91132cabc818b7ec"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_91132cabc818b7ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_91132cabc818b7ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_91132cabc818b7ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_91132cabc818b7ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_91132cabc818b7ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_91132cabc818b7ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_91132cabc818b7ec)]
    #[bench::zero_run(args = (7usize), setup = setup_native_91132cabc818b7ec)]
    #[bench::space_run(args = (8usize), setup = setup_native_91132cabc818b7ec)]
    #[bench::newline_run(args = (9usize), setup = setup_native_91132cabc818b7ec)]
    #[bench::alternating(args = (10usize), setup = setup_native_91132cabc818b7ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_91132cabc818b7ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_91132cabc818b7ec)]
    fn native_91132cabc818b7ec(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_91132cabc818b7ec"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_91132cabc818b7ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_91132CABC818B7EC,
        GROUP_NAME,
        "count_rust_vscode_languageservice_jsonc_91132cabc818b7ec"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_91132cabc818b7ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_91132cabc818b7ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_91132cabc818b7ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_91132cabc818b7ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_91132cabc818b7ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_91132cabc818b7ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_91132cabc818b7ec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_91132cabc818b7ec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_91132cabc818b7ec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_91132cabc818b7ec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_91132cabc818b7ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_91132cabc818b7ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_91132cabc818b7ec)]
    fn rust_91132cabc818b7ec(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_91132cabc818b7ec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_91132cabc818b7ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_91132CABC818B7EC,
        GROUP_NAME,
        "count_rust_vscode_languageservice_jsonc_91132cabc818b7ec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_91132cabc818b7ec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_91132cabc818b7ec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_91132cabc818b7ec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_91132cabc818b7ec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_91132cabc818b7ec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_91132cabc818b7ec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_91132cabc818b7ec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_91132cabc818b7ec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_91132cabc818b7ec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_91132cabc818b7ec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_91132cabc818b7ec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_91132cabc818b7ec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_91132cabc818b7ec)]
    fn reference_91132cabc818b7ec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_91132cabc818b7ec"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e96a9b2503fbac0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E96A9B2503FBAC0C,
        GROUP_NAME,
        "count_javascript_html_w_collection_nodelist_e96a9b2503fbac0c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e96a9b2503fbac0c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e96a9b2503fbac0c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e96a9b2503fbac0c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e96a9b2503fbac0c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e96a9b2503fbac0c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e96a9b2503fbac0c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e96a9b2503fbac0c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e96a9b2503fbac0c)]
    #[bench::space_run(args = (8usize), setup = setup_native_e96a9b2503fbac0c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e96a9b2503fbac0c)]
    #[bench::alternating(args = (10usize), setup = setup_native_e96a9b2503fbac0c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e96a9b2503fbac0c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e96a9b2503fbac0c)]
    fn native_e96a9b2503fbac0c(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e96a9b2503fbac0c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e96a9b2503fbac0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E96A9B2503FBAC0C,
        GROUP_NAME,
        "count_rust_html_w_collection_nodelist_e96a9b2503fbac0c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e96a9b2503fbac0c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e96a9b2503fbac0c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e96a9b2503fbac0c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e96a9b2503fbac0c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e96a9b2503fbac0c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e96a9b2503fbac0c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e96a9b2503fbac0c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e96a9b2503fbac0c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e96a9b2503fbac0c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e96a9b2503fbac0c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e96a9b2503fbac0c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e96a9b2503fbac0c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e96a9b2503fbac0c)]
    fn rust_e96a9b2503fbac0c(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e96a9b2503fbac0c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e96a9b2503fbac0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E96A9B2503FBAC0C,
        GROUP_NAME,
        "count_rust_html_w_collection_nodelist_e96a9b2503fbac0c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e96a9b2503fbac0c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e96a9b2503fbac0c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e96a9b2503fbac0c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e96a9b2503fbac0c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e96a9b2503fbac0c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e96a9b2503fbac0c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e96a9b2503fbac0c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e96a9b2503fbac0c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e96a9b2503fbac0c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e96a9b2503fbac0c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e96a9b2503fbac0c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e96a9b2503fbac0c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e96a9b2503fbac0c)]
    fn reference_e96a9b2503fbac0c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e96a9b2503fbac0c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_14b3c0ec77e6dffc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_14B3C0EC77E6DFFC,
        GROUP_NAME,
        "count_javascript_1_14b3c0ec77e6dffc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_14b3c0ec77e6dffc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_14b3c0ec77e6dffc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_14b3c0ec77e6dffc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_14b3c0ec77e6dffc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_14b3c0ec77e6dffc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_14b3c0ec77e6dffc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_14b3c0ec77e6dffc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_14b3c0ec77e6dffc)]
    #[bench::space_run(args = (8usize), setup = setup_native_14b3c0ec77e6dffc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_14b3c0ec77e6dffc)]
    #[bench::alternating(args = (10usize), setup = setup_native_14b3c0ec77e6dffc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_14b3c0ec77e6dffc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_14b3c0ec77e6dffc)]
    fn native_14b3c0ec77e6dffc(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_14b3c0ec77e6dffc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_14b3c0ec77e6dffc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_14B3C0EC77E6DFFC, GROUP_NAME, "count_rust_1_14b3c0ec77e6dffc")]
    #[bench::empty(args = (0usize), setup = setup_rust_14b3c0ec77e6dffc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_14b3c0ec77e6dffc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_14b3c0ec77e6dffc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_14b3c0ec77e6dffc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_14b3c0ec77e6dffc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_14b3c0ec77e6dffc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_14b3c0ec77e6dffc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_14b3c0ec77e6dffc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_14b3c0ec77e6dffc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_14b3c0ec77e6dffc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_14b3c0ec77e6dffc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_14b3c0ec77e6dffc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_14b3c0ec77e6dffc)]
    fn rust_14b3c0ec77e6dffc(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_14b3c0ec77e6dffc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_14b3c0ec77e6dffc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_14B3C0EC77E6DFFC,
        GROUP_NAME,
        "count_rust_1_14b3c0ec77e6dffc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_14b3c0ec77e6dffc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_14b3c0ec77e6dffc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_14b3c0ec77e6dffc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_14b3c0ec77e6dffc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_14b3c0ec77e6dffc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_14b3c0ec77e6dffc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_14b3c0ec77e6dffc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_14b3c0ec77e6dffc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_14b3c0ec77e6dffc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_14b3c0ec77e6dffc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_14b3c0ec77e6dffc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_14b3c0ec77e6dffc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_14b3c0ec77e6dffc)]
    fn reference_14b3c0ec77e6dffc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_14b3c0ec77e6dffc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6f0d88fe1e352600(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6F0D88FE1E352600,
        GROUP_NAME,
        "count_rust_pattern_6f0d88fe1e352600"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6f0d88fe1e352600)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6f0d88fe1e352600)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6f0d88fe1e352600)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6f0d88fe1e352600)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6f0d88fe1e352600)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6f0d88fe1e352600)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6f0d88fe1e352600)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6f0d88fe1e352600)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6f0d88fe1e352600)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6f0d88fe1e352600)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6f0d88fe1e352600)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6f0d88fe1e352600)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6f0d88fe1e352600)]
    fn rust_6f0d88fe1e352600(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6f0d88fe1e352600"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6f0d88fe1e352600(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6F0D88FE1E352600,
        GROUP_NAME,
        "count_rust_pattern_6f0d88fe1e352600"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6f0d88fe1e352600)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6f0d88fe1e352600)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6f0d88fe1e352600)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6f0d88fe1e352600)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6f0d88fe1e352600)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6f0d88fe1e352600)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6f0d88fe1e352600)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6f0d88fe1e352600)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6f0d88fe1e352600)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6f0d88fe1e352600)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6f0d88fe1e352600)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6f0d88fe1e352600)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6f0d88fe1e352600)]
    fn reference_6f0d88fe1e352600(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6f0d88fe1e352600"
        );
        std::hint::black_box(result)
    }
    fn setup_native_69c9280ad31d5b71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_69C9280AD31D5B71,
        GROUP_NAME,
        "count_javascript_min_max_69c9280ad31d5b71"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_69c9280ad31d5b71)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_69c9280ad31d5b71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_69c9280ad31d5b71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_69c9280ad31d5b71)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_69c9280ad31d5b71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_69c9280ad31d5b71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_69c9280ad31d5b71)]
    #[bench::zero_run(args = (7usize), setup = setup_native_69c9280ad31d5b71)]
    #[bench::space_run(args = (8usize), setup = setup_native_69c9280ad31d5b71)]
    #[bench::newline_run(args = (9usize), setup = setup_native_69c9280ad31d5b71)]
    #[bench::alternating(args = (10usize), setup = setup_native_69c9280ad31d5b71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_69c9280ad31d5b71)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_69c9280ad31d5b71)]
    fn native_69c9280ad31d5b71(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_69c9280ad31d5b71"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_69c9280ad31d5b71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_69C9280AD31D5B71,
        GROUP_NAME,
        "count_rust_min_max_69c9280ad31d5b71"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_69c9280ad31d5b71)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_69c9280ad31d5b71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_69c9280ad31d5b71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_69c9280ad31d5b71)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_69c9280ad31d5b71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_69c9280ad31d5b71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_69c9280ad31d5b71)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_69c9280ad31d5b71)]
    #[bench::space_run(args = (8usize), setup = setup_rust_69c9280ad31d5b71)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_69c9280ad31d5b71)]
    #[bench::alternating(args = (10usize), setup = setup_rust_69c9280ad31d5b71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_69c9280ad31d5b71)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_69c9280ad31d5b71)]
    fn rust_69c9280ad31d5b71(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_69c9280ad31d5b71"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_69c9280ad31d5b71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_69C9280AD31D5B71,
        GROUP_NAME,
        "count_rust_min_max_69c9280ad31d5b71"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_69c9280ad31d5b71)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_69c9280ad31d5b71)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_69c9280ad31d5b71)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_69c9280ad31d5b71)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_69c9280ad31d5b71)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_69c9280ad31d5b71)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_69c9280ad31d5b71)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_69c9280ad31d5b71)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_69c9280ad31d5b71)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_69c9280ad31d5b71)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_69c9280ad31d5b71)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_69c9280ad31d5b71)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_69c9280ad31d5b71)]
    fn reference_69c9280ad31d5b71(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_69c9280ad31d5b71"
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
                criterion::BenchmarkId::new(RUST_748E043196F898B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_748e043196f898b4(regime);
                    bencher.iter(|| rust_748e043196f898b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_748E043196F898B4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_748e043196f898b4(regime);
                    bencher.iter(|| reference_748e043196f898b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_013BAF8126FDF620.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_013baf8126fdf620(regime);
                    bencher.iter(|| native_013baf8126fdf620(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_013BAF8126FDF620.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_013baf8126fdf620(regime);
                    bencher.iter(|| rust_013baf8126fdf620(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_013BAF8126FDF620.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_013baf8126fdf620(regime);
                    bencher.iter(|| reference_013baf8126fdf620(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4E94C44CE45377A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4e94c44ce45377a9(regime);
                    bencher.iter(|| rust_4e94c44ce45377a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4E94C44CE45377A9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4e94c44ce45377a9(regime);
                    bencher.iter(|| reference_4e94c44ce45377a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_35F531B660E66F70.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_35f531b660e66f70(regime);
                    bencher.iter(|| rust_35f531b660e66f70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_35F531B660E66F70.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_35f531b660e66f70(regime);
                    bencher.iter(|| reference_35f531b660e66f70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7A2F0C4DB5E7AE66.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7a2f0c4db5e7ae66(regime);
                    bencher.iter(|| native_7a2f0c4db5e7ae66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A2F0C4DB5E7AE66.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a2f0c4db5e7ae66(regime);
                    bencher.iter(|| rust_7a2f0c4db5e7ae66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A2F0C4DB5E7AE66.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a2f0c4db5e7ae66(regime);
                    bencher.iter(|| reference_7a2f0c4db5e7ae66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_58AE9C26BE1ACF81.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_58ae9c26be1acf81(regime);
                    bencher.iter(|| native_58ae9c26be1acf81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_58AE9C26BE1ACF81.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_58ae9c26be1acf81(regime);
                    bencher.iter(|| rust_58ae9c26be1acf81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_58AE9C26BE1ACF81.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_58ae9c26be1acf81(regime);
                    bencher.iter(|| reference_58ae9c26be1acf81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8AEF7557127E2C37.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8aef7557127e2c37(regime);
                    bencher.iter(|| rust_8aef7557127e2c37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8AEF7557127E2C37.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8aef7557127e2c37(regime);
                    bencher.iter(|| reference_8aef7557127e2c37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_267B7C21C839C0A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_267b7c21c839c0a5(regime);
                    bencher.iter(|| rust_267b7c21c839c0a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_267B7C21C839C0A5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_267b7c21c839c0a5(regime);
                    bencher.iter(|| reference_267b7c21c839c0a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_370AFA1C0EC47790.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_370afa1c0ec47790(regime);
                    bencher.iter(|| native_370afa1c0ec47790(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_370AFA1C0EC47790.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_370afa1c0ec47790(regime);
                    bencher.iter(|| rust_370afa1c0ec47790(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_370AFA1C0EC47790.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_370afa1c0ec47790(regime);
                    bencher.iter(|| reference_370afa1c0ec47790(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FBF30AA549C997ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fbf30aa549c997ed(regime);
                    bencher.iter(|| native_fbf30aa549c997ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FBF30AA549C997ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fbf30aa549c997ed(regime);
                    bencher.iter(|| rust_fbf30aa549c997ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FBF30AA549C997ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fbf30aa549c997ed(regime);
                    bencher.iter(|| reference_fbf30aa549c997ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_053C1E3148EE47FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_053c1e3148ee47fc(regime);
                    bencher.iter(|| rust_053c1e3148ee47fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_053C1E3148EE47FC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_053c1e3148ee47fc(regime);
                    bencher.iter(|| reference_053c1e3148ee47fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AC316ED414B27024.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ac316ed414b27024(regime);
                    bencher.iter(|| rust_ac316ed414b27024(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AC316ED414B27024.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ac316ed414b27024(regime);
                    bencher.iter(|| reference_ac316ed414b27024(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_73F7DF4E2B968C84.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_73f7df4e2b968c84(regime);
                    bencher.iter(|| rust_73f7df4e2b968c84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_73F7DF4E2B968C84.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_73f7df4e2b968c84(regime);
                    bencher.iter(|| reference_73f7df4e2b968c84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B6602D519F01B9E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b6602d519f01b9e6(regime);
                    bencher.iter(|| native_b6602d519f01b9e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B6602D519F01B9E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b6602d519f01b9e6(regime);
                    bencher.iter(|| rust_b6602d519f01b9e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B6602D519F01B9E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b6602d519f01b9e6(regime);
                    bencher.iter(|| reference_b6602d519f01b9e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_746ABA168B9819F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_746aba168b9819f6(regime);
                    bencher.iter(|| rust_746aba168b9819f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_746ABA168B9819F6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_746aba168b9819f6(regime);
                    bencher.iter(|| reference_746aba168b9819f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0FE764E981C2488E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0fe764e981c2488e(regime);
                    bencher.iter(|| native_0fe764e981c2488e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0FE764E981C2488E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0fe764e981c2488e(regime);
                    bencher.iter(|| rust_0fe764e981c2488e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0FE764E981C2488E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0fe764e981c2488e(regime);
                    bencher.iter(|| reference_0fe764e981c2488e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0B8BFBB9A688669F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0b8bfbb9a688669f(regime);
                    bencher.iter(|| rust_0b8bfbb9a688669f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0B8BFBB9A688669F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0b8bfbb9a688669f(regime);
                    bencher.iter(|| reference_0b8bfbb9a688669f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_05FFF2A8951C28F1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_05fff2a8951c28f1(regime);
                    bencher.iter(|| native_05fff2a8951c28f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_05FFF2A8951C28F1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_05fff2a8951c28f1(regime);
                    bencher.iter(|| rust_05fff2a8951c28f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_05FFF2A8951C28F1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_05fff2a8951c28f1(regime);
                    bencher.iter(|| reference_05fff2a8951c28f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E70BE35D1ECA2035.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e70be35d1eca2035(regime);
                    bencher.iter(|| native_e70be35d1eca2035(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E70BE35D1ECA2035.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e70be35d1eca2035(regime);
                    bencher.iter(|| rust_e70be35d1eca2035(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E70BE35D1ECA2035.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e70be35d1eca2035(regime);
                    bencher.iter(|| reference_e70be35d1eca2035(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5ED75894D081DF0F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5ed75894d081df0f(regime);
                    bencher.iter(|| native_5ed75894d081df0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5ED75894D081DF0F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5ed75894d081df0f(regime);
                    bencher.iter(|| rust_5ed75894d081df0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5ED75894D081DF0F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ed75894d081df0f(regime);
                    bencher.iter(|| reference_5ed75894d081df0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A39F3E6FB1899C1B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a39f3e6fb1899c1b(regime);
                    bencher.iter(|| rust_a39f3e6fb1899c1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A39F3E6FB1899C1B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a39f3e6fb1899c1b(regime);
                    bencher.iter(|| reference_a39f3e6fb1899c1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ECA3413DC3FAFA72.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eca3413dc3fafa72(regime);
                    bencher.iter(|| native_eca3413dc3fafa72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ECA3413DC3FAFA72.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eca3413dc3fafa72(regime);
                    bencher.iter(|| rust_eca3413dc3fafa72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ECA3413DC3FAFA72.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eca3413dc3fafa72(regime);
                    bencher.iter(|| reference_eca3413dc3fafa72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_018BC072B798724C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_018bc072b798724c(regime);
                    bencher.iter(|| native_018bc072b798724c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_018BC072B798724C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_018bc072b798724c(regime);
                    bencher.iter(|| rust_018bc072b798724c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_018BC072B798724C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_018bc072b798724c(regime);
                    bencher.iter(|| reference_018bc072b798724c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_91B103FC8521C18E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_91b103fc8521c18e(regime);
                    bencher.iter(|| native_91b103fc8521c18e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_91B103FC8521C18E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_91b103fc8521c18e(regime);
                    bencher.iter(|| rust_91b103fc8521c18e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_91B103FC8521C18E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_91b103fc8521c18e(regime);
                    bencher.iter(|| reference_91b103fc8521c18e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7A0D20D7C408D9A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7a0d20d7c408d9a4(regime);
                    bencher.iter(|| native_7a0d20d7c408d9a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A0D20D7C408D9A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a0d20d7c408d9a4(regime);
                    bencher.iter(|| rust_7a0d20d7c408d9a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A0D20D7C408D9A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a0d20d7c408d9a4(regime);
                    bencher.iter(|| reference_7a0d20d7c408d9a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3913B8D542DED529.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3913b8d542ded529(regime);
                    bencher.iter(|| native_3913b8d542ded529(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3913B8D542DED529.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3913b8d542ded529(regime);
                    bencher.iter(|| rust_3913b8d542ded529(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3913B8D542DED529.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3913b8d542ded529(regime);
                    bencher.iter(|| reference_3913b8d542ded529(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_901178F7384D04B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_901178f7384d04b2(regime);
                    bencher.iter(|| native_901178f7384d04b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_901178F7384D04B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_901178f7384d04b2(regime);
                    bencher.iter(|| rust_901178f7384d04b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_901178F7384D04B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_901178f7384d04b2(regime);
                    bencher.iter(|| reference_901178f7384d04b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_91132CABC818B7EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_91132cabc818b7ec(regime);
                    bencher.iter(|| native_91132cabc818b7ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_91132CABC818B7EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_91132cabc818b7ec(regime);
                    bencher.iter(|| rust_91132cabc818b7ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_91132CABC818B7EC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_91132cabc818b7ec(regime);
                    bencher.iter(|| reference_91132cabc818b7ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E96A9B2503FBAC0C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e96a9b2503fbac0c(regime);
                    bencher.iter(|| native_e96a9b2503fbac0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E96A9B2503FBAC0C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e96a9b2503fbac0c(regime);
                    bencher.iter(|| rust_e96a9b2503fbac0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E96A9B2503FBAC0C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e96a9b2503fbac0c(regime);
                    bencher.iter(|| reference_e96a9b2503fbac0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_14B3C0EC77E6DFFC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_14b3c0ec77e6dffc(regime);
                    bencher.iter(|| native_14b3c0ec77e6dffc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_14B3C0EC77E6DFFC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_14b3c0ec77e6dffc(regime);
                    bencher.iter(|| rust_14b3c0ec77e6dffc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_14B3C0EC77E6DFFC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_14b3c0ec77e6dffc(regime);
                    bencher.iter(|| reference_14b3c0ec77e6dffc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6F0D88FE1E352600.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6f0d88fe1e352600(regime);
                    bencher.iter(|| rust_6f0d88fe1e352600(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6F0D88FE1E352600.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6f0d88fe1e352600(regime);
                    bencher.iter(|| reference_6f0d88fe1e352600(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_69C9280AD31D5B71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_69c9280ad31d5b71(regime);
                    bencher.iter(|| native_69c9280ad31d5b71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_69C9280AD31D5B71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_69c9280ad31d5b71(regime);
                    bencher.iter(|| rust_69c9280ad31d5b71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_69C9280AD31D5B71.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_69c9280ad31d5b71(regime);
                    bencher.iter(|| reference_69c9280ad31d5b71(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_748E043196F898B4 , REFERENCE_748E043196F898B4 , NATIVE_013BAF8126FDF620 , RUST_013BAF8126FDF620 , REFERENCE_013BAF8126FDF620 , RUST_4E94C44CE45377A9 , REFERENCE_4E94C44CE45377A9 , RUST_35F531B660E66F70 , REFERENCE_35F531B660E66F70 , NATIVE_7A2F0C4DB5E7AE66 , RUST_7A2F0C4DB5E7AE66 , REFERENCE_7A2F0C4DB5E7AE66 , NATIVE_58AE9C26BE1ACF81 , RUST_58AE9C26BE1ACF81 , REFERENCE_58AE9C26BE1ACF81 , RUST_8AEF7557127E2C37 , REFERENCE_8AEF7557127E2C37 , RUST_267B7C21C839C0A5 , REFERENCE_267B7C21C839C0A5 , NATIVE_370AFA1C0EC47790 , RUST_370AFA1C0EC47790 , REFERENCE_370AFA1C0EC47790 , NATIVE_FBF30AA549C997ED , RUST_FBF30AA549C997ED , REFERENCE_FBF30AA549C997ED , RUST_053C1E3148EE47FC , REFERENCE_053C1E3148EE47FC , RUST_AC316ED414B27024 , REFERENCE_AC316ED414B27024 , RUST_73F7DF4E2B968C84 , REFERENCE_73F7DF4E2B968C84 , NATIVE_B6602D519F01B9E6 , RUST_B6602D519F01B9E6 , REFERENCE_B6602D519F01B9E6 , RUST_746ABA168B9819F6 , REFERENCE_746ABA168B9819F6 , NATIVE_0FE764E981C2488E , RUST_0FE764E981C2488E , REFERENCE_0FE764E981C2488E , RUST_0B8BFBB9A688669F , REFERENCE_0B8BFBB9A688669F , NATIVE_05FFF2A8951C28F1 , RUST_05FFF2A8951C28F1 , REFERENCE_05FFF2A8951C28F1 , NATIVE_E70BE35D1ECA2035 , RUST_E70BE35D1ECA2035 , REFERENCE_E70BE35D1ECA2035 , NATIVE_5ED75894D081DF0F , RUST_5ED75894D081DF0F , REFERENCE_5ED75894D081DF0F , RUST_A39F3E6FB1899C1B , REFERENCE_A39F3E6FB1899C1B , NATIVE_ECA3413DC3FAFA72 , RUST_ECA3413DC3FAFA72 , REFERENCE_ECA3413DC3FAFA72 , NATIVE_018BC072B798724C , RUST_018BC072B798724C , REFERENCE_018BC072B798724C , NATIVE_91B103FC8521C18E , RUST_91B103FC8521C18E , REFERENCE_91B103FC8521C18E , NATIVE_7A0D20D7C408D9A4 , RUST_7A0D20D7C408D9A4 , REFERENCE_7A0D20D7C408D9A4 , NATIVE_3913B8D542DED529 , RUST_3913B8D542DED529 , REFERENCE_3913B8D542DED529 , NATIVE_901178F7384D04B2 , RUST_901178F7384D04B2 , REFERENCE_901178F7384D04B2 , NATIVE_91132CABC818B7EC , RUST_91132CABC818B7EC , REFERENCE_91132CABC818B7EC , NATIVE_E96A9B2503FBAC0C , RUST_E96A9B2503FBAC0C , REFERENCE_E96A9B2503FBAC0C , NATIVE_14B3C0EC77E6DFFC , RUST_14B3C0EC77E6DFFC , REFERENCE_14B3C0EC77E6DFFC , RUST_6F0D88FE1E352600 , REFERENCE_6F0D88FE1E352600 , NATIVE_69C9280AD31D5B71 , RUST_69C9280AD31D5B71 , REFERENCE_69C9280AD31D5B71] , } , } ,);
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
