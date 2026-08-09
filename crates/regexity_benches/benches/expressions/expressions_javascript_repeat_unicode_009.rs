//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_repeat_unicode_009";
regexity::regex!(Native0, "v-bind\\s*\\(", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "v-bind\\s*\\(", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "`[\\S\\s]*`", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "`[\\S\\s]*`", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "<script type=\"module\"[^>]*><\\/script>",
    dialect = JavaScript
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "<script type=\"module\"[^>]*><\\/script>",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\{.*\\}", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\{.*\\}", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\n\\s*\\n", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\n\\s*\\n", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "srcdoc\\s*=", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "srcdoc\\s*=", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "charset\\s*=", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "charset\\s*=", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, ">\\s*<", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, ">\\s*<", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\/\\/.*\\n", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\/\\/.*\\n", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "<\\/script\\s*>", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "<\\/script\\s*>", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\?\\s*:", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\?\\s*:", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "min-width:\\s*0\\\\0", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "min-width:\\s*0\\\\0", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, ":\\n\\n.*\\n", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, ":\\n\\n.*\\n", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "<script[^>]*>", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "<script[^>]*>", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "<link rel=\"stylesheet\"[^>]*>",
    dialect = JavaScript
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "<link rel=\"stylesheet\"[^>]*>", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "import[\\s\\S]*from[\\s\\S]*?['\"](.{3,}?)['\"]",
    dialect = JavaScript
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "import[\\s\\S]*from[\\s\\S]*?['\"](.{3,}?)['\"]",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "export[\\s\\S]*from[\\s\\S]*?['\"](.{3,}?)['\"]",
    dialect = JavaScript
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "export[\\s\\S]*from[\\s\\S]*?['\"](.{3,}?)['\"]",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "AriaRole\\s*\\.\\s*([\\w]+)",
    dialect = JavaScript
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "AriaRole\\s*\\.\\s*([\\w]+)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "\\/\\*\\s*@vite-ignore\\s*\\*\\/",
    dialect = JavaScript
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\/\\*\\s*@vite-ignore\\s*\\*\\/", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "\\[lightningcss\\] 'global'.*not recognized.*pseudo-class",
    dialect = JavaScript
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "\\[lightningcss\\] 'global'.*not recognized.*pseudo-class",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\[\\s*i\\s*\\]", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\[\\s*i\\s*\\]", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "import\\.meta\\s*\\.\\s*resolve",
    dialect = JavaScript
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "import\\.meta\\s*\\.\\s*resolve", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "vite.*building.*for production",
    dialect = JavaScript
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "vite.*building.*for production", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "<!--\\s*ASTRO:REMOVE:START\\s*-->[\\s\\S]*?<!--\\s*ASTRO:REMOVE:END\\s*-->",
    dialect = JavaScript
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "<!--\\s*ASTRO:REMOVE:START\\s*-->[\\s\\S]*?<!--\\s*ASTRO:REMOVE:END\\s*-->",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\[\\\\*([\\w:]+)\\\\*\\]", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\[\\\\*([\\w:]+)\\\\*\\]", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "\\[\\\\*([\\w-]+)\\\\*\\]", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\[\\\\*([\\w-]+)\\\\*\\]", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\{(.)?testFileName\\}", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\{(.)?testFileName\\}", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "\\{(.)?testFileDir\\}", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\{(.)?testFileDir\\}", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "\\{(.)?testName\\}", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "\\{(.)?testName\\}", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "\\{(.)?platform\\}", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\{(.)?platform\\}", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\{(.)?projectName\\}", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\{(.)?projectName\\}", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "\\{(.)?testDir\\}", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\{(.)?testDir\\}", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 13869usize,
        id: "0273ac0d90f8ad44",
        pattern: "v-bind\\s*\\(",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/compiler-sfc/src/style/cssVars.ts",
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
        index: 13034usize,
        id: "05049d44db1f7939",
        pattern: "`[\\S\\s]*`",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/codegen/javascript.ts",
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
        index: 4450usize,
        id: "0a3abb5cbb8f856b",
        pattern: "<script type=\"module\"[^>]*><\\/script>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright/src/reporters/html.ts",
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
        index: 8476usize,
        id: "248a4e8e608c8f8b",
        pattern: "\\{.*\\}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/markdown.js",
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
        index: 8094usize,
        id: "2a4522ed37f969da",
        pattern: "\\n\\s*\\n",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-upgrade/src/codemods/css/migrate-at-layer-utilities.ts",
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
        index: 13767usize,
        id: "41467e1bc6479efd",
        pattern: "srcdoc\\s*=",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/html/htmlMinify.js",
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
        index: 13143usize,
        id: "6afacb86f28800cf",
        pattern: "charset\\s*=",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/html/HtmlParser.js",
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
        index: 4510usize,
        id: "6bf0b604fcdd423a",
        pattern: ">\\s*<",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/trace-viewer/src/ui/networkResourceDetails.tsx",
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
        index: 6872usize,
        id: "9b73aae1e83a9263",
        pattern: "\\/\\/.*\\n",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-css/utilities/is-scss-nested-property-node.js",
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
        index: 4329usize,
        id: "9de0bd053b18f730",
        pattern: "<\\/script\\s*>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/1-parse/read/script.js",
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
        index: 6934usize,
        id: "a3adf364adce1b29",
        pattern: "\\?\\s*:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/1-parse/read/context.js",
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
        index: 13548usize,
        id: "a8e57012e8578db5",
        pattern: "min-width:\\s*0\\\\0",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/css.ts",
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
        index: 3730usize,
        id: "c1ef49c7a6c349b3",
        pattern: ":\\n\\n.*\\n",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-console/src/BufferedConsole.ts",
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
        index: 4454usize,
        id: "ca26220a000e4060",
        pattern: "<script[^>]*>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/playgrounds/sandbox/scripts/download.js",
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
        index: 4413usize,
        id: "e4b73a332a16d4e3",
        pattern: "<link rel=\"stylesheet\"[^>]*>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright/src/reporters/html.ts",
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
        index: 13467usize,
        id: "22b417fc423b2526",
        pattern: "import[\\s\\S]*from[\\s\\S]*?['\"](.{3,}?)['\"]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-node/src/get-module-dependencies.ts",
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
        index: 13258usize,
        id: "d85a26691c868067",
        pattern: "export[\\s\\S]*from[\\s\\S]*?['\"](.{3,}?)['\"]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-node/src/get-module-dependencies.ts",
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
        index: 4638usize,
        id: "559fa547924bd39b",
        pattern: "AriaRole\\s*\\.\\s*([\\w]+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 6861usize,
        id: "035ae70f38942752",
        pattern: "\\/\\*\\s*@vite-ignore\\s*\\*\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/importAnalysis.ts",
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
        index: 7444usize,
        id: "6ea8c0d13bbf8269",
        pattern: "\\[lightningcss\\] 'global'.*not recognized.*pseudo-class",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/logger/vite.ts",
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
        index: 7428usize,
        id: "b5800490cd147846",
        pattern: "\\[\\s*i\\s*\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/renderers/webgl/WebGLProgram.js",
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
        index: 13470usize,
        id: "ceece79e407f0935",
        pattern: "import\\.meta\\s*\\.\\s*resolve",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/config.ts",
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
        index: 13894usize,
        id: "fb362bc0b41450cd",
        pattern: "vite.*building.*for production",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/logger/vite.ts",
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
        index: 4216usize,
        id: "17c09b684843de91",
        pattern: "<!--\\s*ASTRO:REMOVE:START\\s*-->[\\s\\S]*?<!--\\s*ASTRO:REMOVE:END\\s*-->",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/create-astro/src/actions/template.ts",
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
        index: 7421usize,
        id: "7b6f101a11d6e2f8",
        pattern: "\\[\\\\*([\\w:]+)\\\\*\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/TemplatedPathPlugin.js",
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
        index: 7420usize,
        id: "a3877cebd5d8d935",
        pattern: "\\[\\\\*([\\w-]+)\\\\*\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/ModuleFilenameHelpers.js",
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
        index: 8446usize,
        id: "02d4ffef092410d4",
        pattern: "\\{(.)?testFileName\\}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright/src/worker/testInfo.ts",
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
        index: 8445usize,
        id: "04387306272d4390",
        pattern: "\\{(.)?testFileDir\\}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright/src/worker/testInfo.ts",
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
        index: 8448usize,
        id: "0e39f83066b788be",
        pattern: "\\{(.)?testName\\}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright/src/worker/testInfo.ts",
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
        index: 8439usize,
        id: "2a5fa156a0e3273e",
        pattern: "\\{(.)?platform\\}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright/src/worker/testInfo.ts",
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
        index: 8440usize,
        id: "557b6e4f12a90e0b",
        pattern: "\\{(.)?projectName\\}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright/src/worker/testInfo.ts",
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
        index: 8443usize,
        id: "5a9e73d955b605fe",
        pattern: "\\{(.)?testDir\\}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright/src/worker/testInfo.ts",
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
    fn setup_native_0273ac0d90f8ad44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0273AC0D90F8AD44,
        GROUP_NAME,
        "count_javascript_v_bind_s_0273ac0d90f8ad44"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0273ac0d90f8ad44)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0273ac0d90f8ad44)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0273ac0d90f8ad44)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0273ac0d90f8ad44)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0273ac0d90f8ad44)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0273ac0d90f8ad44)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0273ac0d90f8ad44)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0273ac0d90f8ad44)]
    #[bench::space_run(args = (8usize), setup = setup_native_0273ac0d90f8ad44)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0273ac0d90f8ad44)]
    #[bench::alternating(args = (10usize), setup = setup_native_0273ac0d90f8ad44)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0273ac0d90f8ad44)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0273ac0d90f8ad44)]
    fn native_0273ac0d90f8ad44(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0273ac0d90f8ad44"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0273ac0d90f8ad44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0273AC0D90F8AD44,
        GROUP_NAME,
        "count_rust_v_bind_s_0273ac0d90f8ad44"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0273ac0d90f8ad44)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0273ac0d90f8ad44)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0273ac0d90f8ad44)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0273ac0d90f8ad44)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0273ac0d90f8ad44)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0273ac0d90f8ad44)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0273ac0d90f8ad44)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0273ac0d90f8ad44)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0273ac0d90f8ad44)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0273ac0d90f8ad44)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0273ac0d90f8ad44)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0273ac0d90f8ad44)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0273ac0d90f8ad44)]
    fn rust_0273ac0d90f8ad44(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0273ac0d90f8ad44"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0273ac0d90f8ad44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0273AC0D90F8AD44,
        GROUP_NAME,
        "count_rust_v_bind_s_0273ac0d90f8ad44"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0273ac0d90f8ad44)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0273ac0d90f8ad44)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0273ac0d90f8ad44)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0273ac0d90f8ad44)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0273ac0d90f8ad44)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0273ac0d90f8ad44)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0273ac0d90f8ad44)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0273ac0d90f8ad44)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0273ac0d90f8ad44)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0273ac0d90f8ad44)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0273ac0d90f8ad44)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0273ac0d90f8ad44)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0273ac0d90f8ad44)]
    fn reference_0273ac0d90f8ad44(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0273ac0d90f8ad44"
        );
        std::hint::black_box(result)
    }
    fn setup_native_05049d44db1f7939(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_05049D44DB1F7939,
        GROUP_NAME,
        "count_javascript_s_s_05049d44db1f7939"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_05049d44db1f7939)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_05049d44db1f7939)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_05049d44db1f7939)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_05049d44db1f7939)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_05049d44db1f7939)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_05049d44db1f7939)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_05049d44db1f7939)]
    #[bench::zero_run(args = (7usize), setup = setup_native_05049d44db1f7939)]
    #[bench::space_run(args = (8usize), setup = setup_native_05049d44db1f7939)]
    #[bench::newline_run(args = (9usize), setup = setup_native_05049d44db1f7939)]
    #[bench::alternating(args = (10usize), setup = setup_native_05049d44db1f7939)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_05049d44db1f7939)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_05049d44db1f7939)]
    fn native_05049d44db1f7939(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_05049d44db1f7939"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_05049d44db1f7939(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_05049D44DB1F7939, GROUP_NAME, "count_rust_s_s_05049d44db1f7939")]
    #[bench::empty(args = (0usize), setup = setup_rust_05049d44db1f7939)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_05049d44db1f7939)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_05049d44db1f7939)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_05049d44db1f7939)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_05049d44db1f7939)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_05049d44db1f7939)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_05049d44db1f7939)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_05049d44db1f7939)]
    #[bench::space_run(args = (8usize), setup = setup_rust_05049d44db1f7939)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_05049d44db1f7939)]
    #[bench::alternating(args = (10usize), setup = setup_rust_05049d44db1f7939)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_05049d44db1f7939)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_05049d44db1f7939)]
    fn rust_05049d44db1f7939(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_05049d44db1f7939"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_05049d44db1f7939(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_05049D44DB1F7939,
        GROUP_NAME,
        "count_rust_s_s_05049d44db1f7939"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_05049d44db1f7939)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_05049d44db1f7939)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_05049d44db1f7939)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_05049d44db1f7939)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_05049d44db1f7939)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_05049d44db1f7939)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_05049d44db1f7939)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_05049d44db1f7939)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_05049d44db1f7939)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_05049d44db1f7939)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_05049d44db1f7939)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_05049d44db1f7939)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_05049d44db1f7939)]
    fn reference_05049d44db1f7939(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_05049d44db1f7939"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0a3abb5cbb8f856b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0A3ABB5CBB8F856B,
        GROUP_NAME,
        "count_rust_script_type_module_script_0a3abb5cbb8f856b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0a3abb5cbb8f856b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0a3abb5cbb8f856b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0a3abb5cbb8f856b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0a3abb5cbb8f856b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0a3abb5cbb8f856b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0a3abb5cbb8f856b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0a3abb5cbb8f856b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0a3abb5cbb8f856b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0a3abb5cbb8f856b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0a3abb5cbb8f856b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0a3abb5cbb8f856b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0a3abb5cbb8f856b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0a3abb5cbb8f856b)]
    fn rust_0a3abb5cbb8f856b(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0a3abb5cbb8f856b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0a3abb5cbb8f856b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0A3ABB5CBB8F856B,
        GROUP_NAME,
        "count_rust_script_type_module_script_0a3abb5cbb8f856b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0a3abb5cbb8f856b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0a3abb5cbb8f856b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0a3abb5cbb8f856b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0a3abb5cbb8f856b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0a3abb5cbb8f856b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0a3abb5cbb8f856b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0a3abb5cbb8f856b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0a3abb5cbb8f856b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0a3abb5cbb8f856b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0a3abb5cbb8f856b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0a3abb5cbb8f856b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0a3abb5cbb8f856b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0a3abb5cbb8f856b)]
    fn reference_0a3abb5cbb8f856b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0a3abb5cbb8f856b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_248a4e8e608c8f8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_248A4E8E608C8F8B,
        GROUP_NAME,
        "count_javascript_pattern_248a4e8e608c8f8b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_248a4e8e608c8f8b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_248a4e8e608c8f8b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_248a4e8e608c8f8b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_248a4e8e608c8f8b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_248a4e8e608c8f8b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_248a4e8e608c8f8b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_248a4e8e608c8f8b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_248a4e8e608c8f8b)]
    #[bench::space_run(args = (8usize), setup = setup_native_248a4e8e608c8f8b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_248a4e8e608c8f8b)]
    #[bench::alternating(args = (10usize), setup = setup_native_248a4e8e608c8f8b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_248a4e8e608c8f8b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_248a4e8e608c8f8b)]
    fn native_248a4e8e608c8f8b(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_248a4e8e608c8f8b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_248a4e8e608c8f8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_248A4E8E608C8F8B,
        GROUP_NAME,
        "count_rust_pattern_248a4e8e608c8f8b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_248a4e8e608c8f8b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_248a4e8e608c8f8b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_248a4e8e608c8f8b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_248a4e8e608c8f8b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_248a4e8e608c8f8b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_248a4e8e608c8f8b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_248a4e8e608c8f8b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_248a4e8e608c8f8b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_248a4e8e608c8f8b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_248a4e8e608c8f8b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_248a4e8e608c8f8b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_248a4e8e608c8f8b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_248a4e8e608c8f8b)]
    fn rust_248a4e8e608c8f8b(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_248a4e8e608c8f8b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_248a4e8e608c8f8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_248A4E8E608C8F8B,
        GROUP_NAME,
        "count_rust_pattern_248a4e8e608c8f8b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_248a4e8e608c8f8b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_248a4e8e608c8f8b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_248a4e8e608c8f8b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_248a4e8e608c8f8b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_248a4e8e608c8f8b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_248a4e8e608c8f8b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_248a4e8e608c8f8b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_248a4e8e608c8f8b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_248a4e8e608c8f8b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_248a4e8e608c8f8b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_248a4e8e608c8f8b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_248a4e8e608c8f8b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_248a4e8e608c8f8b)]
    fn reference_248a4e8e608c8f8b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_248a4e8e608c8f8b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2a4522ed37f969da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2A4522ED37F969DA,
        GROUP_NAME,
        "count_javascript_n_s_n_2a4522ed37f969da"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2a4522ed37f969da)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2a4522ed37f969da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2a4522ed37f969da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2a4522ed37f969da)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2a4522ed37f969da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2a4522ed37f969da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2a4522ed37f969da)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2a4522ed37f969da)]
    #[bench::space_run(args = (8usize), setup = setup_native_2a4522ed37f969da)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2a4522ed37f969da)]
    #[bench::alternating(args = (10usize), setup = setup_native_2a4522ed37f969da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2a4522ed37f969da)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2a4522ed37f969da)]
    fn native_2a4522ed37f969da(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2a4522ed37f969da"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2a4522ed37f969da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2A4522ED37F969DA, GROUP_NAME, "count_rust_n_s_n_2a4522ed37f969da")]
    #[bench::empty(args = (0usize), setup = setup_rust_2a4522ed37f969da)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2a4522ed37f969da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2a4522ed37f969da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2a4522ed37f969da)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2a4522ed37f969da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2a4522ed37f969da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2a4522ed37f969da)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2a4522ed37f969da)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2a4522ed37f969da)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2a4522ed37f969da)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2a4522ed37f969da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2a4522ed37f969da)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2a4522ed37f969da)]
    fn rust_2a4522ed37f969da(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2a4522ed37f969da"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2a4522ed37f969da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2A4522ED37F969DA,
        GROUP_NAME,
        "count_rust_n_s_n_2a4522ed37f969da"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2a4522ed37f969da)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2a4522ed37f969da)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2a4522ed37f969da)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2a4522ed37f969da)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2a4522ed37f969da)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2a4522ed37f969da)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2a4522ed37f969da)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2a4522ed37f969da)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2a4522ed37f969da)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2a4522ed37f969da)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2a4522ed37f969da)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2a4522ed37f969da)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2a4522ed37f969da)]
    fn reference_2a4522ed37f969da(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2a4522ed37f969da"
        );
        std::hint::black_box(result)
    }
    fn setup_native_41467e1bc6479efd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_41467E1BC6479EFD,
        GROUP_NAME,
        "count_javascript_srcdoc_s_41467e1bc6479efd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_41467e1bc6479efd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_41467e1bc6479efd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_41467e1bc6479efd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_41467e1bc6479efd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_41467e1bc6479efd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_41467e1bc6479efd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_41467e1bc6479efd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_41467e1bc6479efd)]
    #[bench::space_run(args = (8usize), setup = setup_native_41467e1bc6479efd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_41467e1bc6479efd)]
    #[bench::alternating(args = (10usize), setup = setup_native_41467e1bc6479efd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_41467e1bc6479efd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_41467e1bc6479efd)]
    fn native_41467e1bc6479efd(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_41467e1bc6479efd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_41467e1bc6479efd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_41467E1BC6479EFD,
        GROUP_NAME,
        "count_rust_srcdoc_s_41467e1bc6479efd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_41467e1bc6479efd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_41467e1bc6479efd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_41467e1bc6479efd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_41467e1bc6479efd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_41467e1bc6479efd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_41467e1bc6479efd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_41467e1bc6479efd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_41467e1bc6479efd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_41467e1bc6479efd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_41467e1bc6479efd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_41467e1bc6479efd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_41467e1bc6479efd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_41467e1bc6479efd)]
    fn rust_41467e1bc6479efd(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_41467e1bc6479efd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_41467e1bc6479efd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_41467E1BC6479EFD,
        GROUP_NAME,
        "count_rust_srcdoc_s_41467e1bc6479efd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_41467e1bc6479efd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_41467e1bc6479efd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_41467e1bc6479efd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_41467e1bc6479efd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_41467e1bc6479efd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_41467e1bc6479efd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_41467e1bc6479efd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_41467e1bc6479efd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_41467e1bc6479efd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_41467e1bc6479efd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_41467e1bc6479efd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_41467e1bc6479efd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_41467e1bc6479efd)]
    fn reference_41467e1bc6479efd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_41467e1bc6479efd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6afacb86f28800cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6AFACB86F28800CF,
        GROUP_NAME,
        "count_javascript_charset_s_6afacb86f28800cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6afacb86f28800cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6afacb86f28800cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6afacb86f28800cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6afacb86f28800cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6afacb86f28800cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6afacb86f28800cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6afacb86f28800cf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6afacb86f28800cf)]
    #[bench::space_run(args = (8usize), setup = setup_native_6afacb86f28800cf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6afacb86f28800cf)]
    #[bench::alternating(args = (10usize), setup = setup_native_6afacb86f28800cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6afacb86f28800cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6afacb86f28800cf)]
    fn native_6afacb86f28800cf(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6afacb86f28800cf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6afacb86f28800cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6AFACB86F28800CF,
        GROUP_NAME,
        "count_rust_charset_s_6afacb86f28800cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6afacb86f28800cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6afacb86f28800cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6afacb86f28800cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6afacb86f28800cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6afacb86f28800cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6afacb86f28800cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6afacb86f28800cf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6afacb86f28800cf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6afacb86f28800cf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6afacb86f28800cf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6afacb86f28800cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6afacb86f28800cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6afacb86f28800cf)]
    fn rust_6afacb86f28800cf(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6afacb86f28800cf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6afacb86f28800cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6AFACB86F28800CF,
        GROUP_NAME,
        "count_rust_charset_s_6afacb86f28800cf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6afacb86f28800cf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6afacb86f28800cf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6afacb86f28800cf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6afacb86f28800cf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6afacb86f28800cf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6afacb86f28800cf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6afacb86f28800cf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6afacb86f28800cf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6afacb86f28800cf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6afacb86f28800cf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6afacb86f28800cf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6afacb86f28800cf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6afacb86f28800cf)]
    fn reference_6afacb86f28800cf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6afacb86f28800cf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6bf0b604fcdd423a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6BF0B604FCDD423A,
        GROUP_NAME,
        "count_javascript_s_6bf0b604fcdd423a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6bf0b604fcdd423a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6bf0b604fcdd423a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6bf0b604fcdd423a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6bf0b604fcdd423a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6bf0b604fcdd423a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6bf0b604fcdd423a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6bf0b604fcdd423a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6bf0b604fcdd423a)]
    #[bench::space_run(args = (8usize), setup = setup_native_6bf0b604fcdd423a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6bf0b604fcdd423a)]
    #[bench::alternating(args = (10usize), setup = setup_native_6bf0b604fcdd423a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6bf0b604fcdd423a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6bf0b604fcdd423a)]
    fn native_6bf0b604fcdd423a(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6bf0b604fcdd423a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6bf0b604fcdd423a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6BF0B604FCDD423A, GROUP_NAME, "count_rust_s_6bf0b604fcdd423a")]
    #[bench::empty(args = (0usize), setup = setup_rust_6bf0b604fcdd423a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6bf0b604fcdd423a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6bf0b604fcdd423a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6bf0b604fcdd423a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6bf0b604fcdd423a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6bf0b604fcdd423a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6bf0b604fcdd423a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6bf0b604fcdd423a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6bf0b604fcdd423a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6bf0b604fcdd423a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6bf0b604fcdd423a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6bf0b604fcdd423a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6bf0b604fcdd423a)]
    fn rust_6bf0b604fcdd423a(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6bf0b604fcdd423a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6bf0b604fcdd423a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6BF0B604FCDD423A,
        GROUP_NAME,
        "count_rust_s_6bf0b604fcdd423a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6bf0b604fcdd423a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6bf0b604fcdd423a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6bf0b604fcdd423a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6bf0b604fcdd423a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6bf0b604fcdd423a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6bf0b604fcdd423a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6bf0b604fcdd423a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6bf0b604fcdd423a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6bf0b604fcdd423a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6bf0b604fcdd423a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6bf0b604fcdd423a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6bf0b604fcdd423a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6bf0b604fcdd423a)]
    fn reference_6bf0b604fcdd423a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6bf0b604fcdd423a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9b73aae1e83a9263(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9B73AAE1E83A9263,
        GROUP_NAME,
        "count_javascript_n_9b73aae1e83a9263"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9b73aae1e83a9263)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9b73aae1e83a9263)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9b73aae1e83a9263)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9b73aae1e83a9263)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9b73aae1e83a9263)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9b73aae1e83a9263)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9b73aae1e83a9263)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9b73aae1e83a9263)]
    #[bench::space_run(args = (8usize), setup = setup_native_9b73aae1e83a9263)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9b73aae1e83a9263)]
    #[bench::alternating(args = (10usize), setup = setup_native_9b73aae1e83a9263)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9b73aae1e83a9263)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9b73aae1e83a9263)]
    fn native_9b73aae1e83a9263(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9b73aae1e83a9263"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9b73aae1e83a9263(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9B73AAE1E83A9263, GROUP_NAME, "count_rust_n_9b73aae1e83a9263")]
    #[bench::empty(args = (0usize), setup = setup_rust_9b73aae1e83a9263)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9b73aae1e83a9263)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9b73aae1e83a9263)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9b73aae1e83a9263)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9b73aae1e83a9263)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9b73aae1e83a9263)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9b73aae1e83a9263)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9b73aae1e83a9263)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9b73aae1e83a9263)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9b73aae1e83a9263)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9b73aae1e83a9263)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9b73aae1e83a9263)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9b73aae1e83a9263)]
    fn rust_9b73aae1e83a9263(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9b73aae1e83a9263"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9b73aae1e83a9263(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9B73AAE1E83A9263,
        GROUP_NAME,
        "count_rust_n_9b73aae1e83a9263"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9b73aae1e83a9263)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9b73aae1e83a9263)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9b73aae1e83a9263)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9b73aae1e83a9263)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9b73aae1e83a9263)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9b73aae1e83a9263)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9b73aae1e83a9263)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9b73aae1e83a9263)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9b73aae1e83a9263)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9b73aae1e83a9263)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9b73aae1e83a9263)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9b73aae1e83a9263)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9b73aae1e83a9263)]
    fn reference_9b73aae1e83a9263(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9b73aae1e83a9263"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9de0bd053b18f730(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9DE0BD053B18F730,
        GROUP_NAME,
        "count_javascript_script_s_9de0bd053b18f730"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9de0bd053b18f730)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9de0bd053b18f730)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9de0bd053b18f730)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9de0bd053b18f730)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9de0bd053b18f730)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9de0bd053b18f730)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9de0bd053b18f730)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9de0bd053b18f730)]
    #[bench::space_run(args = (8usize), setup = setup_native_9de0bd053b18f730)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9de0bd053b18f730)]
    #[bench::alternating(args = (10usize), setup = setup_native_9de0bd053b18f730)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9de0bd053b18f730)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9de0bd053b18f730)]
    fn native_9de0bd053b18f730(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9de0bd053b18f730"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9de0bd053b18f730(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9DE0BD053B18F730,
        GROUP_NAME,
        "count_rust_script_s_9de0bd053b18f730"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9de0bd053b18f730)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9de0bd053b18f730)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9de0bd053b18f730)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9de0bd053b18f730)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9de0bd053b18f730)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9de0bd053b18f730)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9de0bd053b18f730)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9de0bd053b18f730)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9de0bd053b18f730)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9de0bd053b18f730)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9de0bd053b18f730)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9de0bd053b18f730)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9de0bd053b18f730)]
    fn rust_9de0bd053b18f730(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9de0bd053b18f730"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9de0bd053b18f730(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9DE0BD053B18F730,
        GROUP_NAME,
        "count_rust_script_s_9de0bd053b18f730"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9de0bd053b18f730)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9de0bd053b18f730)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9de0bd053b18f730)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9de0bd053b18f730)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9de0bd053b18f730)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9de0bd053b18f730)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9de0bd053b18f730)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9de0bd053b18f730)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9de0bd053b18f730)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9de0bd053b18f730)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9de0bd053b18f730)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9de0bd053b18f730)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9de0bd053b18f730)]
    fn reference_9de0bd053b18f730(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9de0bd053b18f730"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a3adf364adce1b29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A3ADF364ADCE1B29,
        GROUP_NAME,
        "count_javascript_s_a3adf364adce1b29"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a3adf364adce1b29)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a3adf364adce1b29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a3adf364adce1b29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a3adf364adce1b29)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a3adf364adce1b29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a3adf364adce1b29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a3adf364adce1b29)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a3adf364adce1b29)]
    #[bench::space_run(args = (8usize), setup = setup_native_a3adf364adce1b29)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a3adf364adce1b29)]
    #[bench::alternating(args = (10usize), setup = setup_native_a3adf364adce1b29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a3adf364adce1b29)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a3adf364adce1b29)]
    fn native_a3adf364adce1b29(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a3adf364adce1b29"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a3adf364adce1b29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A3ADF364ADCE1B29, GROUP_NAME, "count_rust_s_a3adf364adce1b29")]
    #[bench::empty(args = (0usize), setup = setup_rust_a3adf364adce1b29)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a3adf364adce1b29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a3adf364adce1b29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a3adf364adce1b29)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a3adf364adce1b29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a3adf364adce1b29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a3adf364adce1b29)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a3adf364adce1b29)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a3adf364adce1b29)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a3adf364adce1b29)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a3adf364adce1b29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a3adf364adce1b29)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a3adf364adce1b29)]
    fn rust_a3adf364adce1b29(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a3adf364adce1b29"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a3adf364adce1b29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A3ADF364ADCE1B29,
        GROUP_NAME,
        "count_rust_s_a3adf364adce1b29"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a3adf364adce1b29)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a3adf364adce1b29)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a3adf364adce1b29)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a3adf364adce1b29)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a3adf364adce1b29)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a3adf364adce1b29)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a3adf364adce1b29)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a3adf364adce1b29)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a3adf364adce1b29)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a3adf364adce1b29)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a3adf364adce1b29)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a3adf364adce1b29)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a3adf364adce1b29)]
    fn reference_a3adf364adce1b29(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a3adf364adce1b29"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a8e57012e8578db5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A8E57012E8578DB5,
        GROUP_NAME,
        "count_javascript_min_width_s_0_a8e57012e8578db5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a8e57012e8578db5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a8e57012e8578db5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a8e57012e8578db5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a8e57012e8578db5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a8e57012e8578db5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a8e57012e8578db5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a8e57012e8578db5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a8e57012e8578db5)]
    #[bench::space_run(args = (8usize), setup = setup_native_a8e57012e8578db5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a8e57012e8578db5)]
    #[bench::alternating(args = (10usize), setup = setup_native_a8e57012e8578db5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a8e57012e8578db5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a8e57012e8578db5)]
    fn native_a8e57012e8578db5(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a8e57012e8578db5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a8e57012e8578db5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A8E57012E8578DB5,
        GROUP_NAME,
        "count_rust_min_width_s_0_a8e57012e8578db5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a8e57012e8578db5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a8e57012e8578db5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a8e57012e8578db5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a8e57012e8578db5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a8e57012e8578db5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a8e57012e8578db5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a8e57012e8578db5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a8e57012e8578db5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a8e57012e8578db5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a8e57012e8578db5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a8e57012e8578db5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a8e57012e8578db5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a8e57012e8578db5)]
    fn rust_a8e57012e8578db5(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a8e57012e8578db5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a8e57012e8578db5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A8E57012E8578DB5,
        GROUP_NAME,
        "count_rust_min_width_s_0_a8e57012e8578db5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a8e57012e8578db5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a8e57012e8578db5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a8e57012e8578db5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a8e57012e8578db5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a8e57012e8578db5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a8e57012e8578db5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a8e57012e8578db5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a8e57012e8578db5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a8e57012e8578db5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a8e57012e8578db5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a8e57012e8578db5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a8e57012e8578db5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a8e57012e8578db5)]
    fn reference_a8e57012e8578db5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a8e57012e8578db5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c1ef49c7a6c349b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C1EF49C7A6C349B3,
        GROUP_NAME,
        "count_javascript_n_n_n_c1ef49c7a6c349b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c1ef49c7a6c349b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c1ef49c7a6c349b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c1ef49c7a6c349b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c1ef49c7a6c349b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c1ef49c7a6c349b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c1ef49c7a6c349b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c1ef49c7a6c349b3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c1ef49c7a6c349b3)]
    #[bench::space_run(args = (8usize), setup = setup_native_c1ef49c7a6c349b3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c1ef49c7a6c349b3)]
    #[bench::alternating(args = (10usize), setup = setup_native_c1ef49c7a6c349b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c1ef49c7a6c349b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c1ef49c7a6c349b3)]
    fn native_c1ef49c7a6c349b3(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c1ef49c7a6c349b3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c1ef49c7a6c349b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C1EF49C7A6C349B3, GROUP_NAME, "count_rust_n_n_n_c1ef49c7a6c349b3")]
    #[bench::empty(args = (0usize), setup = setup_rust_c1ef49c7a6c349b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c1ef49c7a6c349b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c1ef49c7a6c349b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c1ef49c7a6c349b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c1ef49c7a6c349b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c1ef49c7a6c349b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c1ef49c7a6c349b3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c1ef49c7a6c349b3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c1ef49c7a6c349b3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c1ef49c7a6c349b3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c1ef49c7a6c349b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c1ef49c7a6c349b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c1ef49c7a6c349b3)]
    fn rust_c1ef49c7a6c349b3(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c1ef49c7a6c349b3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c1ef49c7a6c349b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C1EF49C7A6C349B3,
        GROUP_NAME,
        "count_rust_n_n_n_c1ef49c7a6c349b3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c1ef49c7a6c349b3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c1ef49c7a6c349b3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c1ef49c7a6c349b3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c1ef49c7a6c349b3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c1ef49c7a6c349b3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c1ef49c7a6c349b3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c1ef49c7a6c349b3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c1ef49c7a6c349b3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c1ef49c7a6c349b3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c1ef49c7a6c349b3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c1ef49c7a6c349b3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c1ef49c7a6c349b3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c1ef49c7a6c349b3)]
    fn reference_c1ef49c7a6c349b3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c1ef49c7a6c349b3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ca26220a000e4060(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CA26220A000E4060,
        GROUP_NAME,
        "count_rust_script_ca26220a000e4060"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ca26220a000e4060)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ca26220a000e4060)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ca26220a000e4060)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ca26220a000e4060)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ca26220a000e4060)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ca26220a000e4060)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ca26220a000e4060)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ca26220a000e4060)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ca26220a000e4060)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ca26220a000e4060)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ca26220a000e4060)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ca26220a000e4060)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ca26220a000e4060)]
    fn rust_ca26220a000e4060(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ca26220a000e4060"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca26220a000e4060(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA26220A000E4060,
        GROUP_NAME,
        "count_rust_script_ca26220a000e4060"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca26220a000e4060)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca26220a000e4060)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca26220a000e4060)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca26220a000e4060)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca26220a000e4060)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca26220a000e4060)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca26220a000e4060)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca26220a000e4060)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca26220a000e4060)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca26220a000e4060)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca26220a000e4060)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca26220a000e4060)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca26220a000e4060)]
    fn reference_ca26220a000e4060(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca26220a000e4060"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e4b73a332a16d4e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E4B73A332A16D4E3,
        GROUP_NAME,
        "count_rust_link_rel_stylesheet_e4b73a332a16d4e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e4b73a332a16d4e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e4b73a332a16d4e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e4b73a332a16d4e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e4b73a332a16d4e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e4b73a332a16d4e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e4b73a332a16d4e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e4b73a332a16d4e3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e4b73a332a16d4e3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e4b73a332a16d4e3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e4b73a332a16d4e3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e4b73a332a16d4e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e4b73a332a16d4e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e4b73a332a16d4e3)]
    fn rust_e4b73a332a16d4e3(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e4b73a332a16d4e3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e4b73a332a16d4e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E4B73A332A16D4E3,
        GROUP_NAME,
        "count_rust_link_rel_stylesheet_e4b73a332a16d4e3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e4b73a332a16d4e3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e4b73a332a16d4e3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e4b73a332a16d4e3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e4b73a332a16d4e3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e4b73a332a16d4e3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e4b73a332a16d4e3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e4b73a332a16d4e3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e4b73a332a16d4e3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e4b73a332a16d4e3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e4b73a332a16d4e3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e4b73a332a16d4e3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e4b73a332a16d4e3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e4b73a332a16d4e3)]
    fn reference_e4b73a332a16d4e3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e4b73a332a16d4e3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_22b417fc423b2526(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_22B417FC423B2526,
        GROUP_NAME,
        "count_javascript_import_s_s_from_22b417fc423b2526"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_22b417fc423b2526)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_22b417fc423b2526)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_22b417fc423b2526)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_22b417fc423b2526)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_22b417fc423b2526)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_22b417fc423b2526)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_22b417fc423b2526)]
    #[bench::zero_run(args = (7usize), setup = setup_native_22b417fc423b2526)]
    #[bench::space_run(args = (8usize), setup = setup_native_22b417fc423b2526)]
    #[bench::newline_run(args = (9usize), setup = setup_native_22b417fc423b2526)]
    #[bench::alternating(args = (10usize), setup = setup_native_22b417fc423b2526)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_22b417fc423b2526)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_22b417fc423b2526)]
    fn native_22b417fc423b2526(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_22b417fc423b2526"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_22b417fc423b2526(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_22B417FC423B2526,
        GROUP_NAME,
        "count_rust_import_s_s_from_22b417fc423b2526"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_22b417fc423b2526)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_22b417fc423b2526)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_22b417fc423b2526)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_22b417fc423b2526)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_22b417fc423b2526)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_22b417fc423b2526)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_22b417fc423b2526)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_22b417fc423b2526)]
    #[bench::space_run(args = (8usize), setup = setup_rust_22b417fc423b2526)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_22b417fc423b2526)]
    #[bench::alternating(args = (10usize), setup = setup_rust_22b417fc423b2526)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_22b417fc423b2526)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_22b417fc423b2526)]
    fn rust_22b417fc423b2526(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_22b417fc423b2526"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_22b417fc423b2526(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_22B417FC423B2526,
        GROUP_NAME,
        "count_rust_import_s_s_from_22b417fc423b2526"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_22b417fc423b2526)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_22b417fc423b2526)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_22b417fc423b2526)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_22b417fc423b2526)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_22b417fc423b2526)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_22b417fc423b2526)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_22b417fc423b2526)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_22b417fc423b2526)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_22b417fc423b2526)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_22b417fc423b2526)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_22b417fc423b2526)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_22b417fc423b2526)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_22b417fc423b2526)]
    fn reference_22b417fc423b2526(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_22b417fc423b2526"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d85a26691c868067(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D85A26691C868067,
        GROUP_NAME,
        "count_javascript_export_s_s_from_d85a26691c868067"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d85a26691c868067)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d85a26691c868067)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d85a26691c868067)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d85a26691c868067)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d85a26691c868067)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d85a26691c868067)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d85a26691c868067)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d85a26691c868067)]
    #[bench::space_run(args = (8usize), setup = setup_native_d85a26691c868067)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d85a26691c868067)]
    #[bench::alternating(args = (10usize), setup = setup_native_d85a26691c868067)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d85a26691c868067)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d85a26691c868067)]
    fn native_d85a26691c868067(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d85a26691c868067"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d85a26691c868067(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D85A26691C868067,
        GROUP_NAME,
        "count_rust_export_s_s_from_d85a26691c868067"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d85a26691c868067)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d85a26691c868067)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d85a26691c868067)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d85a26691c868067)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d85a26691c868067)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d85a26691c868067)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d85a26691c868067)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d85a26691c868067)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d85a26691c868067)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d85a26691c868067)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d85a26691c868067)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d85a26691c868067)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d85a26691c868067)]
    fn rust_d85a26691c868067(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d85a26691c868067"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d85a26691c868067(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D85A26691C868067,
        GROUP_NAME,
        "count_rust_export_s_s_from_d85a26691c868067"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d85a26691c868067)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d85a26691c868067)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d85a26691c868067)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d85a26691c868067)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d85a26691c868067)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d85a26691c868067)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d85a26691c868067)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d85a26691c868067)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d85a26691c868067)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d85a26691c868067)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d85a26691c868067)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d85a26691c868067)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d85a26691c868067)]
    fn reference_d85a26691c868067(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d85a26691c868067"
        );
        std::hint::black_box(result)
    }
    fn setup_native_559fa547924bd39b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_559FA547924BD39B,
        GROUP_NAME,
        "count_javascript_ariarole_s_s_w_559fa547924bd39b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_559fa547924bd39b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_559fa547924bd39b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_559fa547924bd39b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_559fa547924bd39b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_559fa547924bd39b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_559fa547924bd39b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_559fa547924bd39b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_559fa547924bd39b)]
    #[bench::space_run(args = (8usize), setup = setup_native_559fa547924bd39b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_559fa547924bd39b)]
    #[bench::alternating(args = (10usize), setup = setup_native_559fa547924bd39b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_559fa547924bd39b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_559fa547924bd39b)]
    fn native_559fa547924bd39b(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_559fa547924bd39b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_559fa547924bd39b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_559FA547924BD39B,
        GROUP_NAME,
        "count_rust_ariarole_s_s_w_559fa547924bd39b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_559fa547924bd39b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_559fa547924bd39b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_559fa547924bd39b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_559fa547924bd39b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_559fa547924bd39b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_559fa547924bd39b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_559fa547924bd39b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_559fa547924bd39b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_559fa547924bd39b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_559fa547924bd39b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_559fa547924bd39b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_559fa547924bd39b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_559fa547924bd39b)]
    fn rust_559fa547924bd39b(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_559fa547924bd39b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_559fa547924bd39b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_559FA547924BD39B,
        GROUP_NAME,
        "count_rust_ariarole_s_s_w_559fa547924bd39b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_559fa547924bd39b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_559fa547924bd39b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_559fa547924bd39b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_559fa547924bd39b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_559fa547924bd39b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_559fa547924bd39b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_559fa547924bd39b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_559fa547924bd39b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_559fa547924bd39b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_559fa547924bd39b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_559fa547924bd39b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_559fa547924bd39b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_559fa547924bd39b)]
    fn reference_559fa547924bd39b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_559fa547924bd39b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_035ae70f38942752(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_035AE70F38942752,
        GROUP_NAME,
        "count_javascript_s_vite_ignore_s_035ae70f38942752"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_035ae70f38942752)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_035ae70f38942752)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_035ae70f38942752)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_035ae70f38942752)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_035ae70f38942752)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_035ae70f38942752)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_035ae70f38942752)]
    #[bench::zero_run(args = (7usize), setup = setup_native_035ae70f38942752)]
    #[bench::space_run(args = (8usize), setup = setup_native_035ae70f38942752)]
    #[bench::newline_run(args = (9usize), setup = setup_native_035ae70f38942752)]
    #[bench::alternating(args = (10usize), setup = setup_native_035ae70f38942752)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_035ae70f38942752)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_035ae70f38942752)]
    fn native_035ae70f38942752(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_035ae70f38942752"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_035ae70f38942752(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_035AE70F38942752,
        GROUP_NAME,
        "count_rust_s_vite_ignore_s_035ae70f38942752"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_035ae70f38942752)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_035ae70f38942752)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_035ae70f38942752)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_035ae70f38942752)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_035ae70f38942752)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_035ae70f38942752)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_035ae70f38942752)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_035ae70f38942752)]
    #[bench::space_run(args = (8usize), setup = setup_rust_035ae70f38942752)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_035ae70f38942752)]
    #[bench::alternating(args = (10usize), setup = setup_rust_035ae70f38942752)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_035ae70f38942752)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_035ae70f38942752)]
    fn rust_035ae70f38942752(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_035ae70f38942752"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_035ae70f38942752(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_035AE70F38942752,
        GROUP_NAME,
        "count_rust_s_vite_ignore_s_035ae70f38942752"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_035ae70f38942752)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_035ae70f38942752)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_035ae70f38942752)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_035ae70f38942752)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_035ae70f38942752)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_035ae70f38942752)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_035ae70f38942752)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_035ae70f38942752)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_035ae70f38942752)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_035ae70f38942752)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_035ae70f38942752)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_035ae70f38942752)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_035ae70f38942752)]
    fn reference_035ae70f38942752(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_035ae70f38942752"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6ea8c0d13bbf8269(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6EA8C0D13BBF8269,
        GROUP_NAME,
        "count_javascript_lightningcss_global_not_reco_6ea8c0d13bbf8269"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6ea8c0d13bbf8269)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6ea8c0d13bbf8269)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6ea8c0d13bbf8269)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6ea8c0d13bbf8269)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6ea8c0d13bbf8269)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6ea8c0d13bbf8269)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6ea8c0d13bbf8269)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6ea8c0d13bbf8269)]
    #[bench::space_run(args = (8usize), setup = setup_native_6ea8c0d13bbf8269)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6ea8c0d13bbf8269)]
    #[bench::alternating(args = (10usize), setup = setup_native_6ea8c0d13bbf8269)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6ea8c0d13bbf8269)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6ea8c0d13bbf8269)]
    fn native_6ea8c0d13bbf8269(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6ea8c0d13bbf8269"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6ea8c0d13bbf8269(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6EA8C0D13BBF8269,
        GROUP_NAME,
        "count_rust_lightningcss_global_not_reco_6ea8c0d13bbf8269"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6ea8c0d13bbf8269)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6ea8c0d13bbf8269)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6ea8c0d13bbf8269)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6ea8c0d13bbf8269)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6ea8c0d13bbf8269)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6ea8c0d13bbf8269)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6ea8c0d13bbf8269)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6ea8c0d13bbf8269)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6ea8c0d13bbf8269)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6ea8c0d13bbf8269)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6ea8c0d13bbf8269)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6ea8c0d13bbf8269)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6ea8c0d13bbf8269)]
    fn rust_6ea8c0d13bbf8269(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6ea8c0d13bbf8269"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6ea8c0d13bbf8269(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6EA8C0D13BBF8269,
        GROUP_NAME,
        "count_rust_lightningcss_global_not_reco_6ea8c0d13bbf8269"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6ea8c0d13bbf8269)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6ea8c0d13bbf8269)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6ea8c0d13bbf8269)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6ea8c0d13bbf8269)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6ea8c0d13bbf8269)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6ea8c0d13bbf8269)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6ea8c0d13bbf8269)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6ea8c0d13bbf8269)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6ea8c0d13bbf8269)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6ea8c0d13bbf8269)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6ea8c0d13bbf8269)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6ea8c0d13bbf8269)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6ea8c0d13bbf8269)]
    fn reference_6ea8c0d13bbf8269(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6ea8c0d13bbf8269"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b5800490cd147846(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B5800490CD147846,
        GROUP_NAME,
        "count_javascript_s_i_s_b5800490cd147846"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b5800490cd147846)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b5800490cd147846)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b5800490cd147846)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b5800490cd147846)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b5800490cd147846)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b5800490cd147846)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b5800490cd147846)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b5800490cd147846)]
    #[bench::space_run(args = (8usize), setup = setup_native_b5800490cd147846)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b5800490cd147846)]
    #[bench::alternating(args = (10usize), setup = setup_native_b5800490cd147846)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b5800490cd147846)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b5800490cd147846)]
    fn native_b5800490cd147846(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b5800490cd147846"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b5800490cd147846(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B5800490CD147846, GROUP_NAME, "count_rust_s_i_s_b5800490cd147846")]
    #[bench::empty(args = (0usize), setup = setup_rust_b5800490cd147846)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b5800490cd147846)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b5800490cd147846)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b5800490cd147846)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b5800490cd147846)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b5800490cd147846)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b5800490cd147846)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b5800490cd147846)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b5800490cd147846)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b5800490cd147846)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b5800490cd147846)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b5800490cd147846)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b5800490cd147846)]
    fn rust_b5800490cd147846(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b5800490cd147846"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b5800490cd147846(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B5800490CD147846,
        GROUP_NAME,
        "count_rust_s_i_s_b5800490cd147846"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b5800490cd147846)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b5800490cd147846)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b5800490cd147846)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b5800490cd147846)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b5800490cd147846)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b5800490cd147846)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b5800490cd147846)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b5800490cd147846)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b5800490cd147846)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b5800490cd147846)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b5800490cd147846)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b5800490cd147846)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b5800490cd147846)]
    fn reference_b5800490cd147846(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b5800490cd147846"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ceece79e407f0935(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CEECE79E407F0935,
        GROUP_NAME,
        "count_javascript_import_meta_s_s_ceece79e407f0935"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ceece79e407f0935)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ceece79e407f0935)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ceece79e407f0935)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ceece79e407f0935)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ceece79e407f0935)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ceece79e407f0935)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ceece79e407f0935)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ceece79e407f0935)]
    #[bench::space_run(args = (8usize), setup = setup_native_ceece79e407f0935)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ceece79e407f0935)]
    #[bench::alternating(args = (10usize), setup = setup_native_ceece79e407f0935)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ceece79e407f0935)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ceece79e407f0935)]
    fn native_ceece79e407f0935(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ceece79e407f0935"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ceece79e407f0935(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CEECE79E407F0935,
        GROUP_NAME,
        "count_rust_import_meta_s_s_ceece79e407f0935"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ceece79e407f0935)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ceece79e407f0935)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ceece79e407f0935)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ceece79e407f0935)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ceece79e407f0935)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ceece79e407f0935)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ceece79e407f0935)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ceece79e407f0935)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ceece79e407f0935)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ceece79e407f0935)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ceece79e407f0935)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ceece79e407f0935)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ceece79e407f0935)]
    fn rust_ceece79e407f0935(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ceece79e407f0935"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ceece79e407f0935(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CEECE79E407F0935,
        GROUP_NAME,
        "count_rust_import_meta_s_s_ceece79e407f0935"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ceece79e407f0935)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ceece79e407f0935)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ceece79e407f0935)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ceece79e407f0935)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ceece79e407f0935)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ceece79e407f0935)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ceece79e407f0935)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ceece79e407f0935)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ceece79e407f0935)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ceece79e407f0935)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ceece79e407f0935)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ceece79e407f0935)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ceece79e407f0935)]
    fn reference_ceece79e407f0935(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ceece79e407f0935"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fb362bc0b41450cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FB362BC0B41450CD,
        GROUP_NAME,
        "count_javascript_vite_building_for_production_fb362bc0b41450cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fb362bc0b41450cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fb362bc0b41450cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fb362bc0b41450cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fb362bc0b41450cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fb362bc0b41450cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fb362bc0b41450cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fb362bc0b41450cd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fb362bc0b41450cd)]
    #[bench::space_run(args = (8usize), setup = setup_native_fb362bc0b41450cd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fb362bc0b41450cd)]
    #[bench::alternating(args = (10usize), setup = setup_native_fb362bc0b41450cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fb362bc0b41450cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fb362bc0b41450cd)]
    fn native_fb362bc0b41450cd(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fb362bc0b41450cd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fb362bc0b41450cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FB362BC0B41450CD,
        GROUP_NAME,
        "count_rust_vite_building_for_production_fb362bc0b41450cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fb362bc0b41450cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fb362bc0b41450cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fb362bc0b41450cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fb362bc0b41450cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fb362bc0b41450cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fb362bc0b41450cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fb362bc0b41450cd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fb362bc0b41450cd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fb362bc0b41450cd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fb362bc0b41450cd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fb362bc0b41450cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fb362bc0b41450cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fb362bc0b41450cd)]
    fn rust_fb362bc0b41450cd(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fb362bc0b41450cd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fb362bc0b41450cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FB362BC0B41450CD,
        GROUP_NAME,
        "count_rust_vite_building_for_production_fb362bc0b41450cd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fb362bc0b41450cd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fb362bc0b41450cd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fb362bc0b41450cd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fb362bc0b41450cd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fb362bc0b41450cd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fb362bc0b41450cd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fb362bc0b41450cd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fb362bc0b41450cd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fb362bc0b41450cd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fb362bc0b41450cd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fb362bc0b41450cd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fb362bc0b41450cd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fb362bc0b41450cd)]
    fn reference_fb362bc0b41450cd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fb362bc0b41450cd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_17c09b684843de91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_17C09B684843DE91,
        GROUP_NAME,
        "count_javascript_s_astro_remove_start_17c09b684843de91"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_17c09b684843de91)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_17c09b684843de91)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_17c09b684843de91)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_17c09b684843de91)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_17c09b684843de91)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_17c09b684843de91)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_17c09b684843de91)]
    #[bench::zero_run(args = (7usize), setup = setup_native_17c09b684843de91)]
    #[bench::space_run(args = (8usize), setup = setup_native_17c09b684843de91)]
    #[bench::newline_run(args = (9usize), setup = setup_native_17c09b684843de91)]
    #[bench::alternating(args = (10usize), setup = setup_native_17c09b684843de91)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_17c09b684843de91)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_17c09b684843de91)]
    fn native_17c09b684843de91(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_17c09b684843de91"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_17c09b684843de91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_17C09B684843DE91,
        GROUP_NAME,
        "count_rust_s_astro_remove_start_17c09b684843de91"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_17c09b684843de91)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_17c09b684843de91)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_17c09b684843de91)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_17c09b684843de91)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_17c09b684843de91)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_17c09b684843de91)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_17c09b684843de91)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_17c09b684843de91)]
    #[bench::space_run(args = (8usize), setup = setup_rust_17c09b684843de91)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_17c09b684843de91)]
    #[bench::alternating(args = (10usize), setup = setup_rust_17c09b684843de91)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_17c09b684843de91)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_17c09b684843de91)]
    fn rust_17c09b684843de91(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_17c09b684843de91"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_17c09b684843de91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_17C09B684843DE91,
        GROUP_NAME,
        "count_rust_s_astro_remove_start_17c09b684843de91"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_17c09b684843de91)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_17c09b684843de91)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_17c09b684843de91)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_17c09b684843de91)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_17c09b684843de91)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_17c09b684843de91)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_17c09b684843de91)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_17c09b684843de91)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_17c09b684843de91)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_17c09b684843de91)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_17c09b684843de91)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_17c09b684843de91)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_17c09b684843de91)]
    fn reference_17c09b684843de91(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_17c09b684843de91"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7b6f101a11d6e2f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7B6F101A11D6E2F8,
        GROUP_NAME,
        "count_javascript_w_7b6f101a11d6e2f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7b6f101a11d6e2f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7b6f101a11d6e2f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7b6f101a11d6e2f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7b6f101a11d6e2f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7b6f101a11d6e2f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7b6f101a11d6e2f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7b6f101a11d6e2f8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7b6f101a11d6e2f8)]
    #[bench::space_run(args = (8usize), setup = setup_native_7b6f101a11d6e2f8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7b6f101a11d6e2f8)]
    #[bench::alternating(args = (10usize), setup = setup_native_7b6f101a11d6e2f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7b6f101a11d6e2f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7b6f101a11d6e2f8)]
    fn native_7b6f101a11d6e2f8(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7b6f101a11d6e2f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b6f101a11d6e2f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7B6F101A11D6E2F8, GROUP_NAME, "count_rust_w_7b6f101a11d6e2f8")]
    #[bench::empty(args = (0usize), setup = setup_rust_7b6f101a11d6e2f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b6f101a11d6e2f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b6f101a11d6e2f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b6f101a11d6e2f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b6f101a11d6e2f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b6f101a11d6e2f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b6f101a11d6e2f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b6f101a11d6e2f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b6f101a11d6e2f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b6f101a11d6e2f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b6f101a11d6e2f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b6f101a11d6e2f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b6f101a11d6e2f8)]
    fn rust_7b6f101a11d6e2f8(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b6f101a11d6e2f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b6f101a11d6e2f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B6F101A11D6E2F8,
        GROUP_NAME,
        "count_rust_w_7b6f101a11d6e2f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b6f101a11d6e2f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b6f101a11d6e2f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b6f101a11d6e2f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b6f101a11d6e2f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b6f101a11d6e2f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b6f101a11d6e2f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b6f101a11d6e2f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b6f101a11d6e2f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b6f101a11d6e2f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b6f101a11d6e2f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b6f101a11d6e2f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b6f101a11d6e2f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b6f101a11d6e2f8)]
    fn reference_7b6f101a11d6e2f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b6f101a11d6e2f8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a3877cebd5d8d935(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A3877CEBD5D8D935,
        GROUP_NAME,
        "count_javascript_w_a3877cebd5d8d935"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a3877cebd5d8d935)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a3877cebd5d8d935)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a3877cebd5d8d935)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a3877cebd5d8d935)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a3877cebd5d8d935)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a3877cebd5d8d935)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a3877cebd5d8d935)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a3877cebd5d8d935)]
    #[bench::space_run(args = (8usize), setup = setup_native_a3877cebd5d8d935)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a3877cebd5d8d935)]
    #[bench::alternating(args = (10usize), setup = setup_native_a3877cebd5d8d935)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a3877cebd5d8d935)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a3877cebd5d8d935)]
    fn native_a3877cebd5d8d935(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a3877cebd5d8d935"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a3877cebd5d8d935(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A3877CEBD5D8D935, GROUP_NAME, "count_rust_w_a3877cebd5d8d935")]
    #[bench::empty(args = (0usize), setup = setup_rust_a3877cebd5d8d935)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a3877cebd5d8d935)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a3877cebd5d8d935)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a3877cebd5d8d935)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a3877cebd5d8d935)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a3877cebd5d8d935)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a3877cebd5d8d935)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a3877cebd5d8d935)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a3877cebd5d8d935)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a3877cebd5d8d935)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a3877cebd5d8d935)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a3877cebd5d8d935)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a3877cebd5d8d935)]
    fn rust_a3877cebd5d8d935(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a3877cebd5d8d935"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a3877cebd5d8d935(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A3877CEBD5D8D935,
        GROUP_NAME,
        "count_rust_w_a3877cebd5d8d935"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a3877cebd5d8d935)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a3877cebd5d8d935)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a3877cebd5d8d935)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a3877cebd5d8d935)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a3877cebd5d8d935)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a3877cebd5d8d935)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a3877cebd5d8d935)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a3877cebd5d8d935)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a3877cebd5d8d935)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a3877cebd5d8d935)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a3877cebd5d8d935)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a3877cebd5d8d935)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a3877cebd5d8d935)]
    fn reference_a3877cebd5d8d935(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a3877cebd5d8d935"
        );
        std::hint::black_box(result)
    }
    fn setup_native_02d4ffef092410d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_02D4FFEF092410D4,
        GROUP_NAME,
        "count_javascript_testfilename_02d4ffef092410d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_02d4ffef092410d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_02d4ffef092410d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_02d4ffef092410d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_02d4ffef092410d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_02d4ffef092410d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_02d4ffef092410d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_02d4ffef092410d4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_02d4ffef092410d4)]
    #[bench::space_run(args = (8usize), setup = setup_native_02d4ffef092410d4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_02d4ffef092410d4)]
    #[bench::alternating(args = (10usize), setup = setup_native_02d4ffef092410d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_02d4ffef092410d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_02d4ffef092410d4)]
    fn native_02d4ffef092410d4(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_02d4ffef092410d4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_02d4ffef092410d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_02D4FFEF092410D4,
        GROUP_NAME,
        "count_rust_testfilename_02d4ffef092410d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_02d4ffef092410d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_02d4ffef092410d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_02d4ffef092410d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_02d4ffef092410d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_02d4ffef092410d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_02d4ffef092410d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_02d4ffef092410d4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_02d4ffef092410d4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_02d4ffef092410d4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_02d4ffef092410d4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_02d4ffef092410d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_02d4ffef092410d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_02d4ffef092410d4)]
    fn rust_02d4ffef092410d4(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_02d4ffef092410d4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_02d4ffef092410d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_02D4FFEF092410D4,
        GROUP_NAME,
        "count_rust_testfilename_02d4ffef092410d4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_02d4ffef092410d4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_02d4ffef092410d4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_02d4ffef092410d4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_02d4ffef092410d4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_02d4ffef092410d4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_02d4ffef092410d4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_02d4ffef092410d4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_02d4ffef092410d4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_02d4ffef092410d4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_02d4ffef092410d4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_02d4ffef092410d4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_02d4ffef092410d4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_02d4ffef092410d4)]
    fn reference_02d4ffef092410d4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_02d4ffef092410d4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_04387306272d4390(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_04387306272D4390,
        GROUP_NAME,
        "count_javascript_testfiledir_04387306272d4390"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_04387306272d4390)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_04387306272d4390)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_04387306272d4390)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_04387306272d4390)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_04387306272d4390)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_04387306272d4390)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_04387306272d4390)]
    #[bench::zero_run(args = (7usize), setup = setup_native_04387306272d4390)]
    #[bench::space_run(args = (8usize), setup = setup_native_04387306272d4390)]
    #[bench::newline_run(args = (9usize), setup = setup_native_04387306272d4390)]
    #[bench::alternating(args = (10usize), setup = setup_native_04387306272d4390)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_04387306272d4390)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_04387306272d4390)]
    fn native_04387306272d4390(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_04387306272d4390"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_04387306272d4390(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_04387306272D4390,
        GROUP_NAME,
        "count_rust_testfiledir_04387306272d4390"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_04387306272d4390)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_04387306272d4390)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_04387306272d4390)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_04387306272d4390)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_04387306272d4390)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_04387306272d4390)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_04387306272d4390)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_04387306272d4390)]
    #[bench::space_run(args = (8usize), setup = setup_rust_04387306272d4390)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_04387306272d4390)]
    #[bench::alternating(args = (10usize), setup = setup_rust_04387306272d4390)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_04387306272d4390)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_04387306272d4390)]
    fn rust_04387306272d4390(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_04387306272d4390"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_04387306272d4390(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_04387306272D4390,
        GROUP_NAME,
        "count_rust_testfiledir_04387306272d4390"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_04387306272d4390)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_04387306272d4390)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_04387306272d4390)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_04387306272d4390)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_04387306272d4390)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_04387306272d4390)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_04387306272d4390)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_04387306272d4390)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_04387306272d4390)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_04387306272d4390)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_04387306272d4390)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_04387306272d4390)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_04387306272d4390)]
    fn reference_04387306272d4390(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_04387306272d4390"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0e39f83066b788be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0E39F83066B788BE,
        GROUP_NAME,
        "count_javascript_testname_0e39f83066b788be"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0e39f83066b788be)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0e39f83066b788be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0e39f83066b788be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0e39f83066b788be)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0e39f83066b788be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0e39f83066b788be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0e39f83066b788be)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0e39f83066b788be)]
    #[bench::space_run(args = (8usize), setup = setup_native_0e39f83066b788be)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0e39f83066b788be)]
    #[bench::alternating(args = (10usize), setup = setup_native_0e39f83066b788be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0e39f83066b788be)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0e39f83066b788be)]
    fn native_0e39f83066b788be(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0e39f83066b788be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0e39f83066b788be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0E39F83066B788BE,
        GROUP_NAME,
        "count_rust_testname_0e39f83066b788be"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0e39f83066b788be)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0e39f83066b788be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0e39f83066b788be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0e39f83066b788be)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0e39f83066b788be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0e39f83066b788be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0e39f83066b788be)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0e39f83066b788be)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0e39f83066b788be)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0e39f83066b788be)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0e39f83066b788be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0e39f83066b788be)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0e39f83066b788be)]
    fn rust_0e39f83066b788be(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0e39f83066b788be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0e39f83066b788be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0E39F83066B788BE,
        GROUP_NAME,
        "count_rust_testname_0e39f83066b788be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0e39f83066b788be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0e39f83066b788be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0e39f83066b788be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0e39f83066b788be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0e39f83066b788be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0e39f83066b788be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0e39f83066b788be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0e39f83066b788be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0e39f83066b788be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0e39f83066b788be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0e39f83066b788be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0e39f83066b788be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0e39f83066b788be)]
    fn reference_0e39f83066b788be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0e39f83066b788be"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2a5fa156a0e3273e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2A5FA156A0E3273E,
        GROUP_NAME,
        "count_javascript_platform_2a5fa156a0e3273e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2a5fa156a0e3273e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2a5fa156a0e3273e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2a5fa156a0e3273e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2a5fa156a0e3273e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2a5fa156a0e3273e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2a5fa156a0e3273e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2a5fa156a0e3273e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2a5fa156a0e3273e)]
    #[bench::space_run(args = (8usize), setup = setup_native_2a5fa156a0e3273e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2a5fa156a0e3273e)]
    #[bench::alternating(args = (10usize), setup = setup_native_2a5fa156a0e3273e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2a5fa156a0e3273e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2a5fa156a0e3273e)]
    fn native_2a5fa156a0e3273e(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2a5fa156a0e3273e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2a5fa156a0e3273e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2A5FA156A0E3273E,
        GROUP_NAME,
        "count_rust_platform_2a5fa156a0e3273e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2a5fa156a0e3273e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2a5fa156a0e3273e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2a5fa156a0e3273e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2a5fa156a0e3273e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2a5fa156a0e3273e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2a5fa156a0e3273e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2a5fa156a0e3273e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2a5fa156a0e3273e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2a5fa156a0e3273e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2a5fa156a0e3273e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2a5fa156a0e3273e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2a5fa156a0e3273e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2a5fa156a0e3273e)]
    fn rust_2a5fa156a0e3273e(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2a5fa156a0e3273e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2a5fa156a0e3273e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2A5FA156A0E3273E,
        GROUP_NAME,
        "count_rust_platform_2a5fa156a0e3273e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2a5fa156a0e3273e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2a5fa156a0e3273e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2a5fa156a0e3273e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2a5fa156a0e3273e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2a5fa156a0e3273e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2a5fa156a0e3273e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2a5fa156a0e3273e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2a5fa156a0e3273e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2a5fa156a0e3273e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2a5fa156a0e3273e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2a5fa156a0e3273e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2a5fa156a0e3273e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2a5fa156a0e3273e)]
    fn reference_2a5fa156a0e3273e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2a5fa156a0e3273e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_557b6e4f12a90e0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_557B6E4F12A90E0B,
        GROUP_NAME,
        "count_javascript_projectname_557b6e4f12a90e0b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_557b6e4f12a90e0b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_557b6e4f12a90e0b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_557b6e4f12a90e0b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_557b6e4f12a90e0b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_557b6e4f12a90e0b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_557b6e4f12a90e0b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_557b6e4f12a90e0b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_557b6e4f12a90e0b)]
    #[bench::space_run(args = (8usize), setup = setup_native_557b6e4f12a90e0b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_557b6e4f12a90e0b)]
    #[bench::alternating(args = (10usize), setup = setup_native_557b6e4f12a90e0b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_557b6e4f12a90e0b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_557b6e4f12a90e0b)]
    fn native_557b6e4f12a90e0b(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_557b6e4f12a90e0b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_557b6e4f12a90e0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_557B6E4F12A90E0B,
        GROUP_NAME,
        "count_rust_projectname_557b6e4f12a90e0b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_557b6e4f12a90e0b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_557b6e4f12a90e0b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_557b6e4f12a90e0b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_557b6e4f12a90e0b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_557b6e4f12a90e0b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_557b6e4f12a90e0b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_557b6e4f12a90e0b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_557b6e4f12a90e0b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_557b6e4f12a90e0b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_557b6e4f12a90e0b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_557b6e4f12a90e0b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_557b6e4f12a90e0b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_557b6e4f12a90e0b)]
    fn rust_557b6e4f12a90e0b(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_557b6e4f12a90e0b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_557b6e4f12a90e0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_557B6E4F12A90E0B,
        GROUP_NAME,
        "count_rust_projectname_557b6e4f12a90e0b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_557b6e4f12a90e0b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_557b6e4f12a90e0b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_557b6e4f12a90e0b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_557b6e4f12a90e0b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_557b6e4f12a90e0b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_557b6e4f12a90e0b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_557b6e4f12a90e0b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_557b6e4f12a90e0b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_557b6e4f12a90e0b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_557b6e4f12a90e0b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_557b6e4f12a90e0b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_557b6e4f12a90e0b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_557b6e4f12a90e0b)]
    fn reference_557b6e4f12a90e0b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_557b6e4f12a90e0b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5a9e73d955b605fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5A9E73D955B605FE,
        GROUP_NAME,
        "count_javascript_testdir_5a9e73d955b605fe"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5a9e73d955b605fe)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5a9e73d955b605fe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5a9e73d955b605fe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5a9e73d955b605fe)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5a9e73d955b605fe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5a9e73d955b605fe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5a9e73d955b605fe)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5a9e73d955b605fe)]
    #[bench::space_run(args = (8usize), setup = setup_native_5a9e73d955b605fe)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5a9e73d955b605fe)]
    #[bench::alternating(args = (10usize), setup = setup_native_5a9e73d955b605fe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5a9e73d955b605fe)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5a9e73d955b605fe)]
    fn native_5a9e73d955b605fe(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5a9e73d955b605fe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5a9e73d955b605fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5A9E73D955B605FE,
        GROUP_NAME,
        "count_rust_testdir_5a9e73d955b605fe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5a9e73d955b605fe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5a9e73d955b605fe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5a9e73d955b605fe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5a9e73d955b605fe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5a9e73d955b605fe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5a9e73d955b605fe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5a9e73d955b605fe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5a9e73d955b605fe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5a9e73d955b605fe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5a9e73d955b605fe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5a9e73d955b605fe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5a9e73d955b605fe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5a9e73d955b605fe)]
    fn rust_5a9e73d955b605fe(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5a9e73d955b605fe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5a9e73d955b605fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5A9E73D955B605FE,
        GROUP_NAME,
        "count_rust_testdir_5a9e73d955b605fe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5a9e73d955b605fe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5a9e73d955b605fe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5a9e73d955b605fe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5a9e73d955b605fe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5a9e73d955b605fe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5a9e73d955b605fe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5a9e73d955b605fe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5a9e73d955b605fe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5a9e73d955b605fe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5a9e73d955b605fe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5a9e73d955b605fe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5a9e73d955b605fe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5a9e73d955b605fe)]
    fn reference_5a9e73d955b605fe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5a9e73d955b605fe"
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
                criterion::BenchmarkId::new(NATIVE_0273AC0D90F8AD44.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0273ac0d90f8ad44(regime);
                    bencher.iter(|| native_0273ac0d90f8ad44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0273AC0D90F8AD44.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0273ac0d90f8ad44(regime);
                    bencher.iter(|| rust_0273ac0d90f8ad44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0273AC0D90F8AD44.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0273ac0d90f8ad44(regime);
                    bencher.iter(|| reference_0273ac0d90f8ad44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_05049D44DB1F7939.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_05049d44db1f7939(regime);
                    bencher.iter(|| native_05049d44db1f7939(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_05049D44DB1F7939.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_05049d44db1f7939(regime);
                    bencher.iter(|| rust_05049d44db1f7939(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_05049D44DB1F7939.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_05049d44db1f7939(regime);
                    bencher.iter(|| reference_05049d44db1f7939(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0A3ABB5CBB8F856B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0a3abb5cbb8f856b(regime);
                    bencher.iter(|| rust_0a3abb5cbb8f856b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0A3ABB5CBB8F856B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0a3abb5cbb8f856b(regime);
                    bencher.iter(|| reference_0a3abb5cbb8f856b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_248A4E8E608C8F8B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_248a4e8e608c8f8b(regime);
                    bencher.iter(|| native_248a4e8e608c8f8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_248A4E8E608C8F8B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_248a4e8e608c8f8b(regime);
                    bencher.iter(|| rust_248a4e8e608c8f8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_248A4E8E608C8F8B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_248a4e8e608c8f8b(regime);
                    bencher.iter(|| reference_248a4e8e608c8f8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2A4522ED37F969DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2a4522ed37f969da(regime);
                    bencher.iter(|| native_2a4522ed37f969da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2A4522ED37F969DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2a4522ed37f969da(regime);
                    bencher.iter(|| rust_2a4522ed37f969da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2A4522ED37F969DA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2a4522ed37f969da(regime);
                    bencher.iter(|| reference_2a4522ed37f969da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_41467E1BC6479EFD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_41467e1bc6479efd(regime);
                    bencher.iter(|| native_41467e1bc6479efd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_41467E1BC6479EFD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_41467e1bc6479efd(regime);
                    bencher.iter(|| rust_41467e1bc6479efd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_41467E1BC6479EFD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_41467e1bc6479efd(regime);
                    bencher.iter(|| reference_41467e1bc6479efd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6AFACB86F28800CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6afacb86f28800cf(regime);
                    bencher.iter(|| native_6afacb86f28800cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6AFACB86F28800CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6afacb86f28800cf(regime);
                    bencher.iter(|| rust_6afacb86f28800cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6AFACB86F28800CF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6afacb86f28800cf(regime);
                    bencher.iter(|| reference_6afacb86f28800cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6BF0B604FCDD423A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6bf0b604fcdd423a(regime);
                    bencher.iter(|| native_6bf0b604fcdd423a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6BF0B604FCDD423A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6bf0b604fcdd423a(regime);
                    bencher.iter(|| rust_6bf0b604fcdd423a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6BF0B604FCDD423A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6bf0b604fcdd423a(regime);
                    bencher.iter(|| reference_6bf0b604fcdd423a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9B73AAE1E83A9263.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9b73aae1e83a9263(regime);
                    bencher.iter(|| native_9b73aae1e83a9263(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9B73AAE1E83A9263.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9b73aae1e83a9263(regime);
                    bencher.iter(|| rust_9b73aae1e83a9263(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9B73AAE1E83A9263.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9b73aae1e83a9263(regime);
                    bencher.iter(|| reference_9b73aae1e83a9263(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9DE0BD053B18F730.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9de0bd053b18f730(regime);
                    bencher.iter(|| native_9de0bd053b18f730(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9DE0BD053B18F730.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9de0bd053b18f730(regime);
                    bencher.iter(|| rust_9de0bd053b18f730(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9DE0BD053B18F730.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9de0bd053b18f730(regime);
                    bencher.iter(|| reference_9de0bd053b18f730(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A3ADF364ADCE1B29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a3adf364adce1b29(regime);
                    bencher.iter(|| native_a3adf364adce1b29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A3ADF364ADCE1B29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a3adf364adce1b29(regime);
                    bencher.iter(|| rust_a3adf364adce1b29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A3ADF364ADCE1B29.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a3adf364adce1b29(regime);
                    bencher.iter(|| reference_a3adf364adce1b29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A8E57012E8578DB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a8e57012e8578db5(regime);
                    bencher.iter(|| native_a8e57012e8578db5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A8E57012E8578DB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a8e57012e8578db5(regime);
                    bencher.iter(|| rust_a8e57012e8578db5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A8E57012E8578DB5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a8e57012e8578db5(regime);
                    bencher.iter(|| reference_a8e57012e8578db5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C1EF49C7A6C349B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c1ef49c7a6c349b3(regime);
                    bencher.iter(|| native_c1ef49c7a6c349b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C1EF49C7A6C349B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c1ef49c7a6c349b3(regime);
                    bencher.iter(|| rust_c1ef49c7a6c349b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C1EF49C7A6C349B3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c1ef49c7a6c349b3(regime);
                    bencher.iter(|| reference_c1ef49c7a6c349b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CA26220A000E4060.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ca26220a000e4060(regime);
                    bencher.iter(|| rust_ca26220a000e4060(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA26220A000E4060.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca26220a000e4060(regime);
                    bencher.iter(|| reference_ca26220a000e4060(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E4B73A332A16D4E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e4b73a332a16d4e3(regime);
                    bencher.iter(|| rust_e4b73a332a16d4e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E4B73A332A16D4E3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e4b73a332a16d4e3(regime);
                    bencher.iter(|| reference_e4b73a332a16d4e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_22B417FC423B2526.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_22b417fc423b2526(regime);
                    bencher.iter(|| native_22b417fc423b2526(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_22B417FC423B2526.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_22b417fc423b2526(regime);
                    bencher.iter(|| rust_22b417fc423b2526(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_22B417FC423B2526.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_22b417fc423b2526(regime);
                    bencher.iter(|| reference_22b417fc423b2526(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D85A26691C868067.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d85a26691c868067(regime);
                    bencher.iter(|| native_d85a26691c868067(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D85A26691C868067.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d85a26691c868067(regime);
                    bencher.iter(|| rust_d85a26691c868067(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D85A26691C868067.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d85a26691c868067(regime);
                    bencher.iter(|| reference_d85a26691c868067(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_559FA547924BD39B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_559fa547924bd39b(regime);
                    bencher.iter(|| native_559fa547924bd39b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_559FA547924BD39B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_559fa547924bd39b(regime);
                    bencher.iter(|| rust_559fa547924bd39b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_559FA547924BD39B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_559fa547924bd39b(regime);
                    bencher.iter(|| reference_559fa547924bd39b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_035AE70F38942752.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_035ae70f38942752(regime);
                    bencher.iter(|| native_035ae70f38942752(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_035AE70F38942752.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_035ae70f38942752(regime);
                    bencher.iter(|| rust_035ae70f38942752(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_035AE70F38942752.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_035ae70f38942752(regime);
                    bencher.iter(|| reference_035ae70f38942752(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6EA8C0D13BBF8269.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6ea8c0d13bbf8269(regime);
                    bencher.iter(|| native_6ea8c0d13bbf8269(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6EA8C0D13BBF8269.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6ea8c0d13bbf8269(regime);
                    bencher.iter(|| rust_6ea8c0d13bbf8269(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6EA8C0D13BBF8269.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6ea8c0d13bbf8269(regime);
                    bencher.iter(|| reference_6ea8c0d13bbf8269(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B5800490CD147846.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b5800490cd147846(regime);
                    bencher.iter(|| native_b5800490cd147846(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B5800490CD147846.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b5800490cd147846(regime);
                    bencher.iter(|| rust_b5800490cd147846(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B5800490CD147846.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b5800490cd147846(regime);
                    bencher.iter(|| reference_b5800490cd147846(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CEECE79E407F0935.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ceece79e407f0935(regime);
                    bencher.iter(|| native_ceece79e407f0935(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CEECE79E407F0935.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ceece79e407f0935(regime);
                    bencher.iter(|| rust_ceece79e407f0935(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CEECE79E407F0935.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ceece79e407f0935(regime);
                    bencher.iter(|| reference_ceece79e407f0935(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FB362BC0B41450CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fb362bc0b41450cd(regime);
                    bencher.iter(|| native_fb362bc0b41450cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FB362BC0B41450CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fb362bc0b41450cd(regime);
                    bencher.iter(|| rust_fb362bc0b41450cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FB362BC0B41450CD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fb362bc0b41450cd(regime);
                    bencher.iter(|| reference_fb362bc0b41450cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_17C09B684843DE91.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_17c09b684843de91(regime);
                    bencher.iter(|| native_17c09b684843de91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_17C09B684843DE91.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_17c09b684843de91(regime);
                    bencher.iter(|| rust_17c09b684843de91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_17C09B684843DE91.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_17c09b684843de91(regime);
                    bencher.iter(|| reference_17c09b684843de91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7B6F101A11D6E2F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7b6f101a11d6e2f8(regime);
                    bencher.iter(|| native_7b6f101a11d6e2f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B6F101A11D6E2F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b6f101a11d6e2f8(regime);
                    bencher.iter(|| rust_7b6f101a11d6e2f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B6F101A11D6E2F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b6f101a11d6e2f8(regime);
                    bencher.iter(|| reference_7b6f101a11d6e2f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A3877CEBD5D8D935.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a3877cebd5d8d935(regime);
                    bencher.iter(|| native_a3877cebd5d8d935(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A3877CEBD5D8D935.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a3877cebd5d8d935(regime);
                    bencher.iter(|| rust_a3877cebd5d8d935(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A3877CEBD5D8D935.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a3877cebd5d8d935(regime);
                    bencher.iter(|| reference_a3877cebd5d8d935(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_02D4FFEF092410D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_02d4ffef092410d4(regime);
                    bencher.iter(|| native_02d4ffef092410d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_02D4FFEF092410D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_02d4ffef092410d4(regime);
                    bencher.iter(|| rust_02d4ffef092410d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_02D4FFEF092410D4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_02d4ffef092410d4(regime);
                    bencher.iter(|| reference_02d4ffef092410d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_04387306272D4390.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_04387306272d4390(regime);
                    bencher.iter(|| native_04387306272d4390(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_04387306272D4390.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_04387306272d4390(regime);
                    bencher.iter(|| rust_04387306272d4390(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_04387306272D4390.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_04387306272d4390(regime);
                    bencher.iter(|| reference_04387306272d4390(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0E39F83066B788BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0e39f83066b788be(regime);
                    bencher.iter(|| native_0e39f83066b788be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0E39F83066B788BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0e39f83066b788be(regime);
                    bencher.iter(|| rust_0e39f83066b788be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0E39F83066B788BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0e39f83066b788be(regime);
                    bencher.iter(|| reference_0e39f83066b788be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2A5FA156A0E3273E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2a5fa156a0e3273e(regime);
                    bencher.iter(|| native_2a5fa156a0e3273e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2A5FA156A0E3273E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2a5fa156a0e3273e(regime);
                    bencher.iter(|| rust_2a5fa156a0e3273e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2A5FA156A0E3273E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2a5fa156a0e3273e(regime);
                    bencher.iter(|| reference_2a5fa156a0e3273e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_557B6E4F12A90E0B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_557b6e4f12a90e0b(regime);
                    bencher.iter(|| native_557b6e4f12a90e0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_557B6E4F12A90E0B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_557b6e4f12a90e0b(regime);
                    bencher.iter(|| rust_557b6e4f12a90e0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_557B6E4F12A90E0B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_557b6e4f12a90e0b(regime);
                    bencher.iter(|| reference_557b6e4f12a90e0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5A9E73D955B605FE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5a9e73d955b605fe(regime);
                    bencher.iter(|| native_5a9e73d955b605fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5A9E73D955B605FE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5a9e73d955b605fe(regime);
                    bencher.iter(|| rust_5a9e73d955b605fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5A9E73D955B605FE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5a9e73d955b605fe(regime);
                    bencher.iter(|| reference_5a9e73d955b605fe(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_0273AC0D90F8AD44 , RUST_0273AC0D90F8AD44 , REFERENCE_0273AC0D90F8AD44 , NATIVE_05049D44DB1F7939 , RUST_05049D44DB1F7939 , REFERENCE_05049D44DB1F7939 , RUST_0A3ABB5CBB8F856B , REFERENCE_0A3ABB5CBB8F856B , NATIVE_248A4E8E608C8F8B , RUST_248A4E8E608C8F8B , REFERENCE_248A4E8E608C8F8B , NATIVE_2A4522ED37F969DA , RUST_2A4522ED37F969DA , REFERENCE_2A4522ED37F969DA , NATIVE_41467E1BC6479EFD , RUST_41467E1BC6479EFD , REFERENCE_41467E1BC6479EFD , NATIVE_6AFACB86F28800CF , RUST_6AFACB86F28800CF , REFERENCE_6AFACB86F28800CF , NATIVE_6BF0B604FCDD423A , RUST_6BF0B604FCDD423A , REFERENCE_6BF0B604FCDD423A , NATIVE_9B73AAE1E83A9263 , RUST_9B73AAE1E83A9263 , REFERENCE_9B73AAE1E83A9263 , NATIVE_9DE0BD053B18F730 , RUST_9DE0BD053B18F730 , REFERENCE_9DE0BD053B18F730 , NATIVE_A3ADF364ADCE1B29 , RUST_A3ADF364ADCE1B29 , REFERENCE_A3ADF364ADCE1B29 , NATIVE_A8E57012E8578DB5 , RUST_A8E57012E8578DB5 , REFERENCE_A8E57012E8578DB5 , NATIVE_C1EF49C7A6C349B3 , RUST_C1EF49C7A6C349B3 , REFERENCE_C1EF49C7A6C349B3 , RUST_CA26220A000E4060 , REFERENCE_CA26220A000E4060 , RUST_E4B73A332A16D4E3 , REFERENCE_E4B73A332A16D4E3 , NATIVE_22B417FC423B2526 , RUST_22B417FC423B2526 , REFERENCE_22B417FC423B2526 , NATIVE_D85A26691C868067 , RUST_D85A26691C868067 , REFERENCE_D85A26691C868067 , NATIVE_559FA547924BD39B , RUST_559FA547924BD39B , REFERENCE_559FA547924BD39B , NATIVE_035AE70F38942752 , RUST_035AE70F38942752 , REFERENCE_035AE70F38942752 , NATIVE_6EA8C0D13BBF8269 , RUST_6EA8C0D13BBF8269 , REFERENCE_6EA8C0D13BBF8269 , NATIVE_B5800490CD147846 , RUST_B5800490CD147846 , REFERENCE_B5800490CD147846 , NATIVE_CEECE79E407F0935 , RUST_CEECE79E407F0935 , REFERENCE_CEECE79E407F0935 , NATIVE_FB362BC0B41450CD , RUST_FB362BC0B41450CD , REFERENCE_FB362BC0B41450CD , NATIVE_17C09B684843DE91 , RUST_17C09B684843DE91 , REFERENCE_17C09B684843DE91 , NATIVE_7B6F101A11D6E2F8 , RUST_7B6F101A11D6E2F8 , REFERENCE_7B6F101A11D6E2F8 , NATIVE_A3877CEBD5D8D935 , RUST_A3877CEBD5D8D935 , REFERENCE_A3877CEBD5D8D935 , NATIVE_02D4FFEF092410D4 , RUST_02D4FFEF092410D4 , REFERENCE_02D4FFEF092410D4 , NATIVE_04387306272D4390 , RUST_04387306272D4390 , REFERENCE_04387306272D4390 , NATIVE_0E39F83066B788BE , RUST_0E39F83066B788BE , REFERENCE_0E39F83066B788BE , NATIVE_2A5FA156A0E3273E , RUST_2A5FA156A0E3273E , REFERENCE_2A5FA156A0E3273E , NATIVE_557B6E4F12A90E0B , RUST_557B6E4F12A90E0B , REFERENCE_557B6E4F12A90E0B , NATIVE_5A9E73D955B605FE , RUST_5A9E73D955B605FE , REFERENCE_5A9E73D955B605FE] , } , } ,);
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
