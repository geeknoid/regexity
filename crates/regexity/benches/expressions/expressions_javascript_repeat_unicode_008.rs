//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_repeat_unicode_008";
regexity::regex!(Native0, "\\/chunk-[A-Z\\d]{8}\\.js", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\/chunk-[A-Z\\d]{8}\\.js", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "Seed: {8}(-?\\d+)", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "Seed: {8}(-?\\d+)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "import[\\s\\S]*?['\"](.{3,}?)['\"]",
    dialect = JavaScript
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "import[\\s\\S]*?['\"](.{3,}?)['\"]", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "<!--teamstart-->[\\s\\S]*?<!--teamend-->",
    dialect = JavaScript
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "<!--teamstart-->[\\s\\S]*?<!--teamend-->",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "\\{\\/\\*[\\s\\S]*?\\*\\/\\}",
    dialect = JavaScript
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\{\\/\\*[\\s\\S]*?\\*\\/\\}", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\[.*?\\]", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\[.*?\\]", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\/\\*.*?\\*\\/", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\/\\*.*?\\*\\/", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "<!--.*?-->", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "<!--.*?-->", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "<title>.*?<\\/title>", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "<title>.*?<\\/title>", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "<template id=\"playwrightReportBase64\">[\\s\\S]*?<\\/template>",
    dialect = JavaScript
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "<template id=\"playwrightReportBase64\">[\\s\\S]*?<\\/template>",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "\\/\\*! tailwindcss .*? \\*\\/",
    dialect = JavaScript
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\/\\*! tailwindcss .*? \\*\\/", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "<script type=\"module\".*?<\\/script>",
    dialect = JavaScript
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "<script type=\"module\".*?<\\/script>",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "<!--sponsorsstart-->[\\s\\S]*?<!--sponsorsend-->",
    dialect = JavaScript
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "<!--sponsorsstart-->[\\s\\S]*?<!--sponsorsend-->",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "<!--[\\S\\s]*?-->", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "<!--[\\S\\s]*?-->", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "<svg.*?octicon-code-square.*?>.*?<\\/svg>\\s*(?<dependentsCount>[\\d,]+)\\s*Repositories\\s*<\\/a>",
    dialect = JavaScript
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "<svg.*?octicon-code-square.*?>.*?<\\/svg>\\s*(?<dependentsCount>[\\d,]+)\\s*Repositories\\s*<\\/a>",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "expect\\(.*?\\)\\.(not\\.)?(\\w+)",
    dialect = JavaScript
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "expect\\(.*?\\)\\.(not\\.)?(\\w+)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "Co-authored-by:\\s*([^<]+)\\s*<[^>]+>",
    dialect = JavaScript
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "Co-authored-by:\\s*([^<]+)\\s*<[^>]+>",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "=\\s*(.)", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "=\\s*(.)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, ",\\s*", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, ",\\s*", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\?.*", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\?.*", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\n\\s*", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\n\\s*", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "-git\\..*", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "-git\\..*", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\/\\/.*", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\/\\/.*", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "#.*", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "#.*", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\n.*", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\n.*", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "import\\s*['\"]@vite\\/env['\"]",
    dialect = JavaScript
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "import\\s*['\"]@vite\\/env['\"]", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "\\n\\/\\/\\s*#region wasm code: (.+) \\((.+)\\)(.*)\\n[\\s\\S]+?\\/\\/[\\s+]*#endregion\\n",
    dialect = JavaScript
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "\\n\\/\\/\\s*#region wasm code: (.+) \\((.+)\\)(.*)\\n[\\s\\S]+?\\/\\/[\\s+]*#endregion\\n",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "Reflect\\w*=\"([^\"]+)\"", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "Reflect\\w*=\"([^\"]+)\"", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "const\\s*\\(([\\s\\S]*?)\\n\\)",
    dialect = JavaScript
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "const\\s*\\(([\\s\\S]*?)\\n\\)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "<body[^>]*>([\\s\\S]*)<\\/body>",
    dialect = JavaScript
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "<body[^>]*>([\\s\\S]*)<\\/body>", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "url\\(\\s*\"([^\"]*)\"\\s*\\)",
    dialect = JavaScript
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "url\\(\\s*\"([^\"]*)\"\\s*\\)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "url\\(\\s*'([^']*)'\\s*\\)", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "url\\(\\s*'([^']*)'\\s*\\)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 6882usize,
        id: "2daeb34cb2363139",
        pattern: "\\/chunk-[A-Z\\d]{8}\\.js",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/importAnalysis.ts",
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
        index: 5154usize,
        id: "3c14a579357fca58",
        pattern: "Seed: {8}(-?\\d+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/e2e/Utils.ts",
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
        index: 13466usize,
        id: "f5aabff71d7dbc6c",
        pattern: "import[\\s\\S]*?['\"](.{3,}?)['\"]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-node/src/get-module-dependencies.ts",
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
        index: 4222usize,
        id: "11972264e89d3e21",
        pattern: "<!--teamstart-->[\\s\\S]*?<!--teamend-->",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/tools/update-readme.js",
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
        index: 8495usize,
        id: "3f4db80198e827a8",
        pattern: "\\{\\/\\*[\\s\\S]*?\\*\\/\\}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/mdx/src/satteri/charset.ts",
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
        index: 7374usize,
        id: "418def1987d89e5a",
        pattern: "\\[.*?\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-cli/src/commands/help/index.ts",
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
        index: 6851usize,
        id: "4ad5765b4a195adc",
        pattern: "\\/\\*.*?\\*\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/func-call-spacing.js",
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
        index: 4205usize,
        id: "5bbec373e69506bf",
        pattern: "<!--.*?-->",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/scripts/lint-changelog.js",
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
        index: 4480usize,
        id: "95e34c8e9a447969",
        pattern: "<title>.*?<\\/title>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/create-vite/src/index.ts",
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
        index: 4473usize,
        id: "9c87cee29f775b27",
        pattern: "<template id=\"playwrightReportBase64\">[\\s\\S]*?<\\/template>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright/src/reporters/html.ts",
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
        index: 6847usize,
        id: "a6645541f3094cda",
        pattern: "\\/\\*! tailwindcss .*? \\*\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/integrations/utils.ts",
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
        index: 4449usize,
        id: "aee89af43e2c75a8",
        pattern: "<script type=\"module\".*?<\\/script>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/plugin-legacy/src/index.ts",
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
        index: 4221usize,
        id: "bed6349836022021",
        pattern: "<!--sponsorsstart-->[\\s\\S]*?<!--sponsorsend-->",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/tools/update-readme.js",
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
        index: 4207usize,
        id: "e7d9915fb71e22c1",
        pattern: "<!--[\\S\\s]*?-->",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/scripts/release-helpers.js",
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
        index: 4472usize,
        id: "0db008909932b35f",
        pattern: "<svg.*?octicon-code-square.*?>.*?<\\/svg>\\s*(?<dependentsCount>[\\d,]+)\\s*Repositories\\s*<\\/a>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/scripts/release/steps/update-dependents-count.js",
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
        index: 13256usize,
        id: "de479cd1e1ad7924",
        pattern: "expect\\(.*?\\)\\.(not\\.)?(\\w+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright/src/reporters/junit.ts",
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
        index: 4775usize,
        id: "5d0523ad355d0ab3",
        pattern: "Co-authored-by:\\s*([^<]+)\\s*<[^>]+>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/utils/changelog.js",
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
        index: 4503usize,
        id: "d8379262d6c87b46",
        pattern: "=\\s*(.)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/html.ts",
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
        index: 3279usize,
        id: "0c61159531b7d9e8",
        pattern: ",\\s*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/commands/token.js",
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
        index: 6931usize,
        id: "18cc663c131e76a4",
        pattern: "\\?.*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/ManifestPlugin.js",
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
        index: 8090usize,
        id: "44539cb76b9442ac",
        pattern: "\\n\\s*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/errors/zod-error-map.ts",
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
        index: 3396usize,
        id: "77986a710f6c51e6",
        pattern: "-git\\..*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-core/sources/TelemetryManager.ts",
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
        index: 6870usize,
        id: "8fa46cd8653b21d9",
        pattern: "\\/\\/.*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-haste-map/src/lib/dependencyExtractor.ts",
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
        index: 319usize,
        id: "cc7c9317d3b81ada",
        pattern: "#.*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/arborist/lib/yarn-lock.js",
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
        index: 8069usize,
        id: "d738793da133b51b",
        pattern: "\\n.*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-pnp/sources/loader/makeApi.ts",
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
        index: 13472usize,
        id: "88f150437c6e9acf",
        pattern: "import\\s*['\"]@vite\\/env['\"]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/clientInjections.ts",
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
        index: 8083usize,
        id: "92ed3548d766a370",
        pattern: "\\n\\/\\/\\s*#region wasm code: (.+) \\((.+)\\)(.*)\\n[\\s\\S]+?\\/\\/[\\s+]*#endregion\\n",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-wasm-code.js",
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
        index: 5117usize,
        id: "efad4421e3895862",
        pattern: "Reflect\\w*=\"([^\"]+)\"",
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
        index: 13164usize,
        id: "be877e8def6e7afe",
        pattern: "const\\s*\\(([\\s\\S]*?)\\n\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/TypeScript/blob/5739027c9a7df24e27123f453a50c011b37717b6/Herebyfile.mjs",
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
        index: 4374usize,
        id: "5be2ca2c5a62fa55",
        pattern: "<body[^>]*>([\\s\\S]*)<\\/body>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/utils/llms/build.js",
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
        index: 13854usize,
        id: "3ed5da4c89fc14e8",
        pattern: "url\\(\\s*\"([^\"]*)\"\\s*\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/trace/snapshotRenderer.ts",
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
        index: 13855usize,
        id: "cfd464d6c6bf8319",
        pattern: "url\\(\\s*'([^']*)'\\s*\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/trace/snapshotRenderer.ts",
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
    fn setup_native_2daeb34cb2363139(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2DAEB34CB2363139,
        GROUP_NAME,
        "count_javascript_chunk_a_z_d_2daeb34cb2363139"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2daeb34cb2363139)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2daeb34cb2363139)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2daeb34cb2363139)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2daeb34cb2363139)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2daeb34cb2363139)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2daeb34cb2363139)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2daeb34cb2363139)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2daeb34cb2363139)]
    #[bench::space_run(args = (8usize), setup = setup_native_2daeb34cb2363139)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2daeb34cb2363139)]
    #[bench::alternating(args = (10usize), setup = setup_native_2daeb34cb2363139)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2daeb34cb2363139)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2daeb34cb2363139)]
    fn native_2daeb34cb2363139(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2daeb34cb2363139"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2daeb34cb2363139(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2DAEB34CB2363139,
        GROUP_NAME,
        "count_rust_chunk_a_z_d_2daeb34cb2363139"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2daeb34cb2363139)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2daeb34cb2363139)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2daeb34cb2363139)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2daeb34cb2363139)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2daeb34cb2363139)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2daeb34cb2363139)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2daeb34cb2363139)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2daeb34cb2363139)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2daeb34cb2363139)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2daeb34cb2363139)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2daeb34cb2363139)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2daeb34cb2363139)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2daeb34cb2363139)]
    fn rust_2daeb34cb2363139(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2daeb34cb2363139"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2daeb34cb2363139(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2DAEB34CB2363139,
        GROUP_NAME,
        "count_rust_chunk_a_z_d_2daeb34cb2363139"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2daeb34cb2363139)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2daeb34cb2363139)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2daeb34cb2363139)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2daeb34cb2363139)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2daeb34cb2363139)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2daeb34cb2363139)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2daeb34cb2363139)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2daeb34cb2363139)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2daeb34cb2363139)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2daeb34cb2363139)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2daeb34cb2363139)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2daeb34cb2363139)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2daeb34cb2363139)]
    fn reference_2daeb34cb2363139(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2daeb34cb2363139"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3c14a579357fca58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3C14A579357FCA58,
        GROUP_NAME,
        "count_javascript_seed_8_d_3c14a579357fca58"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3c14a579357fca58)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3c14a579357fca58)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3c14a579357fca58)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3c14a579357fca58)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3c14a579357fca58)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3c14a579357fca58)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3c14a579357fca58)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3c14a579357fca58)]
    #[bench::space_run(args = (8usize), setup = setup_native_3c14a579357fca58)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3c14a579357fca58)]
    #[bench::alternating(args = (10usize), setup = setup_native_3c14a579357fca58)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3c14a579357fca58)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3c14a579357fca58)]
    fn native_3c14a579357fca58(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3c14a579357fca58"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3c14a579357fca58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3C14A579357FCA58,
        GROUP_NAME,
        "count_rust_seed_8_d_3c14a579357fca58"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3c14a579357fca58)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3c14a579357fca58)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3c14a579357fca58)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3c14a579357fca58)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3c14a579357fca58)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3c14a579357fca58)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3c14a579357fca58)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3c14a579357fca58)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3c14a579357fca58)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3c14a579357fca58)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3c14a579357fca58)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3c14a579357fca58)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3c14a579357fca58)]
    fn rust_3c14a579357fca58(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3c14a579357fca58"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3c14a579357fca58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3C14A579357FCA58,
        GROUP_NAME,
        "count_rust_seed_8_d_3c14a579357fca58"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3c14a579357fca58)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3c14a579357fca58)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3c14a579357fca58)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3c14a579357fca58)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3c14a579357fca58)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3c14a579357fca58)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3c14a579357fca58)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3c14a579357fca58)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3c14a579357fca58)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3c14a579357fca58)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3c14a579357fca58)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3c14a579357fca58)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3c14a579357fca58)]
    fn reference_3c14a579357fca58(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3c14a579357fca58"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f5aabff71d7dbc6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F5AABFF71D7DBC6C,
        GROUP_NAME,
        "count_javascript_import_s_s_3_f5aabff71d7dbc6c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f5aabff71d7dbc6c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f5aabff71d7dbc6c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f5aabff71d7dbc6c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f5aabff71d7dbc6c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f5aabff71d7dbc6c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f5aabff71d7dbc6c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f5aabff71d7dbc6c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f5aabff71d7dbc6c)]
    #[bench::space_run(args = (8usize), setup = setup_native_f5aabff71d7dbc6c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f5aabff71d7dbc6c)]
    #[bench::alternating(args = (10usize), setup = setup_native_f5aabff71d7dbc6c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f5aabff71d7dbc6c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f5aabff71d7dbc6c)]
    fn native_f5aabff71d7dbc6c(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f5aabff71d7dbc6c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f5aabff71d7dbc6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F5AABFF71D7DBC6C,
        GROUP_NAME,
        "count_rust_import_s_s_3_f5aabff71d7dbc6c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f5aabff71d7dbc6c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f5aabff71d7dbc6c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f5aabff71d7dbc6c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f5aabff71d7dbc6c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f5aabff71d7dbc6c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f5aabff71d7dbc6c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f5aabff71d7dbc6c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f5aabff71d7dbc6c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f5aabff71d7dbc6c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f5aabff71d7dbc6c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f5aabff71d7dbc6c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f5aabff71d7dbc6c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f5aabff71d7dbc6c)]
    fn rust_f5aabff71d7dbc6c(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f5aabff71d7dbc6c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f5aabff71d7dbc6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F5AABFF71D7DBC6C,
        GROUP_NAME,
        "count_rust_import_s_s_3_f5aabff71d7dbc6c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f5aabff71d7dbc6c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f5aabff71d7dbc6c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f5aabff71d7dbc6c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f5aabff71d7dbc6c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f5aabff71d7dbc6c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f5aabff71d7dbc6c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f5aabff71d7dbc6c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f5aabff71d7dbc6c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f5aabff71d7dbc6c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f5aabff71d7dbc6c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f5aabff71d7dbc6c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f5aabff71d7dbc6c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f5aabff71d7dbc6c)]
    fn reference_f5aabff71d7dbc6c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f5aabff71d7dbc6c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_11972264e89d3e21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_11972264E89D3E21,
        GROUP_NAME,
        "count_rust_teamstart_s_s_teamend_11972264e89d3e21"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_11972264e89d3e21)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_11972264e89d3e21)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_11972264e89d3e21)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_11972264e89d3e21)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_11972264e89d3e21)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_11972264e89d3e21)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_11972264e89d3e21)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_11972264e89d3e21)]
    #[bench::space_run(args = (8usize), setup = setup_rust_11972264e89d3e21)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_11972264e89d3e21)]
    #[bench::alternating(args = (10usize), setup = setup_rust_11972264e89d3e21)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_11972264e89d3e21)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_11972264e89d3e21)]
    fn rust_11972264e89d3e21(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_11972264e89d3e21"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_11972264e89d3e21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_11972264E89D3E21,
        GROUP_NAME,
        "count_rust_teamstart_s_s_teamend_11972264e89d3e21"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_11972264e89d3e21)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_11972264e89d3e21)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_11972264e89d3e21)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_11972264e89d3e21)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_11972264e89d3e21)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_11972264e89d3e21)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_11972264e89d3e21)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_11972264e89d3e21)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_11972264e89d3e21)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_11972264e89d3e21)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_11972264e89d3e21)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_11972264e89d3e21)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_11972264e89d3e21)]
    fn reference_11972264e89d3e21(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_11972264e89d3e21"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3f4db80198e827a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3F4DB80198E827A8, GROUP_NAME, "count_rust_s_s_3f4db80198e827a8")]
    #[bench::empty(args = (0usize), setup = setup_rust_3f4db80198e827a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3f4db80198e827a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3f4db80198e827a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3f4db80198e827a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3f4db80198e827a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3f4db80198e827a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3f4db80198e827a8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3f4db80198e827a8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3f4db80198e827a8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3f4db80198e827a8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3f4db80198e827a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3f4db80198e827a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3f4db80198e827a8)]
    fn rust_3f4db80198e827a8(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3f4db80198e827a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3f4db80198e827a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3F4DB80198E827A8,
        GROUP_NAME,
        "count_rust_s_s_3f4db80198e827a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3f4db80198e827a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3f4db80198e827a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3f4db80198e827a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3f4db80198e827a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3f4db80198e827a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3f4db80198e827a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3f4db80198e827a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3f4db80198e827a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3f4db80198e827a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3f4db80198e827a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3f4db80198e827a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3f4db80198e827a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3f4db80198e827a8)]
    fn reference_3f4db80198e827a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3f4db80198e827a8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_418def1987d89e5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_418DEF1987D89E5A,
        GROUP_NAME,
        "count_javascript_pattern_418def1987d89e5a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_418def1987d89e5a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_418def1987d89e5a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_418def1987d89e5a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_418def1987d89e5a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_418def1987d89e5a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_418def1987d89e5a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_418def1987d89e5a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_418def1987d89e5a)]
    #[bench::space_run(args = (8usize), setup = setup_native_418def1987d89e5a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_418def1987d89e5a)]
    #[bench::alternating(args = (10usize), setup = setup_native_418def1987d89e5a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_418def1987d89e5a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_418def1987d89e5a)]
    fn native_418def1987d89e5a(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_418def1987d89e5a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_418def1987d89e5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_418DEF1987D89E5A,
        GROUP_NAME,
        "count_rust_pattern_418def1987d89e5a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_418def1987d89e5a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_418def1987d89e5a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_418def1987d89e5a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_418def1987d89e5a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_418def1987d89e5a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_418def1987d89e5a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_418def1987d89e5a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_418def1987d89e5a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_418def1987d89e5a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_418def1987d89e5a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_418def1987d89e5a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_418def1987d89e5a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_418def1987d89e5a)]
    fn rust_418def1987d89e5a(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_418def1987d89e5a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_418def1987d89e5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_418DEF1987D89E5A,
        GROUP_NAME,
        "count_rust_pattern_418def1987d89e5a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_418def1987d89e5a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_418def1987d89e5a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_418def1987d89e5a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_418def1987d89e5a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_418def1987d89e5a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_418def1987d89e5a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_418def1987d89e5a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_418def1987d89e5a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_418def1987d89e5a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_418def1987d89e5a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_418def1987d89e5a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_418def1987d89e5a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_418def1987d89e5a)]
    fn reference_418def1987d89e5a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_418def1987d89e5a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4ad5765b4a195adc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4AD5765B4A195ADC,
        GROUP_NAME,
        "count_javascript_pattern_4ad5765b4a195adc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4ad5765b4a195adc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4ad5765b4a195adc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4ad5765b4a195adc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4ad5765b4a195adc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4ad5765b4a195adc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4ad5765b4a195adc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4ad5765b4a195adc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4ad5765b4a195adc)]
    #[bench::space_run(args = (8usize), setup = setup_native_4ad5765b4a195adc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4ad5765b4a195adc)]
    #[bench::alternating(args = (10usize), setup = setup_native_4ad5765b4a195adc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4ad5765b4a195adc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4ad5765b4a195adc)]
    fn native_4ad5765b4a195adc(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4ad5765b4a195adc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4ad5765b4a195adc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4AD5765B4A195ADC,
        GROUP_NAME,
        "count_rust_pattern_4ad5765b4a195adc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4ad5765b4a195adc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4ad5765b4a195adc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4ad5765b4a195adc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4ad5765b4a195adc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4ad5765b4a195adc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4ad5765b4a195adc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4ad5765b4a195adc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4ad5765b4a195adc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4ad5765b4a195adc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4ad5765b4a195adc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4ad5765b4a195adc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4ad5765b4a195adc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4ad5765b4a195adc)]
    fn rust_4ad5765b4a195adc(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4ad5765b4a195adc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4ad5765b4a195adc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4AD5765B4A195ADC,
        GROUP_NAME,
        "count_rust_pattern_4ad5765b4a195adc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4ad5765b4a195adc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4ad5765b4a195adc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4ad5765b4a195adc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4ad5765b4a195adc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4ad5765b4a195adc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4ad5765b4a195adc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4ad5765b4a195adc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4ad5765b4a195adc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4ad5765b4a195adc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4ad5765b4a195adc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4ad5765b4a195adc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4ad5765b4a195adc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4ad5765b4a195adc)]
    fn reference_4ad5765b4a195adc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4ad5765b4a195adc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5bbec373e69506bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5BBEC373E69506BF,
        GROUP_NAME,
        "count_javascript_pattern_5bbec373e69506bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5bbec373e69506bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5bbec373e69506bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5bbec373e69506bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5bbec373e69506bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5bbec373e69506bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5bbec373e69506bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5bbec373e69506bf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5bbec373e69506bf)]
    #[bench::space_run(args = (8usize), setup = setup_native_5bbec373e69506bf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5bbec373e69506bf)]
    #[bench::alternating(args = (10usize), setup = setup_native_5bbec373e69506bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5bbec373e69506bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5bbec373e69506bf)]
    fn native_5bbec373e69506bf(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5bbec373e69506bf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5bbec373e69506bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5BBEC373E69506BF,
        GROUP_NAME,
        "count_rust_pattern_5bbec373e69506bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5bbec373e69506bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5bbec373e69506bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5bbec373e69506bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5bbec373e69506bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5bbec373e69506bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5bbec373e69506bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5bbec373e69506bf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5bbec373e69506bf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5bbec373e69506bf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5bbec373e69506bf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5bbec373e69506bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5bbec373e69506bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5bbec373e69506bf)]
    fn rust_5bbec373e69506bf(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5bbec373e69506bf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5bbec373e69506bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5BBEC373E69506BF,
        GROUP_NAME,
        "count_rust_pattern_5bbec373e69506bf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5bbec373e69506bf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5bbec373e69506bf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5bbec373e69506bf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5bbec373e69506bf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5bbec373e69506bf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5bbec373e69506bf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5bbec373e69506bf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5bbec373e69506bf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5bbec373e69506bf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5bbec373e69506bf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5bbec373e69506bf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5bbec373e69506bf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5bbec373e69506bf)]
    fn reference_5bbec373e69506bf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5bbec373e69506bf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_95e34c8e9a447969(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_95E34C8E9A447969,
        GROUP_NAME,
        "count_javascript_title_title_95e34c8e9a447969"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_95e34c8e9a447969)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_95e34c8e9a447969)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_95e34c8e9a447969)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_95e34c8e9a447969)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_95e34c8e9a447969)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_95e34c8e9a447969)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_95e34c8e9a447969)]
    #[bench::zero_run(args = (7usize), setup = setup_native_95e34c8e9a447969)]
    #[bench::space_run(args = (8usize), setup = setup_native_95e34c8e9a447969)]
    #[bench::newline_run(args = (9usize), setup = setup_native_95e34c8e9a447969)]
    #[bench::alternating(args = (10usize), setup = setup_native_95e34c8e9a447969)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_95e34c8e9a447969)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_95e34c8e9a447969)]
    fn native_95e34c8e9a447969(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_95e34c8e9a447969"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_95e34c8e9a447969(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_95E34C8E9A447969,
        GROUP_NAME,
        "count_rust_title_title_95e34c8e9a447969"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_95e34c8e9a447969)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_95e34c8e9a447969)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_95e34c8e9a447969)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_95e34c8e9a447969)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_95e34c8e9a447969)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_95e34c8e9a447969)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_95e34c8e9a447969)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_95e34c8e9a447969)]
    #[bench::space_run(args = (8usize), setup = setup_rust_95e34c8e9a447969)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_95e34c8e9a447969)]
    #[bench::alternating(args = (10usize), setup = setup_rust_95e34c8e9a447969)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_95e34c8e9a447969)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_95e34c8e9a447969)]
    fn rust_95e34c8e9a447969(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_95e34c8e9a447969"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_95e34c8e9a447969(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_95E34C8E9A447969,
        GROUP_NAME,
        "count_rust_title_title_95e34c8e9a447969"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_95e34c8e9a447969)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_95e34c8e9a447969)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_95e34c8e9a447969)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_95e34c8e9a447969)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_95e34c8e9a447969)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_95e34c8e9a447969)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_95e34c8e9a447969)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_95e34c8e9a447969)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_95e34c8e9a447969)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_95e34c8e9a447969)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_95e34c8e9a447969)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_95e34c8e9a447969)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_95e34c8e9a447969)]
    fn reference_95e34c8e9a447969(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_95e34c8e9a447969"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9c87cee29f775b27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9C87CEE29F775B27,
        GROUP_NAME,
        "count_rust_template_id_playwrightreport_9c87cee29f775b27"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9c87cee29f775b27)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9c87cee29f775b27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9c87cee29f775b27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9c87cee29f775b27)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9c87cee29f775b27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9c87cee29f775b27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9c87cee29f775b27)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9c87cee29f775b27)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9c87cee29f775b27)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9c87cee29f775b27)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9c87cee29f775b27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9c87cee29f775b27)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9c87cee29f775b27)]
    fn rust_9c87cee29f775b27(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9c87cee29f775b27"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9c87cee29f775b27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9C87CEE29F775B27,
        GROUP_NAME,
        "count_rust_template_id_playwrightreport_9c87cee29f775b27"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9c87cee29f775b27)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9c87cee29f775b27)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9c87cee29f775b27)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9c87cee29f775b27)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9c87cee29f775b27)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9c87cee29f775b27)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9c87cee29f775b27)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9c87cee29f775b27)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9c87cee29f775b27)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9c87cee29f775b27)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9c87cee29f775b27)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9c87cee29f775b27)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9c87cee29f775b27)]
    fn reference_9c87cee29f775b27(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9c87cee29f775b27"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a6645541f3094cda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A6645541F3094CDA,
        GROUP_NAME,
        "count_javascript_tailwindcss_a6645541f3094cda"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a6645541f3094cda)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a6645541f3094cda)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a6645541f3094cda)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a6645541f3094cda)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a6645541f3094cda)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a6645541f3094cda)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a6645541f3094cda)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a6645541f3094cda)]
    #[bench::space_run(args = (8usize), setup = setup_native_a6645541f3094cda)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a6645541f3094cda)]
    #[bench::alternating(args = (10usize), setup = setup_native_a6645541f3094cda)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a6645541f3094cda)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a6645541f3094cda)]
    fn native_a6645541f3094cda(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a6645541f3094cda"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a6645541f3094cda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A6645541F3094CDA,
        GROUP_NAME,
        "count_rust_tailwindcss_a6645541f3094cda"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a6645541f3094cda)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a6645541f3094cda)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a6645541f3094cda)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a6645541f3094cda)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a6645541f3094cda)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a6645541f3094cda)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a6645541f3094cda)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a6645541f3094cda)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a6645541f3094cda)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a6645541f3094cda)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a6645541f3094cda)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a6645541f3094cda)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a6645541f3094cda)]
    fn rust_a6645541f3094cda(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a6645541f3094cda"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a6645541f3094cda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A6645541F3094CDA,
        GROUP_NAME,
        "count_rust_tailwindcss_a6645541f3094cda"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a6645541f3094cda)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a6645541f3094cda)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a6645541f3094cda)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a6645541f3094cda)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a6645541f3094cda)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a6645541f3094cda)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a6645541f3094cda)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a6645541f3094cda)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a6645541f3094cda)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a6645541f3094cda)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a6645541f3094cda)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a6645541f3094cda)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a6645541f3094cda)]
    fn reference_a6645541f3094cda(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a6645541f3094cda"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aee89af43e2c75a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AEE89AF43E2C75A8,
        GROUP_NAME,
        "count_javascript_script_type_module_script_aee89af43e2c75a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aee89af43e2c75a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aee89af43e2c75a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aee89af43e2c75a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aee89af43e2c75a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aee89af43e2c75a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aee89af43e2c75a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aee89af43e2c75a8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aee89af43e2c75a8)]
    #[bench::space_run(args = (8usize), setup = setup_native_aee89af43e2c75a8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aee89af43e2c75a8)]
    #[bench::alternating(args = (10usize), setup = setup_native_aee89af43e2c75a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aee89af43e2c75a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aee89af43e2c75a8)]
    fn native_aee89af43e2c75a8(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aee89af43e2c75a8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aee89af43e2c75a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AEE89AF43E2C75A8,
        GROUP_NAME,
        "count_rust_script_type_module_script_aee89af43e2c75a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aee89af43e2c75a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aee89af43e2c75a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aee89af43e2c75a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aee89af43e2c75a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aee89af43e2c75a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aee89af43e2c75a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aee89af43e2c75a8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aee89af43e2c75a8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aee89af43e2c75a8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aee89af43e2c75a8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aee89af43e2c75a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aee89af43e2c75a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aee89af43e2c75a8)]
    fn rust_aee89af43e2c75a8(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aee89af43e2c75a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aee89af43e2c75a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AEE89AF43E2C75A8,
        GROUP_NAME,
        "count_rust_script_type_module_script_aee89af43e2c75a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aee89af43e2c75a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aee89af43e2c75a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aee89af43e2c75a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aee89af43e2c75a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aee89af43e2c75a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aee89af43e2c75a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aee89af43e2c75a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aee89af43e2c75a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aee89af43e2c75a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aee89af43e2c75a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aee89af43e2c75a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aee89af43e2c75a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aee89af43e2c75a8)]
    fn reference_aee89af43e2c75a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aee89af43e2c75a8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bed6349836022021(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BED6349836022021,
        GROUP_NAME,
        "count_rust_sponsorsstart_s_s_sponsorsen_bed6349836022021"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bed6349836022021)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bed6349836022021)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bed6349836022021)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bed6349836022021)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bed6349836022021)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bed6349836022021)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bed6349836022021)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bed6349836022021)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bed6349836022021)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bed6349836022021)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bed6349836022021)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bed6349836022021)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bed6349836022021)]
    fn rust_bed6349836022021(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bed6349836022021"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bed6349836022021(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BED6349836022021,
        GROUP_NAME,
        "count_rust_sponsorsstart_s_s_sponsorsen_bed6349836022021"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bed6349836022021)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bed6349836022021)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bed6349836022021)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bed6349836022021)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bed6349836022021)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bed6349836022021)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bed6349836022021)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bed6349836022021)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bed6349836022021)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bed6349836022021)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bed6349836022021)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bed6349836022021)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bed6349836022021)]
    fn reference_bed6349836022021(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bed6349836022021"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e7d9915fb71e22c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E7D9915FB71E22C1, GROUP_NAME, "count_rust_s_s_e7d9915fb71e22c1")]
    #[bench::empty(args = (0usize), setup = setup_rust_e7d9915fb71e22c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e7d9915fb71e22c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e7d9915fb71e22c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e7d9915fb71e22c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e7d9915fb71e22c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e7d9915fb71e22c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e7d9915fb71e22c1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e7d9915fb71e22c1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e7d9915fb71e22c1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e7d9915fb71e22c1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e7d9915fb71e22c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e7d9915fb71e22c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e7d9915fb71e22c1)]
    fn rust_e7d9915fb71e22c1(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e7d9915fb71e22c1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e7d9915fb71e22c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E7D9915FB71E22C1,
        GROUP_NAME,
        "count_rust_s_s_e7d9915fb71e22c1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e7d9915fb71e22c1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e7d9915fb71e22c1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e7d9915fb71e22c1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e7d9915fb71e22c1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e7d9915fb71e22c1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e7d9915fb71e22c1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e7d9915fb71e22c1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e7d9915fb71e22c1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e7d9915fb71e22c1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e7d9915fb71e22c1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e7d9915fb71e22c1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e7d9915fb71e22c1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e7d9915fb71e22c1)]
    fn reference_e7d9915fb71e22c1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e7d9915fb71e22c1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0db008909932b35f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0DB008909932B35F,
        GROUP_NAME,
        "count_javascript_svg_octicon_code_square_0db008909932b35f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0db008909932b35f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0db008909932b35f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0db008909932b35f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0db008909932b35f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0db008909932b35f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0db008909932b35f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0db008909932b35f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0db008909932b35f)]
    #[bench::space_run(args = (8usize), setup = setup_native_0db008909932b35f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0db008909932b35f)]
    #[bench::alternating(args = (10usize), setup = setup_native_0db008909932b35f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0db008909932b35f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0db008909932b35f)]
    fn native_0db008909932b35f(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0db008909932b35f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0db008909932b35f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0DB008909932B35F,
        GROUP_NAME,
        "count_rust_svg_octicon_code_square_0db008909932b35f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0db008909932b35f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0db008909932b35f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0db008909932b35f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0db008909932b35f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0db008909932b35f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0db008909932b35f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0db008909932b35f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0db008909932b35f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0db008909932b35f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0db008909932b35f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0db008909932b35f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0db008909932b35f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0db008909932b35f)]
    fn rust_0db008909932b35f(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0db008909932b35f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0db008909932b35f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0DB008909932B35F,
        GROUP_NAME,
        "count_rust_svg_octicon_code_square_0db008909932b35f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0db008909932b35f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0db008909932b35f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0db008909932b35f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0db008909932b35f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0db008909932b35f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0db008909932b35f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0db008909932b35f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0db008909932b35f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0db008909932b35f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0db008909932b35f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0db008909932b35f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0db008909932b35f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0db008909932b35f)]
    fn reference_0db008909932b35f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0db008909932b35f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_de479cd1e1ad7924(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DE479CD1E1AD7924,
        GROUP_NAME,
        "count_javascript_expect_not_w_de479cd1e1ad7924"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_de479cd1e1ad7924)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_de479cd1e1ad7924)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_de479cd1e1ad7924)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_de479cd1e1ad7924)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_de479cd1e1ad7924)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_de479cd1e1ad7924)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_de479cd1e1ad7924)]
    #[bench::zero_run(args = (7usize), setup = setup_native_de479cd1e1ad7924)]
    #[bench::space_run(args = (8usize), setup = setup_native_de479cd1e1ad7924)]
    #[bench::newline_run(args = (9usize), setup = setup_native_de479cd1e1ad7924)]
    #[bench::alternating(args = (10usize), setup = setup_native_de479cd1e1ad7924)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_de479cd1e1ad7924)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_de479cd1e1ad7924)]
    fn native_de479cd1e1ad7924(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_de479cd1e1ad7924"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_de479cd1e1ad7924(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DE479CD1E1AD7924,
        GROUP_NAME,
        "count_rust_expect_not_w_de479cd1e1ad7924"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_de479cd1e1ad7924)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_de479cd1e1ad7924)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_de479cd1e1ad7924)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_de479cd1e1ad7924)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_de479cd1e1ad7924)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_de479cd1e1ad7924)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_de479cd1e1ad7924)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_de479cd1e1ad7924)]
    #[bench::space_run(args = (8usize), setup = setup_rust_de479cd1e1ad7924)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_de479cd1e1ad7924)]
    #[bench::alternating(args = (10usize), setup = setup_rust_de479cd1e1ad7924)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_de479cd1e1ad7924)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_de479cd1e1ad7924)]
    fn rust_de479cd1e1ad7924(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_de479cd1e1ad7924"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_de479cd1e1ad7924(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DE479CD1E1AD7924,
        GROUP_NAME,
        "count_rust_expect_not_w_de479cd1e1ad7924"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_de479cd1e1ad7924)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_de479cd1e1ad7924)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_de479cd1e1ad7924)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_de479cd1e1ad7924)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_de479cd1e1ad7924)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_de479cd1e1ad7924)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_de479cd1e1ad7924)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_de479cd1e1ad7924)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_de479cd1e1ad7924)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_de479cd1e1ad7924)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_de479cd1e1ad7924)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_de479cd1e1ad7924)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_de479cd1e1ad7924)]
    fn reference_de479cd1e1ad7924(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_de479cd1e1ad7924"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5d0523ad355d0ab3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5D0523AD355D0AB3,
        GROUP_NAME,
        "count_javascript_co_authored_by_s_5d0523ad355d0ab3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5d0523ad355d0ab3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5d0523ad355d0ab3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5d0523ad355d0ab3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5d0523ad355d0ab3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5d0523ad355d0ab3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5d0523ad355d0ab3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5d0523ad355d0ab3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5d0523ad355d0ab3)]
    #[bench::space_run(args = (8usize), setup = setup_native_5d0523ad355d0ab3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5d0523ad355d0ab3)]
    #[bench::alternating(args = (10usize), setup = setup_native_5d0523ad355d0ab3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5d0523ad355d0ab3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5d0523ad355d0ab3)]
    fn native_5d0523ad355d0ab3(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5d0523ad355d0ab3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5d0523ad355d0ab3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5D0523AD355D0AB3,
        GROUP_NAME,
        "count_rust_co_authored_by_s_5d0523ad355d0ab3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5d0523ad355d0ab3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5d0523ad355d0ab3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5d0523ad355d0ab3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5d0523ad355d0ab3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5d0523ad355d0ab3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5d0523ad355d0ab3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5d0523ad355d0ab3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5d0523ad355d0ab3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5d0523ad355d0ab3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5d0523ad355d0ab3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5d0523ad355d0ab3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5d0523ad355d0ab3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5d0523ad355d0ab3)]
    fn rust_5d0523ad355d0ab3(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5d0523ad355d0ab3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5d0523ad355d0ab3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5D0523AD355D0AB3,
        GROUP_NAME,
        "count_rust_co_authored_by_s_5d0523ad355d0ab3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5d0523ad355d0ab3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5d0523ad355d0ab3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5d0523ad355d0ab3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5d0523ad355d0ab3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5d0523ad355d0ab3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5d0523ad355d0ab3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5d0523ad355d0ab3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5d0523ad355d0ab3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5d0523ad355d0ab3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5d0523ad355d0ab3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5d0523ad355d0ab3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5d0523ad355d0ab3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5d0523ad355d0ab3)]
    fn reference_5d0523ad355d0ab3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5d0523ad355d0ab3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d8379262d6c87b46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D8379262D6C87B46,
        GROUP_NAME,
        "count_javascript_s_d8379262d6c87b46"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d8379262d6c87b46)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d8379262d6c87b46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d8379262d6c87b46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d8379262d6c87b46)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d8379262d6c87b46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d8379262d6c87b46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d8379262d6c87b46)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d8379262d6c87b46)]
    #[bench::space_run(args = (8usize), setup = setup_native_d8379262d6c87b46)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d8379262d6c87b46)]
    #[bench::alternating(args = (10usize), setup = setup_native_d8379262d6c87b46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d8379262d6c87b46)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d8379262d6c87b46)]
    fn native_d8379262d6c87b46(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d8379262d6c87b46"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d8379262d6c87b46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D8379262D6C87B46, GROUP_NAME, "count_rust_s_d8379262d6c87b46")]
    #[bench::empty(args = (0usize), setup = setup_rust_d8379262d6c87b46)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d8379262d6c87b46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d8379262d6c87b46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d8379262d6c87b46)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d8379262d6c87b46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d8379262d6c87b46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d8379262d6c87b46)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d8379262d6c87b46)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d8379262d6c87b46)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d8379262d6c87b46)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d8379262d6c87b46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d8379262d6c87b46)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d8379262d6c87b46)]
    fn rust_d8379262d6c87b46(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d8379262d6c87b46"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d8379262d6c87b46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D8379262D6C87B46,
        GROUP_NAME,
        "count_rust_s_d8379262d6c87b46"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d8379262d6c87b46)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d8379262d6c87b46)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d8379262d6c87b46)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d8379262d6c87b46)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d8379262d6c87b46)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d8379262d6c87b46)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d8379262d6c87b46)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d8379262d6c87b46)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d8379262d6c87b46)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d8379262d6c87b46)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d8379262d6c87b46)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d8379262d6c87b46)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d8379262d6c87b46)]
    fn reference_d8379262d6c87b46(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d8379262d6c87b46"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0c61159531b7d9e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0C61159531B7D9E8,
        GROUP_NAME,
        "count_javascript_s_0c61159531b7d9e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0c61159531b7d9e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0c61159531b7d9e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0c61159531b7d9e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0c61159531b7d9e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0c61159531b7d9e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0c61159531b7d9e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0c61159531b7d9e8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0c61159531b7d9e8)]
    #[bench::space_run(args = (8usize), setup = setup_native_0c61159531b7d9e8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0c61159531b7d9e8)]
    #[bench::alternating(args = (10usize), setup = setup_native_0c61159531b7d9e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0c61159531b7d9e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0c61159531b7d9e8)]
    fn native_0c61159531b7d9e8(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0c61159531b7d9e8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0c61159531b7d9e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0C61159531B7D9E8, GROUP_NAME, "count_rust_s_0c61159531b7d9e8")]
    #[bench::empty(args = (0usize), setup = setup_rust_0c61159531b7d9e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0c61159531b7d9e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0c61159531b7d9e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0c61159531b7d9e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0c61159531b7d9e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0c61159531b7d9e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0c61159531b7d9e8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0c61159531b7d9e8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0c61159531b7d9e8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0c61159531b7d9e8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0c61159531b7d9e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0c61159531b7d9e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0c61159531b7d9e8)]
    fn rust_0c61159531b7d9e8(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0c61159531b7d9e8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0c61159531b7d9e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0C61159531B7D9E8,
        GROUP_NAME,
        "count_rust_s_0c61159531b7d9e8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0c61159531b7d9e8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0c61159531b7d9e8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0c61159531b7d9e8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0c61159531b7d9e8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0c61159531b7d9e8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0c61159531b7d9e8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0c61159531b7d9e8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0c61159531b7d9e8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0c61159531b7d9e8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0c61159531b7d9e8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0c61159531b7d9e8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0c61159531b7d9e8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0c61159531b7d9e8)]
    fn reference_0c61159531b7d9e8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0c61159531b7d9e8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_18cc663c131e76a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_18CC663C131E76A4,
        GROUP_NAME,
        "count_javascript_pattern_18cc663c131e76a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_18cc663c131e76a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_18cc663c131e76a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_18cc663c131e76a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_18cc663c131e76a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_18cc663c131e76a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_18cc663c131e76a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_18cc663c131e76a4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_18cc663c131e76a4)]
    #[bench::space_run(args = (8usize), setup = setup_native_18cc663c131e76a4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_18cc663c131e76a4)]
    #[bench::alternating(args = (10usize), setup = setup_native_18cc663c131e76a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_18cc663c131e76a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_18cc663c131e76a4)]
    fn native_18cc663c131e76a4(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_18cc663c131e76a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_18cc663c131e76a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_18CC663C131E76A4,
        GROUP_NAME,
        "count_rust_pattern_18cc663c131e76a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_18cc663c131e76a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_18cc663c131e76a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_18cc663c131e76a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_18cc663c131e76a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_18cc663c131e76a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_18cc663c131e76a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_18cc663c131e76a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_18cc663c131e76a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_18cc663c131e76a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_18cc663c131e76a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_18cc663c131e76a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_18cc663c131e76a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_18cc663c131e76a4)]
    fn rust_18cc663c131e76a4(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_18cc663c131e76a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_18cc663c131e76a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_18CC663C131E76A4,
        GROUP_NAME,
        "count_rust_pattern_18cc663c131e76a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_18cc663c131e76a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_18cc663c131e76a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_18cc663c131e76a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_18cc663c131e76a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_18cc663c131e76a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_18cc663c131e76a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_18cc663c131e76a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_18cc663c131e76a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_18cc663c131e76a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_18cc663c131e76a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_18cc663c131e76a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_18cc663c131e76a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_18cc663c131e76a4)]
    fn reference_18cc663c131e76a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_18cc663c131e76a4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_44539cb76b9442ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_44539CB76B9442AC,
        GROUP_NAME,
        "count_javascript_n_s_44539cb76b9442ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_44539cb76b9442ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_44539cb76b9442ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_44539cb76b9442ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_44539cb76b9442ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_44539cb76b9442ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_44539cb76b9442ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_44539cb76b9442ac)]
    #[bench::zero_run(args = (7usize), setup = setup_native_44539cb76b9442ac)]
    #[bench::space_run(args = (8usize), setup = setup_native_44539cb76b9442ac)]
    #[bench::newline_run(args = (9usize), setup = setup_native_44539cb76b9442ac)]
    #[bench::alternating(args = (10usize), setup = setup_native_44539cb76b9442ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_44539cb76b9442ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_44539cb76b9442ac)]
    fn native_44539cb76b9442ac(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_44539cb76b9442ac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_44539cb76b9442ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_44539CB76B9442AC, GROUP_NAME, "count_rust_n_s_44539cb76b9442ac")]
    #[bench::empty(args = (0usize), setup = setup_rust_44539cb76b9442ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_44539cb76b9442ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_44539cb76b9442ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_44539cb76b9442ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_44539cb76b9442ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_44539cb76b9442ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_44539cb76b9442ac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_44539cb76b9442ac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_44539cb76b9442ac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_44539cb76b9442ac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_44539cb76b9442ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_44539cb76b9442ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_44539cb76b9442ac)]
    fn rust_44539cb76b9442ac(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_44539cb76b9442ac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_44539cb76b9442ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_44539CB76B9442AC,
        GROUP_NAME,
        "count_rust_n_s_44539cb76b9442ac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_44539cb76b9442ac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_44539cb76b9442ac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_44539cb76b9442ac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_44539cb76b9442ac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_44539cb76b9442ac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_44539cb76b9442ac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_44539cb76b9442ac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_44539cb76b9442ac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_44539cb76b9442ac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_44539cb76b9442ac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_44539cb76b9442ac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_44539cb76b9442ac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_44539cb76b9442ac)]
    fn reference_44539cb76b9442ac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_44539cb76b9442ac"
        );
        std::hint::black_box(result)
    }
    fn setup_native_77986a710f6c51e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_77986A710F6C51E6,
        GROUP_NAME,
        "count_javascript_git_77986a710f6c51e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_77986a710f6c51e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_77986a710f6c51e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_77986a710f6c51e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_77986a710f6c51e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_77986a710f6c51e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_77986a710f6c51e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_77986a710f6c51e6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_77986a710f6c51e6)]
    #[bench::space_run(args = (8usize), setup = setup_native_77986a710f6c51e6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_77986a710f6c51e6)]
    #[bench::alternating(args = (10usize), setup = setup_native_77986a710f6c51e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_77986a710f6c51e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_77986a710f6c51e6)]
    fn native_77986a710f6c51e6(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_77986a710f6c51e6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_77986a710f6c51e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_77986A710F6C51E6, GROUP_NAME, "count_rust_git_77986a710f6c51e6")]
    #[bench::empty(args = (0usize), setup = setup_rust_77986a710f6c51e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_77986a710f6c51e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_77986a710f6c51e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_77986a710f6c51e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_77986a710f6c51e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_77986a710f6c51e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_77986a710f6c51e6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_77986a710f6c51e6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_77986a710f6c51e6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_77986a710f6c51e6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_77986a710f6c51e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_77986a710f6c51e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_77986a710f6c51e6)]
    fn rust_77986a710f6c51e6(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_77986a710f6c51e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_77986a710f6c51e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_77986A710F6C51E6,
        GROUP_NAME,
        "count_rust_git_77986a710f6c51e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_77986a710f6c51e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_77986a710f6c51e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_77986a710f6c51e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_77986a710f6c51e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_77986a710f6c51e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_77986a710f6c51e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_77986a710f6c51e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_77986a710f6c51e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_77986a710f6c51e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_77986a710f6c51e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_77986a710f6c51e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_77986a710f6c51e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_77986a710f6c51e6)]
    fn reference_77986a710f6c51e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_77986a710f6c51e6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8fa46cd8653b21d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8FA46CD8653B21D9,
        GROUP_NAME,
        "count_javascript_pattern_8fa46cd8653b21d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8fa46cd8653b21d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8fa46cd8653b21d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8fa46cd8653b21d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8fa46cd8653b21d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8fa46cd8653b21d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8fa46cd8653b21d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8fa46cd8653b21d9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8fa46cd8653b21d9)]
    #[bench::space_run(args = (8usize), setup = setup_native_8fa46cd8653b21d9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8fa46cd8653b21d9)]
    #[bench::alternating(args = (10usize), setup = setup_native_8fa46cd8653b21d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8fa46cd8653b21d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8fa46cd8653b21d9)]
    fn native_8fa46cd8653b21d9(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8fa46cd8653b21d9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8fa46cd8653b21d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8FA46CD8653B21D9,
        GROUP_NAME,
        "count_rust_pattern_8fa46cd8653b21d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8fa46cd8653b21d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8fa46cd8653b21d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8fa46cd8653b21d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8fa46cd8653b21d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8fa46cd8653b21d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8fa46cd8653b21d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8fa46cd8653b21d9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8fa46cd8653b21d9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8fa46cd8653b21d9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8fa46cd8653b21d9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8fa46cd8653b21d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8fa46cd8653b21d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8fa46cd8653b21d9)]
    fn rust_8fa46cd8653b21d9(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8fa46cd8653b21d9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8fa46cd8653b21d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8FA46CD8653B21D9,
        GROUP_NAME,
        "count_rust_pattern_8fa46cd8653b21d9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8fa46cd8653b21d9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8fa46cd8653b21d9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8fa46cd8653b21d9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8fa46cd8653b21d9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8fa46cd8653b21d9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8fa46cd8653b21d9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8fa46cd8653b21d9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8fa46cd8653b21d9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8fa46cd8653b21d9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8fa46cd8653b21d9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8fa46cd8653b21d9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8fa46cd8653b21d9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8fa46cd8653b21d9)]
    fn reference_8fa46cd8653b21d9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8fa46cd8653b21d9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cc7c9317d3b81ada(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CC7C9317D3B81ADA,
        GROUP_NAME,
        "count_javascript_pattern_cc7c9317d3b81ada"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cc7c9317d3b81ada)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cc7c9317d3b81ada)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cc7c9317d3b81ada)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cc7c9317d3b81ada)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cc7c9317d3b81ada)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cc7c9317d3b81ada)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cc7c9317d3b81ada)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cc7c9317d3b81ada)]
    #[bench::space_run(args = (8usize), setup = setup_native_cc7c9317d3b81ada)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cc7c9317d3b81ada)]
    #[bench::alternating(args = (10usize), setup = setup_native_cc7c9317d3b81ada)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cc7c9317d3b81ada)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cc7c9317d3b81ada)]
    fn native_cc7c9317d3b81ada(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cc7c9317d3b81ada"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc7c9317d3b81ada(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC7C9317D3B81ADA,
        GROUP_NAME,
        "count_rust_pattern_cc7c9317d3b81ada"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc7c9317d3b81ada)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc7c9317d3b81ada)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc7c9317d3b81ada)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc7c9317d3b81ada)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc7c9317d3b81ada)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc7c9317d3b81ada)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc7c9317d3b81ada)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc7c9317d3b81ada)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc7c9317d3b81ada)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc7c9317d3b81ada)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc7c9317d3b81ada)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc7c9317d3b81ada)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc7c9317d3b81ada)]
    fn rust_cc7c9317d3b81ada(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc7c9317d3b81ada"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc7c9317d3b81ada(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC7C9317D3B81ADA,
        GROUP_NAME,
        "count_rust_pattern_cc7c9317d3b81ada"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc7c9317d3b81ada)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc7c9317d3b81ada)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc7c9317d3b81ada)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc7c9317d3b81ada)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc7c9317d3b81ada)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc7c9317d3b81ada)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc7c9317d3b81ada)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc7c9317d3b81ada)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc7c9317d3b81ada)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc7c9317d3b81ada)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc7c9317d3b81ada)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc7c9317d3b81ada)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc7c9317d3b81ada)]
    fn reference_cc7c9317d3b81ada(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc7c9317d3b81ada"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d738793da133b51b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D738793DA133B51B,
        GROUP_NAME,
        "count_javascript_n_d738793da133b51b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d738793da133b51b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d738793da133b51b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d738793da133b51b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d738793da133b51b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d738793da133b51b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d738793da133b51b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d738793da133b51b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d738793da133b51b)]
    #[bench::space_run(args = (8usize), setup = setup_native_d738793da133b51b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d738793da133b51b)]
    #[bench::alternating(args = (10usize), setup = setup_native_d738793da133b51b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d738793da133b51b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d738793da133b51b)]
    fn native_d738793da133b51b(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d738793da133b51b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d738793da133b51b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D738793DA133B51B, GROUP_NAME, "count_rust_n_d738793da133b51b")]
    #[bench::empty(args = (0usize), setup = setup_rust_d738793da133b51b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d738793da133b51b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d738793da133b51b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d738793da133b51b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d738793da133b51b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d738793da133b51b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d738793da133b51b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d738793da133b51b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d738793da133b51b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d738793da133b51b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d738793da133b51b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d738793da133b51b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d738793da133b51b)]
    fn rust_d738793da133b51b(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d738793da133b51b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d738793da133b51b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D738793DA133B51B,
        GROUP_NAME,
        "count_rust_n_d738793da133b51b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d738793da133b51b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d738793da133b51b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d738793da133b51b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d738793da133b51b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d738793da133b51b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d738793da133b51b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d738793da133b51b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d738793da133b51b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d738793da133b51b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d738793da133b51b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d738793da133b51b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d738793da133b51b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d738793da133b51b)]
    fn reference_d738793da133b51b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d738793da133b51b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_88f150437c6e9acf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_88F150437C6E9ACF,
        GROUP_NAME,
        "count_javascript_import_s_vite_env_88f150437c6e9acf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_88f150437c6e9acf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_88f150437c6e9acf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_88f150437c6e9acf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_88f150437c6e9acf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_88f150437c6e9acf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_88f150437c6e9acf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_88f150437c6e9acf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_88f150437c6e9acf)]
    #[bench::space_run(args = (8usize), setup = setup_native_88f150437c6e9acf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_88f150437c6e9acf)]
    #[bench::alternating(args = (10usize), setup = setup_native_88f150437c6e9acf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_88f150437c6e9acf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_88f150437c6e9acf)]
    fn native_88f150437c6e9acf(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_88f150437c6e9acf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_88f150437c6e9acf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_88F150437C6E9ACF,
        GROUP_NAME,
        "count_rust_import_s_vite_env_88f150437c6e9acf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_88f150437c6e9acf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_88f150437c6e9acf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_88f150437c6e9acf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_88f150437c6e9acf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_88f150437c6e9acf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_88f150437c6e9acf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_88f150437c6e9acf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_88f150437c6e9acf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_88f150437c6e9acf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_88f150437c6e9acf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_88f150437c6e9acf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_88f150437c6e9acf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_88f150437c6e9acf)]
    fn rust_88f150437c6e9acf(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_88f150437c6e9acf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_88f150437c6e9acf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_88F150437C6E9ACF,
        GROUP_NAME,
        "count_rust_import_s_vite_env_88f150437c6e9acf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_88f150437c6e9acf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_88f150437c6e9acf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_88f150437c6e9acf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_88f150437c6e9acf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_88f150437c6e9acf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_88f150437c6e9acf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_88f150437c6e9acf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_88f150437c6e9acf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_88f150437c6e9acf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_88f150437c6e9acf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_88f150437c6e9acf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_88f150437c6e9acf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_88f150437c6e9acf)]
    fn reference_88f150437c6e9acf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_88f150437c6e9acf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_92ed3548d766a370(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_92ED3548D766A370,
        GROUP_NAME,
        "count_javascript_n_s_region_wasm_92ed3548d766a370"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_92ed3548d766a370)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_92ed3548d766a370)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_92ed3548d766a370)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_92ed3548d766a370)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_92ed3548d766a370)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_92ed3548d766a370)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_92ed3548d766a370)]
    #[bench::zero_run(args = (7usize), setup = setup_native_92ed3548d766a370)]
    #[bench::space_run(args = (8usize), setup = setup_native_92ed3548d766a370)]
    #[bench::newline_run(args = (9usize), setup = setup_native_92ed3548d766a370)]
    #[bench::alternating(args = (10usize), setup = setup_native_92ed3548d766a370)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_92ed3548d766a370)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_92ed3548d766a370)]
    fn native_92ed3548d766a370(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_92ed3548d766a370"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_92ed3548d766a370(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_92ED3548D766A370,
        GROUP_NAME,
        "count_rust_n_s_region_wasm_92ed3548d766a370"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_92ed3548d766a370)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_92ed3548d766a370)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_92ed3548d766a370)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_92ed3548d766a370)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_92ed3548d766a370)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_92ed3548d766a370)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_92ed3548d766a370)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_92ed3548d766a370)]
    #[bench::space_run(args = (8usize), setup = setup_rust_92ed3548d766a370)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_92ed3548d766a370)]
    #[bench::alternating(args = (10usize), setup = setup_rust_92ed3548d766a370)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_92ed3548d766a370)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_92ed3548d766a370)]
    fn rust_92ed3548d766a370(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_92ed3548d766a370"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_92ed3548d766a370(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_92ED3548D766A370,
        GROUP_NAME,
        "count_rust_n_s_region_wasm_92ed3548d766a370"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_92ed3548d766a370)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_92ed3548d766a370)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_92ed3548d766a370)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_92ed3548d766a370)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_92ed3548d766a370)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_92ed3548d766a370)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_92ed3548d766a370)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_92ed3548d766a370)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_92ed3548d766a370)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_92ed3548d766a370)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_92ed3548d766a370)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_92ed3548d766a370)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_92ed3548d766a370)]
    fn reference_92ed3548d766a370(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_92ed3548d766a370"
        );
        std::hint::black_box(result)
    }
    fn setup_native_efad4421e3895862(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EFAD4421E3895862,
        GROUP_NAME,
        "count_javascript_reflect_w_efad4421e3895862"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_efad4421e3895862)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_efad4421e3895862)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_efad4421e3895862)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_efad4421e3895862)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_efad4421e3895862)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_efad4421e3895862)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_efad4421e3895862)]
    #[bench::zero_run(args = (7usize), setup = setup_native_efad4421e3895862)]
    #[bench::space_run(args = (8usize), setup = setup_native_efad4421e3895862)]
    #[bench::newline_run(args = (9usize), setup = setup_native_efad4421e3895862)]
    #[bench::alternating(args = (10usize), setup = setup_native_efad4421e3895862)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_efad4421e3895862)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_efad4421e3895862)]
    fn native_efad4421e3895862(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_efad4421e3895862"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_efad4421e3895862(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EFAD4421E3895862,
        GROUP_NAME,
        "count_rust_reflect_w_efad4421e3895862"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_efad4421e3895862)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_efad4421e3895862)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_efad4421e3895862)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_efad4421e3895862)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_efad4421e3895862)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_efad4421e3895862)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_efad4421e3895862)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_efad4421e3895862)]
    #[bench::space_run(args = (8usize), setup = setup_rust_efad4421e3895862)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_efad4421e3895862)]
    #[bench::alternating(args = (10usize), setup = setup_rust_efad4421e3895862)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_efad4421e3895862)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_efad4421e3895862)]
    fn rust_efad4421e3895862(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_efad4421e3895862"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_efad4421e3895862(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EFAD4421E3895862,
        GROUP_NAME,
        "count_rust_reflect_w_efad4421e3895862"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_efad4421e3895862)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_efad4421e3895862)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_efad4421e3895862)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_efad4421e3895862)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_efad4421e3895862)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_efad4421e3895862)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_efad4421e3895862)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_efad4421e3895862)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_efad4421e3895862)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_efad4421e3895862)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_efad4421e3895862)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_efad4421e3895862)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_efad4421e3895862)]
    fn reference_efad4421e3895862(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_efad4421e3895862"
        );
        std::hint::black_box(result)
    }
    fn setup_native_be877e8def6e7afe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BE877E8DEF6E7AFE,
        GROUP_NAME,
        "count_javascript_const_s_s_s_be877e8def6e7afe"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_be877e8def6e7afe)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_be877e8def6e7afe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_be877e8def6e7afe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_be877e8def6e7afe)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_be877e8def6e7afe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_be877e8def6e7afe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_be877e8def6e7afe)]
    #[bench::zero_run(args = (7usize), setup = setup_native_be877e8def6e7afe)]
    #[bench::space_run(args = (8usize), setup = setup_native_be877e8def6e7afe)]
    #[bench::newline_run(args = (9usize), setup = setup_native_be877e8def6e7afe)]
    #[bench::alternating(args = (10usize), setup = setup_native_be877e8def6e7afe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_be877e8def6e7afe)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_be877e8def6e7afe)]
    fn native_be877e8def6e7afe(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_be877e8def6e7afe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_be877e8def6e7afe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BE877E8DEF6E7AFE,
        GROUP_NAME,
        "count_rust_const_s_s_s_be877e8def6e7afe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_be877e8def6e7afe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_be877e8def6e7afe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_be877e8def6e7afe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_be877e8def6e7afe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_be877e8def6e7afe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_be877e8def6e7afe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_be877e8def6e7afe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_be877e8def6e7afe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_be877e8def6e7afe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_be877e8def6e7afe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_be877e8def6e7afe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_be877e8def6e7afe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_be877e8def6e7afe)]
    fn rust_be877e8def6e7afe(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_be877e8def6e7afe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be877e8def6e7afe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE877E8DEF6E7AFE,
        GROUP_NAME,
        "count_rust_const_s_s_s_be877e8def6e7afe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be877e8def6e7afe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be877e8def6e7afe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be877e8def6e7afe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be877e8def6e7afe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be877e8def6e7afe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be877e8def6e7afe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be877e8def6e7afe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be877e8def6e7afe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be877e8def6e7afe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be877e8def6e7afe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be877e8def6e7afe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be877e8def6e7afe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be877e8def6e7afe)]
    fn reference_be877e8def6e7afe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be877e8def6e7afe"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5be2ca2c5a62fa55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5BE2CA2C5A62FA55,
        GROUP_NAME,
        "count_javascript_body_s_s_body_5be2ca2c5a62fa55"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5be2ca2c5a62fa55)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5be2ca2c5a62fa55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5be2ca2c5a62fa55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5be2ca2c5a62fa55)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5be2ca2c5a62fa55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5be2ca2c5a62fa55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5be2ca2c5a62fa55)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5be2ca2c5a62fa55)]
    #[bench::space_run(args = (8usize), setup = setup_native_5be2ca2c5a62fa55)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5be2ca2c5a62fa55)]
    #[bench::alternating(args = (10usize), setup = setup_native_5be2ca2c5a62fa55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5be2ca2c5a62fa55)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5be2ca2c5a62fa55)]
    fn native_5be2ca2c5a62fa55(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5be2ca2c5a62fa55"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5be2ca2c5a62fa55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5BE2CA2C5A62FA55,
        GROUP_NAME,
        "count_rust_body_s_s_body_5be2ca2c5a62fa55"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5be2ca2c5a62fa55)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5be2ca2c5a62fa55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5be2ca2c5a62fa55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5be2ca2c5a62fa55)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5be2ca2c5a62fa55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5be2ca2c5a62fa55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5be2ca2c5a62fa55)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5be2ca2c5a62fa55)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5be2ca2c5a62fa55)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5be2ca2c5a62fa55)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5be2ca2c5a62fa55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5be2ca2c5a62fa55)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5be2ca2c5a62fa55)]
    fn rust_5be2ca2c5a62fa55(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5be2ca2c5a62fa55"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5be2ca2c5a62fa55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5BE2CA2C5A62FA55,
        GROUP_NAME,
        "count_rust_body_s_s_body_5be2ca2c5a62fa55"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5be2ca2c5a62fa55)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5be2ca2c5a62fa55)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5be2ca2c5a62fa55)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5be2ca2c5a62fa55)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5be2ca2c5a62fa55)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5be2ca2c5a62fa55)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5be2ca2c5a62fa55)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5be2ca2c5a62fa55)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5be2ca2c5a62fa55)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5be2ca2c5a62fa55)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5be2ca2c5a62fa55)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5be2ca2c5a62fa55)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5be2ca2c5a62fa55)]
    fn reference_5be2ca2c5a62fa55(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5be2ca2c5a62fa55"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3ed5da4c89fc14e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3ED5DA4C89FC14E8,
        GROUP_NAME,
        "count_javascript_url_s_s_3ed5da4c89fc14e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3ed5da4c89fc14e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3ed5da4c89fc14e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3ed5da4c89fc14e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3ed5da4c89fc14e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3ed5da4c89fc14e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3ed5da4c89fc14e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3ed5da4c89fc14e8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3ed5da4c89fc14e8)]
    #[bench::space_run(args = (8usize), setup = setup_native_3ed5da4c89fc14e8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3ed5da4c89fc14e8)]
    #[bench::alternating(args = (10usize), setup = setup_native_3ed5da4c89fc14e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3ed5da4c89fc14e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3ed5da4c89fc14e8)]
    fn native_3ed5da4c89fc14e8(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3ed5da4c89fc14e8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3ed5da4c89fc14e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3ED5DA4C89FC14E8,
        GROUP_NAME,
        "count_rust_url_s_s_3ed5da4c89fc14e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3ed5da4c89fc14e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3ed5da4c89fc14e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3ed5da4c89fc14e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3ed5da4c89fc14e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3ed5da4c89fc14e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3ed5da4c89fc14e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3ed5da4c89fc14e8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3ed5da4c89fc14e8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3ed5da4c89fc14e8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3ed5da4c89fc14e8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3ed5da4c89fc14e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3ed5da4c89fc14e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3ed5da4c89fc14e8)]
    fn rust_3ed5da4c89fc14e8(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3ed5da4c89fc14e8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3ed5da4c89fc14e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3ED5DA4C89FC14E8,
        GROUP_NAME,
        "count_rust_url_s_s_3ed5da4c89fc14e8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3ed5da4c89fc14e8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3ed5da4c89fc14e8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3ed5da4c89fc14e8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3ed5da4c89fc14e8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3ed5da4c89fc14e8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3ed5da4c89fc14e8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3ed5da4c89fc14e8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3ed5da4c89fc14e8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3ed5da4c89fc14e8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3ed5da4c89fc14e8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3ed5da4c89fc14e8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3ed5da4c89fc14e8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3ed5da4c89fc14e8)]
    fn reference_3ed5da4c89fc14e8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3ed5da4c89fc14e8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cfd464d6c6bf8319(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CFD464D6C6BF8319,
        GROUP_NAME,
        "count_javascript_url_s_s_cfd464d6c6bf8319"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cfd464d6c6bf8319)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cfd464d6c6bf8319)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cfd464d6c6bf8319)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cfd464d6c6bf8319)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cfd464d6c6bf8319)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cfd464d6c6bf8319)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cfd464d6c6bf8319)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cfd464d6c6bf8319)]
    #[bench::space_run(args = (8usize), setup = setup_native_cfd464d6c6bf8319)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cfd464d6c6bf8319)]
    #[bench::alternating(args = (10usize), setup = setup_native_cfd464d6c6bf8319)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cfd464d6c6bf8319)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cfd464d6c6bf8319)]
    fn native_cfd464d6c6bf8319(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cfd464d6c6bf8319"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cfd464d6c6bf8319(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CFD464D6C6BF8319,
        GROUP_NAME,
        "count_rust_url_s_s_cfd464d6c6bf8319"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cfd464d6c6bf8319)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cfd464d6c6bf8319)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cfd464d6c6bf8319)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cfd464d6c6bf8319)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cfd464d6c6bf8319)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cfd464d6c6bf8319)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cfd464d6c6bf8319)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cfd464d6c6bf8319)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cfd464d6c6bf8319)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cfd464d6c6bf8319)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cfd464d6c6bf8319)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cfd464d6c6bf8319)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cfd464d6c6bf8319)]
    fn rust_cfd464d6c6bf8319(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cfd464d6c6bf8319"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cfd464d6c6bf8319(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CFD464D6C6BF8319,
        GROUP_NAME,
        "count_rust_url_s_s_cfd464d6c6bf8319"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cfd464d6c6bf8319)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cfd464d6c6bf8319)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cfd464d6c6bf8319)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cfd464d6c6bf8319)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cfd464d6c6bf8319)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cfd464d6c6bf8319)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cfd464d6c6bf8319)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cfd464d6c6bf8319)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cfd464d6c6bf8319)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cfd464d6c6bf8319)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cfd464d6c6bf8319)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cfd464d6c6bf8319)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cfd464d6c6bf8319)]
    fn reference_cfd464d6c6bf8319(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cfd464d6c6bf8319"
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
                criterion::BenchmarkId::new(NATIVE_2DAEB34CB2363139.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2daeb34cb2363139(regime);
                    bencher.iter(|| native_2daeb34cb2363139(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2DAEB34CB2363139.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2daeb34cb2363139(regime);
                    bencher.iter(|| rust_2daeb34cb2363139(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2DAEB34CB2363139.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2daeb34cb2363139(regime);
                    bencher.iter(|| reference_2daeb34cb2363139(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3C14A579357FCA58.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3c14a579357fca58(regime);
                    bencher.iter(|| native_3c14a579357fca58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3C14A579357FCA58.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3c14a579357fca58(regime);
                    bencher.iter(|| rust_3c14a579357fca58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3C14A579357FCA58.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3c14a579357fca58(regime);
                    bencher.iter(|| reference_3c14a579357fca58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F5AABFF71D7DBC6C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f5aabff71d7dbc6c(regime);
                    bencher.iter(|| native_f5aabff71d7dbc6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F5AABFF71D7DBC6C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f5aabff71d7dbc6c(regime);
                    bencher.iter(|| rust_f5aabff71d7dbc6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F5AABFF71D7DBC6C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f5aabff71d7dbc6c(regime);
                    bencher.iter(|| reference_f5aabff71d7dbc6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_11972264E89D3E21.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_11972264e89d3e21(regime);
                    bencher.iter(|| rust_11972264e89d3e21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_11972264E89D3E21.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_11972264e89d3e21(regime);
                    bencher.iter(|| reference_11972264e89d3e21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3F4DB80198E827A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3f4db80198e827a8(regime);
                    bencher.iter(|| rust_3f4db80198e827a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3F4DB80198E827A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3f4db80198e827a8(regime);
                    bencher.iter(|| reference_3f4db80198e827a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_418DEF1987D89E5A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_418def1987d89e5a(regime);
                    bencher.iter(|| native_418def1987d89e5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_418DEF1987D89E5A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_418def1987d89e5a(regime);
                    bencher.iter(|| rust_418def1987d89e5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_418DEF1987D89E5A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_418def1987d89e5a(regime);
                    bencher.iter(|| reference_418def1987d89e5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4AD5765B4A195ADC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4ad5765b4a195adc(regime);
                    bencher.iter(|| native_4ad5765b4a195adc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4AD5765B4A195ADC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4ad5765b4a195adc(regime);
                    bencher.iter(|| rust_4ad5765b4a195adc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4AD5765B4A195ADC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4ad5765b4a195adc(regime);
                    bencher.iter(|| reference_4ad5765b4a195adc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5BBEC373E69506BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5bbec373e69506bf(regime);
                    bencher.iter(|| native_5bbec373e69506bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5BBEC373E69506BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5bbec373e69506bf(regime);
                    bencher.iter(|| rust_5bbec373e69506bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5BBEC373E69506BF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5bbec373e69506bf(regime);
                    bencher.iter(|| reference_5bbec373e69506bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_95E34C8E9A447969.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_95e34c8e9a447969(regime);
                    bencher.iter(|| native_95e34c8e9a447969(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_95E34C8E9A447969.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_95e34c8e9a447969(regime);
                    bencher.iter(|| rust_95e34c8e9a447969(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_95E34C8E9A447969.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_95e34c8e9a447969(regime);
                    bencher.iter(|| reference_95e34c8e9a447969(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9C87CEE29F775B27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9c87cee29f775b27(regime);
                    bencher.iter(|| rust_9c87cee29f775b27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9C87CEE29F775B27.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9c87cee29f775b27(regime);
                    bencher.iter(|| reference_9c87cee29f775b27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A6645541F3094CDA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a6645541f3094cda(regime);
                    bencher.iter(|| native_a6645541f3094cda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A6645541F3094CDA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a6645541f3094cda(regime);
                    bencher.iter(|| rust_a6645541f3094cda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A6645541F3094CDA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a6645541f3094cda(regime);
                    bencher.iter(|| reference_a6645541f3094cda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AEE89AF43E2C75A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aee89af43e2c75a8(regime);
                    bencher.iter(|| native_aee89af43e2c75a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AEE89AF43E2C75A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aee89af43e2c75a8(regime);
                    bencher.iter(|| rust_aee89af43e2c75a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AEE89AF43E2C75A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aee89af43e2c75a8(regime);
                    bencher.iter(|| reference_aee89af43e2c75a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BED6349836022021.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bed6349836022021(regime);
                    bencher.iter(|| rust_bed6349836022021(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BED6349836022021.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bed6349836022021(regime);
                    bencher.iter(|| reference_bed6349836022021(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E7D9915FB71E22C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e7d9915fb71e22c1(regime);
                    bencher.iter(|| rust_e7d9915fb71e22c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E7D9915FB71E22C1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e7d9915fb71e22c1(regime);
                    bencher.iter(|| reference_e7d9915fb71e22c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0DB008909932B35F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0db008909932b35f(regime);
                    bencher.iter(|| native_0db008909932b35f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0DB008909932B35F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0db008909932b35f(regime);
                    bencher.iter(|| rust_0db008909932b35f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0DB008909932B35F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0db008909932b35f(regime);
                    bencher.iter(|| reference_0db008909932b35f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DE479CD1E1AD7924.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_de479cd1e1ad7924(regime);
                    bencher.iter(|| native_de479cd1e1ad7924(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DE479CD1E1AD7924.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_de479cd1e1ad7924(regime);
                    bencher.iter(|| rust_de479cd1e1ad7924(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DE479CD1E1AD7924.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_de479cd1e1ad7924(regime);
                    bencher.iter(|| reference_de479cd1e1ad7924(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5D0523AD355D0AB3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5d0523ad355d0ab3(regime);
                    bencher.iter(|| native_5d0523ad355d0ab3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5D0523AD355D0AB3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5d0523ad355d0ab3(regime);
                    bencher.iter(|| rust_5d0523ad355d0ab3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5D0523AD355D0AB3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5d0523ad355d0ab3(regime);
                    bencher.iter(|| reference_5d0523ad355d0ab3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D8379262D6C87B46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d8379262d6c87b46(regime);
                    bencher.iter(|| native_d8379262d6c87b46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D8379262D6C87B46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d8379262d6c87b46(regime);
                    bencher.iter(|| rust_d8379262d6c87b46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D8379262D6C87B46.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d8379262d6c87b46(regime);
                    bencher.iter(|| reference_d8379262d6c87b46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0C61159531B7D9E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0c61159531b7d9e8(regime);
                    bencher.iter(|| native_0c61159531b7d9e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0C61159531B7D9E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0c61159531b7d9e8(regime);
                    bencher.iter(|| rust_0c61159531b7d9e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0C61159531B7D9E8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0c61159531b7d9e8(regime);
                    bencher.iter(|| reference_0c61159531b7d9e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_18CC663C131E76A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_18cc663c131e76a4(regime);
                    bencher.iter(|| native_18cc663c131e76a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_18CC663C131E76A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_18cc663c131e76a4(regime);
                    bencher.iter(|| rust_18cc663c131e76a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_18CC663C131E76A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_18cc663c131e76a4(regime);
                    bencher.iter(|| reference_18cc663c131e76a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_44539CB76B9442AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_44539cb76b9442ac(regime);
                    bencher.iter(|| native_44539cb76b9442ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_44539CB76B9442AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_44539cb76b9442ac(regime);
                    bencher.iter(|| rust_44539cb76b9442ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_44539CB76B9442AC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_44539cb76b9442ac(regime);
                    bencher.iter(|| reference_44539cb76b9442ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_77986A710F6C51E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_77986a710f6c51e6(regime);
                    bencher.iter(|| native_77986a710f6c51e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_77986A710F6C51E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_77986a710f6c51e6(regime);
                    bencher.iter(|| rust_77986a710f6c51e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_77986A710F6C51E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_77986a710f6c51e6(regime);
                    bencher.iter(|| reference_77986a710f6c51e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8FA46CD8653B21D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8fa46cd8653b21d9(regime);
                    bencher.iter(|| native_8fa46cd8653b21d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8FA46CD8653B21D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8fa46cd8653b21d9(regime);
                    bencher.iter(|| rust_8fa46cd8653b21d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8FA46CD8653B21D9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8fa46cd8653b21d9(regime);
                    bencher.iter(|| reference_8fa46cd8653b21d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CC7C9317D3B81ADA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cc7c9317d3b81ada(regime);
                    bencher.iter(|| native_cc7c9317d3b81ada(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC7C9317D3B81ADA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc7c9317d3b81ada(regime);
                    bencher.iter(|| rust_cc7c9317d3b81ada(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC7C9317D3B81ADA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc7c9317d3b81ada(regime);
                    bencher.iter(|| reference_cc7c9317d3b81ada(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D738793DA133B51B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d738793da133b51b(regime);
                    bencher.iter(|| native_d738793da133b51b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D738793DA133B51B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d738793da133b51b(regime);
                    bencher.iter(|| rust_d738793da133b51b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D738793DA133B51B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d738793da133b51b(regime);
                    bencher.iter(|| reference_d738793da133b51b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_88F150437C6E9ACF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_88f150437c6e9acf(regime);
                    bencher.iter(|| native_88f150437c6e9acf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_88F150437C6E9ACF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_88f150437c6e9acf(regime);
                    bencher.iter(|| rust_88f150437c6e9acf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_88F150437C6E9ACF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_88f150437c6e9acf(regime);
                    bencher.iter(|| reference_88f150437c6e9acf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_92ED3548D766A370.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_92ed3548d766a370(regime);
                    bencher.iter(|| native_92ed3548d766a370(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_92ED3548D766A370.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_92ed3548d766a370(regime);
                    bencher.iter(|| rust_92ed3548d766a370(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_92ED3548D766A370.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_92ed3548d766a370(regime);
                    bencher.iter(|| reference_92ed3548d766a370(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EFAD4421E3895862.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_efad4421e3895862(regime);
                    bencher.iter(|| native_efad4421e3895862(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EFAD4421E3895862.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_efad4421e3895862(regime);
                    bencher.iter(|| rust_efad4421e3895862(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EFAD4421E3895862.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_efad4421e3895862(regime);
                    bencher.iter(|| reference_efad4421e3895862(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BE877E8DEF6E7AFE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_be877e8def6e7afe(regime);
                    bencher.iter(|| native_be877e8def6e7afe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BE877E8DEF6E7AFE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_be877e8def6e7afe(regime);
                    bencher.iter(|| rust_be877e8def6e7afe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE877E8DEF6E7AFE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be877e8def6e7afe(regime);
                    bencher.iter(|| reference_be877e8def6e7afe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5BE2CA2C5A62FA55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5be2ca2c5a62fa55(regime);
                    bencher.iter(|| native_5be2ca2c5a62fa55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5BE2CA2C5A62FA55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5be2ca2c5a62fa55(regime);
                    bencher.iter(|| rust_5be2ca2c5a62fa55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5BE2CA2C5A62FA55.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5be2ca2c5a62fa55(regime);
                    bencher.iter(|| reference_5be2ca2c5a62fa55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3ED5DA4C89FC14E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3ed5da4c89fc14e8(regime);
                    bencher.iter(|| native_3ed5da4c89fc14e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3ED5DA4C89FC14E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3ed5da4c89fc14e8(regime);
                    bencher.iter(|| rust_3ed5da4c89fc14e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3ED5DA4C89FC14E8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3ed5da4c89fc14e8(regime);
                    bencher.iter(|| reference_3ed5da4c89fc14e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CFD464D6C6BF8319.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cfd464d6c6bf8319(regime);
                    bencher.iter(|| native_cfd464d6c6bf8319(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CFD464D6C6BF8319.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cfd464d6c6bf8319(regime);
                    bencher.iter(|| rust_cfd464d6c6bf8319(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CFD464D6C6BF8319.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cfd464d6c6bf8319(regime);
                    bencher.iter(|| reference_cfd464d6c6bf8319(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_2DAEB34CB2363139 , RUST_2DAEB34CB2363139 , REFERENCE_2DAEB34CB2363139 , NATIVE_3C14A579357FCA58 , RUST_3C14A579357FCA58 , REFERENCE_3C14A579357FCA58 , NATIVE_F5AABFF71D7DBC6C , RUST_F5AABFF71D7DBC6C , REFERENCE_F5AABFF71D7DBC6C , RUST_11972264E89D3E21 , REFERENCE_11972264E89D3E21 , RUST_3F4DB80198E827A8 , REFERENCE_3F4DB80198E827A8 , NATIVE_418DEF1987D89E5A , RUST_418DEF1987D89E5A , REFERENCE_418DEF1987D89E5A , NATIVE_4AD5765B4A195ADC , RUST_4AD5765B4A195ADC , REFERENCE_4AD5765B4A195ADC , NATIVE_5BBEC373E69506BF , RUST_5BBEC373E69506BF , REFERENCE_5BBEC373E69506BF , NATIVE_95E34C8E9A447969 , RUST_95E34C8E9A447969 , REFERENCE_95E34C8E9A447969 , RUST_9C87CEE29F775B27 , REFERENCE_9C87CEE29F775B27 , NATIVE_A6645541F3094CDA , RUST_A6645541F3094CDA , REFERENCE_A6645541F3094CDA , NATIVE_AEE89AF43E2C75A8 , RUST_AEE89AF43E2C75A8 , REFERENCE_AEE89AF43E2C75A8 , RUST_BED6349836022021 , REFERENCE_BED6349836022021 , RUST_E7D9915FB71E22C1 , REFERENCE_E7D9915FB71E22C1 , NATIVE_0DB008909932B35F , RUST_0DB008909932B35F , REFERENCE_0DB008909932B35F , NATIVE_DE479CD1E1AD7924 , RUST_DE479CD1E1AD7924 , REFERENCE_DE479CD1E1AD7924 , NATIVE_5D0523AD355D0AB3 , RUST_5D0523AD355D0AB3 , REFERENCE_5D0523AD355D0AB3 , NATIVE_D8379262D6C87B46 , RUST_D8379262D6C87B46 , REFERENCE_D8379262D6C87B46 , NATIVE_0C61159531B7D9E8 , RUST_0C61159531B7D9E8 , REFERENCE_0C61159531B7D9E8 , NATIVE_18CC663C131E76A4 , RUST_18CC663C131E76A4 , REFERENCE_18CC663C131E76A4 , NATIVE_44539CB76B9442AC , RUST_44539CB76B9442AC , REFERENCE_44539CB76B9442AC , NATIVE_77986A710F6C51E6 , RUST_77986A710F6C51E6 , REFERENCE_77986A710F6C51E6 , NATIVE_8FA46CD8653B21D9 , RUST_8FA46CD8653B21D9 , REFERENCE_8FA46CD8653B21D9 , NATIVE_CC7C9317D3B81ADA , RUST_CC7C9317D3B81ADA , REFERENCE_CC7C9317D3B81ADA , NATIVE_D738793DA133B51B , RUST_D738793DA133B51B , REFERENCE_D738793DA133B51B , NATIVE_88F150437C6E9ACF , RUST_88F150437C6E9ACF , REFERENCE_88F150437C6E9ACF , NATIVE_92ED3548D766A370 , RUST_92ED3548D766A370 , REFERENCE_92ED3548D766A370 , NATIVE_EFAD4421E3895862 , RUST_EFAD4421E3895862 , REFERENCE_EFAD4421E3895862 , NATIVE_BE877E8DEF6E7AFE , RUST_BE877E8DEF6E7AFE , REFERENCE_BE877E8DEF6E7AFE , NATIVE_5BE2CA2C5A62FA55 , RUST_5BE2CA2C5A62FA55 , REFERENCE_5BE2CA2C5A62FA55 , NATIVE_3ED5DA4C89FC14E8 , RUST_3ED5DA4C89FC14E8 , REFERENCE_3ED5DA4C89FC14E8 , NATIVE_CFD464D6C6BF8319 , RUST_CFD464D6C6BF8319 , REFERENCE_CFD464D6C6BF8319] , } , } ,);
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
