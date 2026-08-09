//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_alternation_ascii_000";
regexity::regex!(
    Native0,
    "((\\u001B\\[39m|\\u001B\\[22m|\\u001B\\[0m)+)",
    dialect = JavaScript
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "((\\u001B\\[39m|\\u001B\\[22m|\\u001B\\[0m)+)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "([\\\\`]|\\$\\{)", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "([\\\\`]|\\$\\{)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(msie|trident)", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(msie|trident)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(\\r\\n|\\r)", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(\\r\\n|\\r)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(\\r\\n|\\n|\\r)", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(\\r\\n|\\n|\\r)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(major|minor|patch)", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(major|minor|patch)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "(contents|inline|table)", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(contents|inline|table)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(:\\+|\\+|:-|-)", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(:\\+|\\+|:-|-)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(\\+|~|>|\\|\\|)", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(\\+|~|>|\\|\\|)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "(\\/|\\\\)(test-api|test-reporter-api|electron-api|mobile-api)(\\/|\\\\)",
    dialect = JavaScript
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "(\\/|\\\\)(test-api|test-reporter-api|electron-api|mobile-api)(\\/|\\\\)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "(const[ \\r\\n]+RAW_RUNTIME_STATE[ \\r\\n]*=[ \\r\\n]*|hydrateRuntimeState\\(JSON\\.parse\\()'",
    dialect = JavaScript
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "(const[ \\r\\n]+RAW_RUNTIME_STATE[ \\r\\n]*=[ \\r\\n]*|hydrateRuntimeState\\(JSON\\.parse\\()'",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "(os|cpu|libc)=([a-z0-9_-]+)",
    dialect = JavaScript
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "(os|cpu|libc)=([a-z0-9_-]+)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "(b|i|u|)(vec|mat)([2-4])", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "(b|i|u|)(vec|mat)([2-4])", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "[/\\\\]packages[/\\\\](playwright|playwright-core|utils|isomorphic|injected)[/\\\\]",
    dialect = JavaScript
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "[/\\\\]packages[/\\\\](playwright|playwright-core|utils|isomorphic|injected)[/\\\\]",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "['\"]tailwindcss\\/nesting['\"]: ?(\\{\\}|['\"]postcss-nesting['\"])",
    dialect = JavaScript
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "['\"]tailwindcss\\/nesting['\"]: ?(\\{\\}|['\"]postcss-nesting['\"])",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "[ \\t]*(?:>|\\\\>|&gt;|&GT;|&#0*62;|&#[xX]0*3[eE];)[ \\t]*",
    dialect = JavaScript
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "[ \\t]*(?:>|\\\\>|&gt;|&GT;|&#0*62;|&#[xX]0*3[eE];)[ \\t]*",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, " > (eval|Function)", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, " > (eval|Function)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "\\/(\\$\\$virtual|__virtual__)\\/",
    dialect = JavaScript
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\/(\\$\\$virtual|__virtual__)\\/", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "-(expected|actual|diff)", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "-(expected|actual|diff)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "'(deep|slotted|global)' is not recognized as a valid pseudo-",
    dialect = JavaScript
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "'(deep|slotted|global)' is not recognized as a valid pseudo-",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "\\[(name|id|chunkhash|contenthash|fullhash|hash)",
    dialect = JavaScript
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "\\[(name|id|chunkhash|contenthash|fullhash|hash)",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "%(2F|3A|24|26|2B|2C|3B|3D)", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "%(2F|3A|24|26|2B|2C|3B|3D)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "filter\\(,?(has=|hasnot=|sethas\\(|sethasnot\\()",
    dialect = JavaScript
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "filter\\(,?(has=|hasnot=|sethas\\(|sethasnot\\()",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "#(?:[a-f0-9]{8}|[a-f0-9]{6}|[a-f0-9]{4}|[a-f0-9]{3})",
    dialect = JavaScript
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "#(?:[a-f0-9]{8}|[a-f0-9]{6}|[a-f0-9]{4}|[a-f0-9]{3})",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "@(?:license|preserve)", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "@(?:license|preserve)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "\\.(?:js|ts)", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\.(?:js|ts)", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "&(?:#x22|quot);", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "&(?:#x22|quot);", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "\\[(?:index|request)\\]", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\[(?:index|request)\\]", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "&(?:#x27|apos);", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "&(?:#x27|apos);", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "Unknown file extension \"\\.(?:jsx|vue|svelte|astro|css)\" for ",
    dialect = JavaScript
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "Unknown file extension \"\\.(?:jsx|vue|svelte|astro|css)\" for ",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "&(?:amp|lt|gt|quot|#39);", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "&(?:amp|lt|gt|quot|#39);", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "(?:Class|Function)Declaration",
    dialect = JavaScript
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "(?:Class|Function)Declaration", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 598usize,
        id: "a274543204149316",
        pattern: "((\\u001B\\[39m|\\u001B\\[22m|\\u001B\\[0m)+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/stats/DefaultStatsPrinterPlugin.js",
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
        index: 2407usize,
        id: "be1ec9fe88480343",
        pattern: "([\\\\`]|\\$\\{)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-js/print/template-literal.js",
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
        index: 3149usize,
        id: "c103d59bf3397484",
        pattern: "(msie|trident)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/helpers/isURLSameOrigin.js",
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
        index: 2819usize,
        id: "da7b848c08c7e49e",
        pattern: "(\\r\\n|\\r)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/build-plugins/generate-license-file.ts",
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
        index: 2816usize,
        id: "27e559bfa55b5f62",
        pattern: "(\\r\\n|\\n|\\r)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-watcher/src/lib/formatTestNameByPattern.ts",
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
        index: 3144usize,
        id: "33d8a4a6888018ce",
        pattern: "(major|minor|patch)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/__utils__/get-release-text/src/main.ts",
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
        index: 3033usize,
        id: "84c51230fddd0171",
        pattern: "(contents|inline|table)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/transition/index.js",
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
        index: 762usize,
        id: "52cba3c7cac33baa",
        pattern: "(:\\+|\\+|:-|-)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/DotenvPlugin.js",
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
        index: 2610usize,
        id: "b81ef4f6998be435",
        pattern: "(\\+|~|>|\\|\\|)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/1-parse/read/style.js",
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
        index: 2640usize,
        id: "b5e097e0468fbc44",
        pattern: "(\\/|\\\\)(test-api|test-reporter-api|electron-api|mobile-api)(\\/|\\\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/doclint/cli.js",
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
        index: 3029usize,
        id: "b195b93d47c64084",
        pattern: "(const[ \\r\\n]+RAW_RUNTIME_STATE[ \\r\\n]*=[ \\r\\n]*|hydrateRuntimeState\\(JSON\\.parse\\()'",
        engine: "Rust regress",
        url: "https://github.com/yarnpkg/pnp-rs/blob/7296f196369a2799fe12124f1c2080e335908b0c/src/lib.rs#L116",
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
        index: 3162usize,
        id: "bec4e0870052d2a3",
        pattern: "(os|cpu|libc)=([a-z0-9_-]+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-core/sources/structUtils.ts",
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
        index: 3017usize,
        id: "dfe718e1af5c8a3f",
        pattern: "(b|i|u|)(vec|mat)([2-4])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/nodes/core/NodeBuilder.js",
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
        index: 5478usize,
        id: "0335193dc8fd0b8c",
        pattern: "[/\\\\]packages[/\\\\](playwright|playwright-core|utils|isomorphic|injected)[/\\\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/utils/stackTrace.ts",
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
        index: 5383usize,
        id: "0805a51d584c33b5",
        pattern: "['\"]tailwindcss\\/nesting['\"]: ?(\\{\\}|['\"]postcss-nesting['\"])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-upgrade/src/codemods/config/migrate-postcss.ts",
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
        index: 5307usize,
        id: "20f143d56bef2cf8",
        pattern: "[ \\t]*(?:>|\\\\>|&gt;|&GT;|&#0*62;|&#[xX]0*3[eE];)[ \\t]*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-markdown/utilities/get-blockquote-raw-text.js",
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
        index: 140usize,
        id: "ee57e752b8cc185a",
        pattern: " > (eval|Function)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/parcel-bundler/parcel/blob/59484858a1a0bcbb71f74088956bb437a2db6505/packages/utils/error-overlay/src/utils/parser.js",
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
        index: 6804usize,
        id: "530cc055a0ed9256",
        pattern: "\\/(\\$\\$virtual|__virtual__)\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/.yarn/sdks/typescript/lib/tsserver.js",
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
        index: 3307usize,
        id: "a8a015c7e969ec68",
        pattern: "-(expected|actual|diff)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/html-reporter/src/testFileView.tsx",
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
        index: 473usize,
        id: "7d815c45484b34d1",
        pattern: "'(deep|slotted|global)' is not recognized as a valid pseudo-",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-node/src/optimize.ts",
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
        index: 7368usize,
        id: "c4d908ce03ace46a",
        pattern: "\\[(name|id|chunkhash|contenthash|fullhash|hash)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/config/defaults.js",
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
        index: 348usize,
        id: "c0991147a1d1ce4c",
        pattern: "%(2F|3A|24|26|2B|2C|3B|3D)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/hmr/lazyCompilationBackend.js",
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
        index: 13280usize,
        id: "ab656329343edd95",
        pattern: "filter\\(,?(has=|hasnot=|sethas\\(|sethasnot\\()",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 315usize,
        id: "546204059660b213",
        pattern: "#(?:[a-f0-9]{8}|[a-f0-9]{6}|[a-f0-9]{4}|[a-f0-9]{3})",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/tailwindcss/src/canonicalize-candidates.ts",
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
        index: 4525usize,
        id: "0632467719ed6484",
        pattern: "@(?:license|preserve)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 6610usize,
        id: "a874d12ceedfa923",
        pattern: "\\.(?:js|ts)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/errors/errors-data.ts",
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
        index: 430usize,
        id: "419e321c2480b4d2",
        pattern: "&(?:#x22|quot);",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/content/runtime.ts",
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
        index: 7330usize,
        id: "8c282a69e7118f56",
        pattern: "\\[(?:index|request)\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/ContextModule.js",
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
        index: 431usize,
        id: "b116250f8646769d",
        pattern: "&(?:#x27|apos);",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/content/runtime.ts",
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
        index: 5216usize,
        id: "5503bae51dde879b",
        pattern: "Unknown file extension \"\\.(?:jsx|vue|svelte|astro|css)\" for ",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/errors/dev/utils.ts",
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
        index: 433usize,
        id: "886b2d4fa57d5c3d",
        pattern: "&(?:amp|lt|gt|quot|#39);",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lodash.js",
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
        index: 903usize,
        id: "344effdf00ff7997",
        pattern: "(?:Class|Function)Declaration",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/semi.js",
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
    fn setup_rust_a274543204149316(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A274543204149316,
        GROUP_NAME,
        "count_rust_u001b_39m_u001b_22m_a274543204149316"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a274543204149316)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a274543204149316)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a274543204149316)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a274543204149316)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a274543204149316)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a274543204149316)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a274543204149316)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a274543204149316)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a274543204149316)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a274543204149316)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a274543204149316)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a274543204149316)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a274543204149316)]
    fn rust_a274543204149316(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a274543204149316"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a274543204149316(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A274543204149316,
        GROUP_NAME,
        "count_rust_u001b_39m_u001b_22m_a274543204149316"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a274543204149316)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a274543204149316)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a274543204149316)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a274543204149316)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a274543204149316)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a274543204149316)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a274543204149316)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a274543204149316)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a274543204149316)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a274543204149316)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a274543204149316)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a274543204149316)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a274543204149316)]
    fn reference_a274543204149316(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a274543204149316"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_be1ec9fe88480343(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BE1EC9FE88480343,
        GROUP_NAME,
        "count_rust_pattern_be1ec9fe88480343"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_be1ec9fe88480343)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_be1ec9fe88480343)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_be1ec9fe88480343)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_be1ec9fe88480343)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_be1ec9fe88480343)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_be1ec9fe88480343)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_be1ec9fe88480343)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_be1ec9fe88480343)]
    #[bench::space_run(args = (8usize), setup = setup_rust_be1ec9fe88480343)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_be1ec9fe88480343)]
    #[bench::alternating(args = (10usize), setup = setup_rust_be1ec9fe88480343)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_be1ec9fe88480343)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_be1ec9fe88480343)]
    fn rust_be1ec9fe88480343(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_be1ec9fe88480343"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be1ec9fe88480343(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE1EC9FE88480343,
        GROUP_NAME,
        "count_rust_pattern_be1ec9fe88480343"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be1ec9fe88480343)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be1ec9fe88480343)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be1ec9fe88480343)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be1ec9fe88480343)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be1ec9fe88480343)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be1ec9fe88480343)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be1ec9fe88480343)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be1ec9fe88480343)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be1ec9fe88480343)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be1ec9fe88480343)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be1ec9fe88480343)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be1ec9fe88480343)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be1ec9fe88480343)]
    fn reference_be1ec9fe88480343(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be1ec9fe88480343"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c103d59bf3397484(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C103D59BF3397484,
        GROUP_NAME,
        "count_rust_msie_trident_c103d59bf3397484"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c103d59bf3397484)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c103d59bf3397484)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c103d59bf3397484)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c103d59bf3397484)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c103d59bf3397484)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c103d59bf3397484)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c103d59bf3397484)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c103d59bf3397484)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c103d59bf3397484)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c103d59bf3397484)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c103d59bf3397484)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c103d59bf3397484)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c103d59bf3397484)]
    fn rust_c103d59bf3397484(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c103d59bf3397484"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c103d59bf3397484(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C103D59BF3397484,
        GROUP_NAME,
        "count_rust_msie_trident_c103d59bf3397484"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c103d59bf3397484)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c103d59bf3397484)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c103d59bf3397484)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c103d59bf3397484)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c103d59bf3397484)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c103d59bf3397484)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c103d59bf3397484)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c103d59bf3397484)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c103d59bf3397484)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c103d59bf3397484)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c103d59bf3397484)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c103d59bf3397484)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c103d59bf3397484)]
    fn reference_c103d59bf3397484(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c103d59bf3397484"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_da7b848c08c7e49e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DA7B848C08C7E49E, GROUP_NAME, "count_rust_r_n_r_da7b848c08c7e49e")]
    #[bench::empty(args = (0usize), setup = setup_rust_da7b848c08c7e49e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_da7b848c08c7e49e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_da7b848c08c7e49e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_da7b848c08c7e49e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_da7b848c08c7e49e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_da7b848c08c7e49e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_da7b848c08c7e49e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_da7b848c08c7e49e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_da7b848c08c7e49e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_da7b848c08c7e49e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_da7b848c08c7e49e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_da7b848c08c7e49e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_da7b848c08c7e49e)]
    fn rust_da7b848c08c7e49e(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_da7b848c08c7e49e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_da7b848c08c7e49e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DA7B848C08C7E49E,
        GROUP_NAME,
        "count_rust_r_n_r_da7b848c08c7e49e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_da7b848c08c7e49e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_da7b848c08c7e49e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_da7b848c08c7e49e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_da7b848c08c7e49e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_da7b848c08c7e49e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_da7b848c08c7e49e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_da7b848c08c7e49e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_da7b848c08c7e49e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_da7b848c08c7e49e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_da7b848c08c7e49e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_da7b848c08c7e49e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_da7b848c08c7e49e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_da7b848c08c7e49e)]
    fn reference_da7b848c08c7e49e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_da7b848c08c7e49e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_27e559bfa55b5f62(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_27E559BFA55B5F62,
        GROUP_NAME,
        "count_rust_r_n_n_r_27e559bfa55b5f62"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_27e559bfa55b5f62)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_27e559bfa55b5f62)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_27e559bfa55b5f62)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_27e559bfa55b5f62)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_27e559bfa55b5f62)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_27e559bfa55b5f62)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_27e559bfa55b5f62)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_27e559bfa55b5f62)]
    #[bench::space_run(args = (8usize), setup = setup_rust_27e559bfa55b5f62)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_27e559bfa55b5f62)]
    #[bench::alternating(args = (10usize), setup = setup_rust_27e559bfa55b5f62)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_27e559bfa55b5f62)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_27e559bfa55b5f62)]
    fn rust_27e559bfa55b5f62(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_27e559bfa55b5f62"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_27e559bfa55b5f62(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_27E559BFA55B5F62,
        GROUP_NAME,
        "count_rust_r_n_n_r_27e559bfa55b5f62"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_27e559bfa55b5f62)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_27e559bfa55b5f62)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_27e559bfa55b5f62)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_27e559bfa55b5f62)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_27e559bfa55b5f62)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_27e559bfa55b5f62)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_27e559bfa55b5f62)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_27e559bfa55b5f62)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_27e559bfa55b5f62)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_27e559bfa55b5f62)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_27e559bfa55b5f62)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_27e559bfa55b5f62)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_27e559bfa55b5f62)]
    fn reference_27e559bfa55b5f62(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_27e559bfa55b5f62"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_33d8a4a6888018ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_33D8A4A6888018CE,
        GROUP_NAME,
        "count_rust_major_minor_patch_33d8a4a6888018ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_33d8a4a6888018ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_33d8a4a6888018ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_33d8a4a6888018ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_33d8a4a6888018ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_33d8a4a6888018ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_33d8a4a6888018ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_33d8a4a6888018ce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_33d8a4a6888018ce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_33d8a4a6888018ce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_33d8a4a6888018ce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_33d8a4a6888018ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_33d8a4a6888018ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_33d8a4a6888018ce)]
    fn rust_33d8a4a6888018ce(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_33d8a4a6888018ce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_33d8a4a6888018ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_33D8A4A6888018CE,
        GROUP_NAME,
        "count_rust_major_minor_patch_33d8a4a6888018ce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_33d8a4a6888018ce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_33d8a4a6888018ce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_33d8a4a6888018ce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_33d8a4a6888018ce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_33d8a4a6888018ce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_33d8a4a6888018ce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_33d8a4a6888018ce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_33d8a4a6888018ce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_33d8a4a6888018ce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_33d8a4a6888018ce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_33d8a4a6888018ce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_33d8a4a6888018ce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_33d8a4a6888018ce)]
    fn reference_33d8a4a6888018ce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_33d8a4a6888018ce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_84c51230fddd0171(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_84C51230FDDD0171,
        GROUP_NAME,
        "count_rust_contents_inline_table_84c51230fddd0171"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_84c51230fddd0171)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_84c51230fddd0171)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_84c51230fddd0171)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_84c51230fddd0171)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_84c51230fddd0171)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_84c51230fddd0171)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_84c51230fddd0171)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_84c51230fddd0171)]
    #[bench::space_run(args = (8usize), setup = setup_rust_84c51230fddd0171)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_84c51230fddd0171)]
    #[bench::alternating(args = (10usize), setup = setup_rust_84c51230fddd0171)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_84c51230fddd0171)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_84c51230fddd0171)]
    fn rust_84c51230fddd0171(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_84c51230fddd0171"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_84c51230fddd0171(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_84C51230FDDD0171,
        GROUP_NAME,
        "count_rust_contents_inline_table_84c51230fddd0171"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_84c51230fddd0171)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_84c51230fddd0171)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_84c51230fddd0171)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_84c51230fddd0171)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_84c51230fddd0171)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_84c51230fddd0171)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_84c51230fddd0171)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_84c51230fddd0171)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_84c51230fddd0171)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_84c51230fddd0171)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_84c51230fddd0171)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_84c51230fddd0171)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_84c51230fddd0171)]
    fn reference_84c51230fddd0171(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_84c51230fddd0171"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_52cba3c7cac33baa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_52CBA3C7CAC33BAA,
        GROUP_NAME,
        "count_rust_pattern_52cba3c7cac33baa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_52cba3c7cac33baa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_52cba3c7cac33baa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_52cba3c7cac33baa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_52cba3c7cac33baa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_52cba3c7cac33baa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_52cba3c7cac33baa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_52cba3c7cac33baa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_52cba3c7cac33baa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_52cba3c7cac33baa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_52cba3c7cac33baa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_52cba3c7cac33baa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_52cba3c7cac33baa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_52cba3c7cac33baa)]
    fn rust_52cba3c7cac33baa(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_52cba3c7cac33baa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_52cba3c7cac33baa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_52CBA3C7CAC33BAA,
        GROUP_NAME,
        "count_rust_pattern_52cba3c7cac33baa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_52cba3c7cac33baa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_52cba3c7cac33baa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_52cba3c7cac33baa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_52cba3c7cac33baa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_52cba3c7cac33baa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_52cba3c7cac33baa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_52cba3c7cac33baa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_52cba3c7cac33baa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_52cba3c7cac33baa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_52cba3c7cac33baa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_52cba3c7cac33baa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_52cba3c7cac33baa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_52cba3c7cac33baa)]
    fn reference_52cba3c7cac33baa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_52cba3c7cac33baa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b81ef4f6998be435(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B81EF4F6998BE435,
        GROUP_NAME,
        "count_rust_pattern_b81ef4f6998be435"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b81ef4f6998be435)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b81ef4f6998be435)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b81ef4f6998be435)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b81ef4f6998be435)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b81ef4f6998be435)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b81ef4f6998be435)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b81ef4f6998be435)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b81ef4f6998be435)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b81ef4f6998be435)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b81ef4f6998be435)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b81ef4f6998be435)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b81ef4f6998be435)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b81ef4f6998be435)]
    fn rust_b81ef4f6998be435(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b81ef4f6998be435"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b81ef4f6998be435(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B81EF4F6998BE435,
        GROUP_NAME,
        "count_rust_pattern_b81ef4f6998be435"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b81ef4f6998be435)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b81ef4f6998be435)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b81ef4f6998be435)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b81ef4f6998be435)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b81ef4f6998be435)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b81ef4f6998be435)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b81ef4f6998be435)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b81ef4f6998be435)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b81ef4f6998be435)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b81ef4f6998be435)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b81ef4f6998be435)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b81ef4f6998be435)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b81ef4f6998be435)]
    fn reference_b81ef4f6998be435(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b81ef4f6998be435"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b5e097e0468fbc44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B5E097E0468FBC44,
        GROUP_NAME,
        "count_rust_test_api_test_reporter_b5e097e0468fbc44"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b5e097e0468fbc44)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b5e097e0468fbc44)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b5e097e0468fbc44)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b5e097e0468fbc44)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b5e097e0468fbc44)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b5e097e0468fbc44)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b5e097e0468fbc44)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b5e097e0468fbc44)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b5e097e0468fbc44)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b5e097e0468fbc44)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b5e097e0468fbc44)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b5e097e0468fbc44)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b5e097e0468fbc44)]
    fn rust_b5e097e0468fbc44(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b5e097e0468fbc44"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b5e097e0468fbc44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B5E097E0468FBC44,
        GROUP_NAME,
        "count_rust_test_api_test_reporter_b5e097e0468fbc44"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b5e097e0468fbc44)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b5e097e0468fbc44)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b5e097e0468fbc44)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b5e097e0468fbc44)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b5e097e0468fbc44)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b5e097e0468fbc44)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b5e097e0468fbc44)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b5e097e0468fbc44)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b5e097e0468fbc44)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b5e097e0468fbc44)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b5e097e0468fbc44)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b5e097e0468fbc44)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b5e097e0468fbc44)]
    fn reference_b5e097e0468fbc44(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b5e097e0468fbc44"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b195b93d47c64084(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B195B93D47C64084,
        GROUP_NAME,
        "count_rust_const_r_n_raw_b195b93d47c64084"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b195b93d47c64084)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b195b93d47c64084)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b195b93d47c64084)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b195b93d47c64084)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b195b93d47c64084)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b195b93d47c64084)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b195b93d47c64084)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b195b93d47c64084)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b195b93d47c64084)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b195b93d47c64084)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b195b93d47c64084)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b195b93d47c64084)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b195b93d47c64084)]
    fn rust_b195b93d47c64084(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b195b93d47c64084"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b195b93d47c64084(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B195B93D47C64084,
        GROUP_NAME,
        "count_rust_const_r_n_raw_b195b93d47c64084"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b195b93d47c64084)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b195b93d47c64084)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b195b93d47c64084)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b195b93d47c64084)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b195b93d47c64084)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b195b93d47c64084)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b195b93d47c64084)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b195b93d47c64084)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b195b93d47c64084)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b195b93d47c64084)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b195b93d47c64084)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b195b93d47c64084)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b195b93d47c64084)]
    fn reference_b195b93d47c64084(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b195b93d47c64084"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bec4e0870052d2a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BEC4E0870052D2A3,
        GROUP_NAME,
        "count_rust_os_cpu_libc_a_bec4e0870052d2a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bec4e0870052d2a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bec4e0870052d2a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bec4e0870052d2a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bec4e0870052d2a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bec4e0870052d2a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bec4e0870052d2a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bec4e0870052d2a3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bec4e0870052d2a3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bec4e0870052d2a3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bec4e0870052d2a3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bec4e0870052d2a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bec4e0870052d2a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bec4e0870052d2a3)]
    fn rust_bec4e0870052d2a3(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bec4e0870052d2a3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bec4e0870052d2a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BEC4E0870052D2A3,
        GROUP_NAME,
        "count_rust_os_cpu_libc_a_bec4e0870052d2a3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bec4e0870052d2a3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bec4e0870052d2a3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bec4e0870052d2a3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bec4e0870052d2a3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bec4e0870052d2a3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bec4e0870052d2a3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bec4e0870052d2a3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bec4e0870052d2a3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bec4e0870052d2a3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bec4e0870052d2a3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bec4e0870052d2a3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bec4e0870052d2a3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bec4e0870052d2a3)]
    fn reference_bec4e0870052d2a3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bec4e0870052d2a3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dfe718e1af5c8a3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DFE718E1AF5C8A3F,
        GROUP_NAME,
        "count_rust_b_i_u_vec_dfe718e1af5c8a3f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dfe718e1af5c8a3f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dfe718e1af5c8a3f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dfe718e1af5c8a3f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dfe718e1af5c8a3f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dfe718e1af5c8a3f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dfe718e1af5c8a3f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dfe718e1af5c8a3f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dfe718e1af5c8a3f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dfe718e1af5c8a3f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dfe718e1af5c8a3f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dfe718e1af5c8a3f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dfe718e1af5c8a3f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dfe718e1af5c8a3f)]
    fn rust_dfe718e1af5c8a3f(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dfe718e1af5c8a3f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dfe718e1af5c8a3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DFE718E1AF5C8A3F,
        GROUP_NAME,
        "count_rust_b_i_u_vec_dfe718e1af5c8a3f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dfe718e1af5c8a3f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dfe718e1af5c8a3f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dfe718e1af5c8a3f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dfe718e1af5c8a3f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dfe718e1af5c8a3f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dfe718e1af5c8a3f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dfe718e1af5c8a3f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dfe718e1af5c8a3f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dfe718e1af5c8a3f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dfe718e1af5c8a3f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dfe718e1af5c8a3f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dfe718e1af5c8a3f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dfe718e1af5c8a3f)]
    fn reference_dfe718e1af5c8a3f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dfe718e1af5c8a3f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0335193dc8fd0b8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0335193DC8FD0B8C,
        GROUP_NAME,
        "count_rust_packages_playwright_playwrig_0335193dc8fd0b8c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0335193dc8fd0b8c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0335193dc8fd0b8c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0335193dc8fd0b8c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0335193dc8fd0b8c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0335193dc8fd0b8c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0335193dc8fd0b8c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0335193dc8fd0b8c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0335193dc8fd0b8c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0335193dc8fd0b8c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0335193dc8fd0b8c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0335193dc8fd0b8c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0335193dc8fd0b8c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0335193dc8fd0b8c)]
    fn rust_0335193dc8fd0b8c(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0335193dc8fd0b8c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0335193dc8fd0b8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0335193DC8FD0B8C,
        GROUP_NAME,
        "count_rust_packages_playwright_playwrig_0335193dc8fd0b8c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0335193dc8fd0b8c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0335193dc8fd0b8c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0335193dc8fd0b8c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0335193dc8fd0b8c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0335193dc8fd0b8c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0335193dc8fd0b8c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0335193dc8fd0b8c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0335193dc8fd0b8c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0335193dc8fd0b8c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0335193dc8fd0b8c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0335193dc8fd0b8c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0335193dc8fd0b8c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0335193dc8fd0b8c)]
    fn reference_0335193dc8fd0b8c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0335193dc8fd0b8c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0805a51d584c33b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0805A51D584C33B5,
        GROUP_NAME,
        "count_rust_tailwindcss_nesting_postcss_0805a51d584c33b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0805a51d584c33b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0805a51d584c33b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0805a51d584c33b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0805a51d584c33b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0805a51d584c33b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0805a51d584c33b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0805a51d584c33b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0805a51d584c33b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0805a51d584c33b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0805a51d584c33b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0805a51d584c33b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0805a51d584c33b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0805a51d584c33b5)]
    fn rust_0805a51d584c33b5(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0805a51d584c33b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0805a51d584c33b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0805A51D584C33B5,
        GROUP_NAME,
        "count_rust_tailwindcss_nesting_postcss_0805a51d584c33b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0805a51d584c33b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0805a51d584c33b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0805a51d584c33b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0805a51d584c33b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0805a51d584c33b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0805a51d584c33b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0805a51d584c33b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0805a51d584c33b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0805a51d584c33b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0805a51d584c33b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0805a51d584c33b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0805a51d584c33b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0805a51d584c33b5)]
    fn reference_0805a51d584c33b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0805a51d584c33b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_20f143d56bef2cf8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_20F143D56BEF2CF8,
        GROUP_NAME,
        "count_rust_t_gt_gt_0_20f143d56bef2cf8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_20f143d56bef2cf8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_20f143d56bef2cf8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_20f143d56bef2cf8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_20f143d56bef2cf8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_20f143d56bef2cf8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_20f143d56bef2cf8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_20f143d56bef2cf8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_20f143d56bef2cf8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_20f143d56bef2cf8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_20f143d56bef2cf8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_20f143d56bef2cf8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_20f143d56bef2cf8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_20f143d56bef2cf8)]
    fn rust_20f143d56bef2cf8(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_20f143d56bef2cf8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_20f143d56bef2cf8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_20F143D56BEF2CF8,
        GROUP_NAME,
        "count_rust_t_gt_gt_0_20f143d56bef2cf8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_20f143d56bef2cf8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_20f143d56bef2cf8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_20f143d56bef2cf8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_20f143d56bef2cf8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_20f143d56bef2cf8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_20f143d56bef2cf8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_20f143d56bef2cf8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_20f143d56bef2cf8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_20f143d56bef2cf8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_20f143d56bef2cf8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_20f143d56bef2cf8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_20f143d56bef2cf8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_20f143d56bef2cf8)]
    fn reference_20f143d56bef2cf8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_20f143d56bef2cf8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ee57e752b8cc185a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EE57E752B8CC185A,
        GROUP_NAME,
        "count_rust_eval_function_ee57e752b8cc185a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ee57e752b8cc185a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ee57e752b8cc185a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ee57e752b8cc185a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ee57e752b8cc185a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ee57e752b8cc185a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ee57e752b8cc185a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ee57e752b8cc185a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ee57e752b8cc185a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ee57e752b8cc185a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ee57e752b8cc185a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ee57e752b8cc185a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ee57e752b8cc185a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ee57e752b8cc185a)]
    fn rust_ee57e752b8cc185a(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ee57e752b8cc185a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ee57e752b8cc185a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EE57E752B8CC185A,
        GROUP_NAME,
        "count_rust_eval_function_ee57e752b8cc185a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ee57e752b8cc185a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ee57e752b8cc185a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ee57e752b8cc185a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ee57e752b8cc185a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ee57e752b8cc185a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ee57e752b8cc185a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ee57e752b8cc185a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ee57e752b8cc185a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ee57e752b8cc185a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ee57e752b8cc185a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ee57e752b8cc185a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ee57e752b8cc185a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ee57e752b8cc185a)]
    fn reference_ee57e752b8cc185a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ee57e752b8cc185a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_530cc055a0ed9256(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_530CC055A0ED9256,
        GROUP_NAME,
        "count_rust_virtual_virtual_530cc055a0ed9256"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_530cc055a0ed9256)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_530cc055a0ed9256)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_530cc055a0ed9256)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_530cc055a0ed9256)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_530cc055a0ed9256)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_530cc055a0ed9256)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_530cc055a0ed9256)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_530cc055a0ed9256)]
    #[bench::space_run(args = (8usize), setup = setup_rust_530cc055a0ed9256)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_530cc055a0ed9256)]
    #[bench::alternating(args = (10usize), setup = setup_rust_530cc055a0ed9256)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_530cc055a0ed9256)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_530cc055a0ed9256)]
    fn rust_530cc055a0ed9256(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_530cc055a0ed9256"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_530cc055a0ed9256(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_530CC055A0ED9256,
        GROUP_NAME,
        "count_rust_virtual_virtual_530cc055a0ed9256"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_530cc055a0ed9256)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_530cc055a0ed9256)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_530cc055a0ed9256)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_530cc055a0ed9256)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_530cc055a0ed9256)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_530cc055a0ed9256)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_530cc055a0ed9256)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_530cc055a0ed9256)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_530cc055a0ed9256)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_530cc055a0ed9256)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_530cc055a0ed9256)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_530cc055a0ed9256)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_530cc055a0ed9256)]
    fn reference_530cc055a0ed9256(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_530cc055a0ed9256"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a8a015c7e969ec68(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A8A015C7E969EC68,
        GROUP_NAME,
        "count_rust_expected_actual_diff_a8a015c7e969ec68"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a8a015c7e969ec68)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a8a015c7e969ec68)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a8a015c7e969ec68)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a8a015c7e969ec68)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a8a015c7e969ec68)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a8a015c7e969ec68)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a8a015c7e969ec68)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a8a015c7e969ec68)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a8a015c7e969ec68)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a8a015c7e969ec68)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a8a015c7e969ec68)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a8a015c7e969ec68)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a8a015c7e969ec68)]
    fn rust_a8a015c7e969ec68(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a8a015c7e969ec68"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a8a015c7e969ec68(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A8A015C7E969EC68,
        GROUP_NAME,
        "count_rust_expected_actual_diff_a8a015c7e969ec68"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a8a015c7e969ec68)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a8a015c7e969ec68)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a8a015c7e969ec68)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a8a015c7e969ec68)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a8a015c7e969ec68)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a8a015c7e969ec68)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a8a015c7e969ec68)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a8a015c7e969ec68)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a8a015c7e969ec68)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a8a015c7e969ec68)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a8a015c7e969ec68)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a8a015c7e969ec68)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a8a015c7e969ec68)]
    fn reference_a8a015c7e969ec68(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a8a015c7e969ec68"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7d815c45484b34d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7D815C45484B34D1,
        GROUP_NAME,
        "count_rust_deep_slotted_global_is_7d815c45484b34d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7d815c45484b34d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7d815c45484b34d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7d815c45484b34d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7d815c45484b34d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7d815c45484b34d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7d815c45484b34d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7d815c45484b34d1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7d815c45484b34d1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7d815c45484b34d1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7d815c45484b34d1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7d815c45484b34d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7d815c45484b34d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7d815c45484b34d1)]
    fn rust_7d815c45484b34d1(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7d815c45484b34d1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7d815c45484b34d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7D815C45484B34D1,
        GROUP_NAME,
        "count_rust_deep_slotted_global_is_7d815c45484b34d1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7d815c45484b34d1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7d815c45484b34d1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7d815c45484b34d1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7d815c45484b34d1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7d815c45484b34d1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7d815c45484b34d1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7d815c45484b34d1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7d815c45484b34d1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7d815c45484b34d1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7d815c45484b34d1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7d815c45484b34d1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7d815c45484b34d1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7d815c45484b34d1)]
    fn reference_7d815c45484b34d1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7d815c45484b34d1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c4d908ce03ace46a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C4D908CE03ACE46A,
        GROUP_NAME,
        "count_rust_name_id_chunkhash_contenthas_c4d908ce03ace46a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c4d908ce03ace46a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c4d908ce03ace46a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c4d908ce03ace46a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c4d908ce03ace46a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c4d908ce03ace46a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c4d908ce03ace46a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c4d908ce03ace46a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c4d908ce03ace46a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c4d908ce03ace46a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c4d908ce03ace46a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c4d908ce03ace46a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c4d908ce03ace46a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c4d908ce03ace46a)]
    fn rust_c4d908ce03ace46a(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c4d908ce03ace46a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c4d908ce03ace46a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C4D908CE03ACE46A,
        GROUP_NAME,
        "count_rust_name_id_chunkhash_contenthas_c4d908ce03ace46a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c4d908ce03ace46a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c4d908ce03ace46a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c4d908ce03ace46a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c4d908ce03ace46a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c4d908ce03ace46a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c4d908ce03ace46a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c4d908ce03ace46a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c4d908ce03ace46a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c4d908ce03ace46a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c4d908ce03ace46a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c4d908ce03ace46a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c4d908ce03ace46a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c4d908ce03ace46a)]
    fn reference_c4d908ce03ace46a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c4d908ce03ace46a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c0991147a1d1ce4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C0991147A1D1CE4C,
        GROUP_NAME,
        "count_rust_2f_3a_24_26_c0991147a1d1ce4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c0991147a1d1ce4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c0991147a1d1ce4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c0991147a1d1ce4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c0991147a1d1ce4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c0991147a1d1ce4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c0991147a1d1ce4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c0991147a1d1ce4c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c0991147a1d1ce4c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c0991147a1d1ce4c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c0991147a1d1ce4c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c0991147a1d1ce4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c0991147a1d1ce4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c0991147a1d1ce4c)]
    fn rust_c0991147a1d1ce4c(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c0991147a1d1ce4c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c0991147a1d1ce4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C0991147A1D1CE4C,
        GROUP_NAME,
        "count_rust_2f_3a_24_26_c0991147a1d1ce4c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c0991147a1d1ce4c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c0991147a1d1ce4c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c0991147a1d1ce4c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c0991147a1d1ce4c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c0991147a1d1ce4c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c0991147a1d1ce4c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c0991147a1d1ce4c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c0991147a1d1ce4c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c0991147a1d1ce4c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c0991147a1d1ce4c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c0991147a1d1ce4c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c0991147a1d1ce4c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c0991147a1d1ce4c)]
    fn reference_c0991147a1d1ce4c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c0991147a1d1ce4c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ab656329343edd95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AB656329343EDD95,
        GROUP_NAME,
        "count_rust_filter_has_hasnot_sethas_ab656329343edd95"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ab656329343edd95)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ab656329343edd95)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ab656329343edd95)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ab656329343edd95)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ab656329343edd95)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ab656329343edd95)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ab656329343edd95)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ab656329343edd95)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ab656329343edd95)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ab656329343edd95)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ab656329343edd95)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ab656329343edd95)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ab656329343edd95)]
    fn rust_ab656329343edd95(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ab656329343edd95"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ab656329343edd95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AB656329343EDD95,
        GROUP_NAME,
        "count_rust_filter_has_hasnot_sethas_ab656329343edd95"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ab656329343edd95)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ab656329343edd95)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ab656329343edd95)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ab656329343edd95)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ab656329343edd95)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ab656329343edd95)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ab656329343edd95)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ab656329343edd95)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ab656329343edd95)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ab656329343edd95)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ab656329343edd95)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ab656329343edd95)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ab656329343edd95)]
    fn reference_ab656329343edd95(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ab656329343edd95"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_546204059660b213(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_546204059660B213,
        GROUP_NAME,
        "count_rust_a_f0_9_8_546204059660b213"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_546204059660b213)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_546204059660b213)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_546204059660b213)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_546204059660b213)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_546204059660b213)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_546204059660b213)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_546204059660b213)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_546204059660b213)]
    #[bench::space_run(args = (8usize), setup = setup_rust_546204059660b213)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_546204059660b213)]
    #[bench::alternating(args = (10usize), setup = setup_rust_546204059660b213)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_546204059660b213)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_546204059660b213)]
    fn rust_546204059660b213(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_546204059660b213"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_546204059660b213(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_546204059660B213,
        GROUP_NAME,
        "count_rust_a_f0_9_8_546204059660b213"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_546204059660b213)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_546204059660b213)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_546204059660b213)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_546204059660b213)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_546204059660b213)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_546204059660b213)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_546204059660b213)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_546204059660b213)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_546204059660b213)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_546204059660b213)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_546204059660b213)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_546204059660b213)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_546204059660b213)]
    fn reference_546204059660b213(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_546204059660b213"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0632467719ed6484(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0632467719ED6484,
        GROUP_NAME,
        "count_rust_license_preserve_0632467719ed6484"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0632467719ed6484)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0632467719ed6484)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0632467719ed6484)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0632467719ed6484)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0632467719ed6484)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0632467719ed6484)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0632467719ed6484)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0632467719ed6484)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0632467719ed6484)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0632467719ed6484)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0632467719ed6484)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0632467719ed6484)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0632467719ed6484)]
    fn rust_0632467719ed6484(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0632467719ed6484"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0632467719ed6484(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0632467719ED6484,
        GROUP_NAME,
        "count_rust_license_preserve_0632467719ed6484"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0632467719ed6484)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0632467719ed6484)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0632467719ed6484)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0632467719ed6484)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0632467719ed6484)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0632467719ed6484)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0632467719ed6484)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0632467719ed6484)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0632467719ed6484)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0632467719ed6484)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0632467719ed6484)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0632467719ed6484)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0632467719ed6484)]
    fn reference_0632467719ed6484(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0632467719ed6484"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a874d12ceedfa923(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A874D12CEEDFA923, GROUP_NAME, "count_rust_js_ts_a874d12ceedfa923")]
    #[bench::empty(args = (0usize), setup = setup_rust_a874d12ceedfa923)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a874d12ceedfa923)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a874d12ceedfa923)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a874d12ceedfa923)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a874d12ceedfa923)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a874d12ceedfa923)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a874d12ceedfa923)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a874d12ceedfa923)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a874d12ceedfa923)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a874d12ceedfa923)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a874d12ceedfa923)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a874d12ceedfa923)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a874d12ceedfa923)]
    fn rust_a874d12ceedfa923(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a874d12ceedfa923"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a874d12ceedfa923(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A874D12CEEDFA923,
        GROUP_NAME,
        "count_rust_js_ts_a874d12ceedfa923"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a874d12ceedfa923)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a874d12ceedfa923)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a874d12ceedfa923)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a874d12ceedfa923)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a874d12ceedfa923)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a874d12ceedfa923)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a874d12ceedfa923)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a874d12ceedfa923)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a874d12ceedfa923)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a874d12ceedfa923)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a874d12ceedfa923)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a874d12ceedfa923)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a874d12ceedfa923)]
    fn reference_a874d12ceedfa923(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a874d12ceedfa923"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_419e321c2480b4d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_419E321C2480B4D2,
        GROUP_NAME,
        "count_rust_x22_quot_419e321c2480b4d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_419e321c2480b4d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_419e321c2480b4d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_419e321c2480b4d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_419e321c2480b4d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_419e321c2480b4d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_419e321c2480b4d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_419e321c2480b4d2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_419e321c2480b4d2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_419e321c2480b4d2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_419e321c2480b4d2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_419e321c2480b4d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_419e321c2480b4d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_419e321c2480b4d2)]
    fn rust_419e321c2480b4d2(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_419e321c2480b4d2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_419e321c2480b4d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_419E321C2480B4D2,
        GROUP_NAME,
        "count_rust_x22_quot_419e321c2480b4d2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_419e321c2480b4d2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_419e321c2480b4d2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_419e321c2480b4d2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_419e321c2480b4d2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_419e321c2480b4d2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_419e321c2480b4d2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_419e321c2480b4d2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_419e321c2480b4d2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_419e321c2480b4d2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_419e321c2480b4d2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_419e321c2480b4d2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_419e321c2480b4d2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_419e321c2480b4d2)]
    fn reference_419e321c2480b4d2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_419e321c2480b4d2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8c282a69e7118f56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8C282A69E7118F56,
        GROUP_NAME,
        "count_rust_index_request_8c282a69e7118f56"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8c282a69e7118f56)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8c282a69e7118f56)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8c282a69e7118f56)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8c282a69e7118f56)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8c282a69e7118f56)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8c282a69e7118f56)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8c282a69e7118f56)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8c282a69e7118f56)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8c282a69e7118f56)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8c282a69e7118f56)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8c282a69e7118f56)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8c282a69e7118f56)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8c282a69e7118f56)]
    fn rust_8c282a69e7118f56(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8c282a69e7118f56"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8c282a69e7118f56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8C282A69E7118F56,
        GROUP_NAME,
        "count_rust_index_request_8c282a69e7118f56"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8c282a69e7118f56)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8c282a69e7118f56)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8c282a69e7118f56)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8c282a69e7118f56)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8c282a69e7118f56)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8c282a69e7118f56)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8c282a69e7118f56)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8c282a69e7118f56)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8c282a69e7118f56)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8c282a69e7118f56)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8c282a69e7118f56)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8c282a69e7118f56)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8c282a69e7118f56)]
    fn reference_8c282a69e7118f56(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8c282a69e7118f56"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b116250f8646769d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B116250F8646769D,
        GROUP_NAME,
        "count_rust_x27_apos_b116250f8646769d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b116250f8646769d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b116250f8646769d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b116250f8646769d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b116250f8646769d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b116250f8646769d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b116250f8646769d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b116250f8646769d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b116250f8646769d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b116250f8646769d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b116250f8646769d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b116250f8646769d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b116250f8646769d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b116250f8646769d)]
    fn rust_b116250f8646769d(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b116250f8646769d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b116250f8646769d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B116250F8646769D,
        GROUP_NAME,
        "count_rust_x27_apos_b116250f8646769d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b116250f8646769d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b116250f8646769d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b116250f8646769d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b116250f8646769d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b116250f8646769d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b116250f8646769d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b116250f8646769d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b116250f8646769d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b116250f8646769d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b116250f8646769d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b116250f8646769d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b116250f8646769d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b116250f8646769d)]
    fn reference_b116250f8646769d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b116250f8646769d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5503bae51dde879b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5503BAE51DDE879B,
        GROUP_NAME,
        "count_rust_unknown_file_extension_jsx_5503bae51dde879b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5503bae51dde879b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5503bae51dde879b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5503bae51dde879b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5503bae51dde879b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5503bae51dde879b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5503bae51dde879b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5503bae51dde879b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5503bae51dde879b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5503bae51dde879b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5503bae51dde879b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5503bae51dde879b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5503bae51dde879b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5503bae51dde879b)]
    fn rust_5503bae51dde879b(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5503bae51dde879b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5503bae51dde879b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5503BAE51DDE879B,
        GROUP_NAME,
        "count_rust_unknown_file_extension_jsx_5503bae51dde879b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5503bae51dde879b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5503bae51dde879b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5503bae51dde879b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5503bae51dde879b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5503bae51dde879b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5503bae51dde879b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5503bae51dde879b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5503bae51dde879b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5503bae51dde879b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5503bae51dde879b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5503bae51dde879b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5503bae51dde879b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5503bae51dde879b)]
    fn reference_5503bae51dde879b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5503bae51dde879b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_886b2d4fa57d5c3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_886B2D4FA57D5C3D,
        GROUP_NAME,
        "count_rust_amp_lt_gt_quot_886b2d4fa57d5c3d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_886b2d4fa57d5c3d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_886b2d4fa57d5c3d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_886b2d4fa57d5c3d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_886b2d4fa57d5c3d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_886b2d4fa57d5c3d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_886b2d4fa57d5c3d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_886b2d4fa57d5c3d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_886b2d4fa57d5c3d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_886b2d4fa57d5c3d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_886b2d4fa57d5c3d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_886b2d4fa57d5c3d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_886b2d4fa57d5c3d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_886b2d4fa57d5c3d)]
    fn rust_886b2d4fa57d5c3d(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_886b2d4fa57d5c3d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_886b2d4fa57d5c3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_886B2D4FA57D5C3D,
        GROUP_NAME,
        "count_rust_amp_lt_gt_quot_886b2d4fa57d5c3d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_886b2d4fa57d5c3d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_886b2d4fa57d5c3d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_886b2d4fa57d5c3d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_886b2d4fa57d5c3d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_886b2d4fa57d5c3d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_886b2d4fa57d5c3d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_886b2d4fa57d5c3d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_886b2d4fa57d5c3d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_886b2d4fa57d5c3d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_886b2d4fa57d5c3d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_886b2d4fa57d5c3d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_886b2d4fa57d5c3d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_886b2d4fa57d5c3d)]
    fn reference_886b2d4fa57d5c3d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_886b2d4fa57d5c3d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_344effdf00ff7997(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_344EFFDF00FF7997,
        GROUP_NAME,
        "count_rust_class_function_declaration_344effdf00ff7997"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_344effdf00ff7997)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_344effdf00ff7997)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_344effdf00ff7997)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_344effdf00ff7997)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_344effdf00ff7997)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_344effdf00ff7997)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_344effdf00ff7997)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_344effdf00ff7997)]
    #[bench::space_run(args = (8usize), setup = setup_rust_344effdf00ff7997)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_344effdf00ff7997)]
    #[bench::alternating(args = (10usize), setup = setup_rust_344effdf00ff7997)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_344effdf00ff7997)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_344effdf00ff7997)]
    fn rust_344effdf00ff7997(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_344effdf00ff7997"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_344effdf00ff7997(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_344EFFDF00FF7997,
        GROUP_NAME,
        "count_rust_class_function_declaration_344effdf00ff7997"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_344effdf00ff7997)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_344effdf00ff7997)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_344effdf00ff7997)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_344effdf00ff7997)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_344effdf00ff7997)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_344effdf00ff7997)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_344effdf00ff7997)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_344effdf00ff7997)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_344effdf00ff7997)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_344effdf00ff7997)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_344effdf00ff7997)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_344effdf00ff7997)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_344effdf00ff7997)]
    fn reference_344effdf00ff7997(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_344effdf00ff7997"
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
                criterion::BenchmarkId::new(RUST_A274543204149316.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a274543204149316(regime);
                    bencher.iter(|| rust_a274543204149316(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A274543204149316.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a274543204149316(regime);
                    bencher.iter(|| reference_a274543204149316(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BE1EC9FE88480343.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_be1ec9fe88480343(regime);
                    bencher.iter(|| rust_be1ec9fe88480343(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE1EC9FE88480343.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be1ec9fe88480343(regime);
                    bencher.iter(|| reference_be1ec9fe88480343(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C103D59BF3397484.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c103d59bf3397484(regime);
                    bencher.iter(|| rust_c103d59bf3397484(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C103D59BF3397484.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c103d59bf3397484(regime);
                    bencher.iter(|| reference_c103d59bf3397484(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DA7B848C08C7E49E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_da7b848c08c7e49e(regime);
                    bencher.iter(|| rust_da7b848c08c7e49e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DA7B848C08C7E49E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_da7b848c08c7e49e(regime);
                    bencher.iter(|| reference_da7b848c08c7e49e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_27E559BFA55B5F62.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_27e559bfa55b5f62(regime);
                    bencher.iter(|| rust_27e559bfa55b5f62(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_27E559BFA55B5F62.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_27e559bfa55b5f62(regime);
                    bencher.iter(|| reference_27e559bfa55b5f62(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_33D8A4A6888018CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_33d8a4a6888018ce(regime);
                    bencher.iter(|| rust_33d8a4a6888018ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_33D8A4A6888018CE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_33d8a4a6888018ce(regime);
                    bencher.iter(|| reference_33d8a4a6888018ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_84C51230FDDD0171.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_84c51230fddd0171(regime);
                    bencher.iter(|| rust_84c51230fddd0171(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_84C51230FDDD0171.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_84c51230fddd0171(regime);
                    bencher.iter(|| reference_84c51230fddd0171(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_52CBA3C7CAC33BAA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_52cba3c7cac33baa(regime);
                    bencher.iter(|| rust_52cba3c7cac33baa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_52CBA3C7CAC33BAA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_52cba3c7cac33baa(regime);
                    bencher.iter(|| reference_52cba3c7cac33baa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B81EF4F6998BE435.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b81ef4f6998be435(regime);
                    bencher.iter(|| rust_b81ef4f6998be435(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B81EF4F6998BE435.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b81ef4f6998be435(regime);
                    bencher.iter(|| reference_b81ef4f6998be435(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B5E097E0468FBC44.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b5e097e0468fbc44(regime);
                    bencher.iter(|| rust_b5e097e0468fbc44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B5E097E0468FBC44.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b5e097e0468fbc44(regime);
                    bencher.iter(|| reference_b5e097e0468fbc44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B195B93D47C64084.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b195b93d47c64084(regime);
                    bencher.iter(|| rust_b195b93d47c64084(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B195B93D47C64084.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b195b93d47c64084(regime);
                    bencher.iter(|| reference_b195b93d47c64084(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BEC4E0870052D2A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bec4e0870052d2a3(regime);
                    bencher.iter(|| rust_bec4e0870052d2a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BEC4E0870052D2A3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bec4e0870052d2a3(regime);
                    bencher.iter(|| reference_bec4e0870052d2a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DFE718E1AF5C8A3F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dfe718e1af5c8a3f(regime);
                    bencher.iter(|| rust_dfe718e1af5c8a3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DFE718E1AF5C8A3F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dfe718e1af5c8a3f(regime);
                    bencher.iter(|| reference_dfe718e1af5c8a3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0335193DC8FD0B8C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0335193dc8fd0b8c(regime);
                    bencher.iter(|| rust_0335193dc8fd0b8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0335193DC8FD0B8C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0335193dc8fd0b8c(regime);
                    bencher.iter(|| reference_0335193dc8fd0b8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0805A51D584C33B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0805a51d584c33b5(regime);
                    bencher.iter(|| rust_0805a51d584c33b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0805A51D584C33B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0805a51d584c33b5(regime);
                    bencher.iter(|| reference_0805a51d584c33b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_20F143D56BEF2CF8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_20f143d56bef2cf8(regime);
                    bencher.iter(|| rust_20f143d56bef2cf8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_20F143D56BEF2CF8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_20f143d56bef2cf8(regime);
                    bencher.iter(|| reference_20f143d56bef2cf8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EE57E752B8CC185A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ee57e752b8cc185a(regime);
                    bencher.iter(|| rust_ee57e752b8cc185a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EE57E752B8CC185A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ee57e752b8cc185a(regime);
                    bencher.iter(|| reference_ee57e752b8cc185a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_530CC055A0ED9256.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_530cc055a0ed9256(regime);
                    bencher.iter(|| rust_530cc055a0ed9256(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_530CC055A0ED9256.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_530cc055a0ed9256(regime);
                    bencher.iter(|| reference_530cc055a0ed9256(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A8A015C7E969EC68.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a8a015c7e969ec68(regime);
                    bencher.iter(|| rust_a8a015c7e969ec68(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A8A015C7E969EC68.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a8a015c7e969ec68(regime);
                    bencher.iter(|| reference_a8a015c7e969ec68(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7D815C45484B34D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7d815c45484b34d1(regime);
                    bencher.iter(|| rust_7d815c45484b34d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7D815C45484B34D1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7d815c45484b34d1(regime);
                    bencher.iter(|| reference_7d815c45484b34d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C4D908CE03ACE46A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c4d908ce03ace46a(regime);
                    bencher.iter(|| rust_c4d908ce03ace46a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C4D908CE03ACE46A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c4d908ce03ace46a(regime);
                    bencher.iter(|| reference_c4d908ce03ace46a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C0991147A1D1CE4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c0991147a1d1ce4c(regime);
                    bencher.iter(|| rust_c0991147a1d1ce4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C0991147A1D1CE4C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c0991147a1d1ce4c(regime);
                    bencher.iter(|| reference_c0991147a1d1ce4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AB656329343EDD95.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ab656329343edd95(regime);
                    bencher.iter(|| rust_ab656329343edd95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AB656329343EDD95.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ab656329343edd95(regime);
                    bencher.iter(|| reference_ab656329343edd95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_546204059660B213.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_546204059660b213(regime);
                    bencher.iter(|| rust_546204059660b213(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_546204059660B213.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_546204059660b213(regime);
                    bencher.iter(|| reference_546204059660b213(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0632467719ED6484.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0632467719ed6484(regime);
                    bencher.iter(|| rust_0632467719ed6484(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0632467719ED6484.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0632467719ed6484(regime);
                    bencher.iter(|| reference_0632467719ed6484(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A874D12CEEDFA923.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a874d12ceedfa923(regime);
                    bencher.iter(|| rust_a874d12ceedfa923(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A874D12CEEDFA923.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a874d12ceedfa923(regime);
                    bencher.iter(|| reference_a874d12ceedfa923(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_419E321C2480B4D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_419e321c2480b4d2(regime);
                    bencher.iter(|| rust_419e321c2480b4d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_419E321C2480B4D2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_419e321c2480b4d2(regime);
                    bencher.iter(|| reference_419e321c2480b4d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8C282A69E7118F56.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8c282a69e7118f56(regime);
                    bencher.iter(|| rust_8c282a69e7118f56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8C282A69E7118F56.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8c282a69e7118f56(regime);
                    bencher.iter(|| reference_8c282a69e7118f56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B116250F8646769D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b116250f8646769d(regime);
                    bencher.iter(|| rust_b116250f8646769d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B116250F8646769D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b116250f8646769d(regime);
                    bencher.iter(|| reference_b116250f8646769d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5503BAE51DDE879B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5503bae51dde879b(regime);
                    bencher.iter(|| rust_5503bae51dde879b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5503BAE51DDE879B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5503bae51dde879b(regime);
                    bencher.iter(|| reference_5503bae51dde879b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_886B2D4FA57D5C3D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_886b2d4fa57d5c3d(regime);
                    bencher.iter(|| rust_886b2d4fa57d5c3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_886B2D4FA57D5C3D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_886b2d4fa57d5c3d(regime);
                    bencher.iter(|| reference_886b2d4fa57d5c3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_344EFFDF00FF7997.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_344effdf00ff7997(regime);
                    bencher.iter(|| rust_344effdf00ff7997(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_344EFFDF00FF7997.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_344effdf00ff7997(regime);
                    bencher.iter(|| reference_344effdf00ff7997(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_A274543204149316 , REFERENCE_A274543204149316 , RUST_BE1EC9FE88480343 , REFERENCE_BE1EC9FE88480343 , RUST_C103D59BF3397484 , REFERENCE_C103D59BF3397484 , RUST_DA7B848C08C7E49E , REFERENCE_DA7B848C08C7E49E , RUST_27E559BFA55B5F62 , REFERENCE_27E559BFA55B5F62 , RUST_33D8A4A6888018CE , REFERENCE_33D8A4A6888018CE , RUST_84C51230FDDD0171 , REFERENCE_84C51230FDDD0171 , RUST_52CBA3C7CAC33BAA , REFERENCE_52CBA3C7CAC33BAA , RUST_B81EF4F6998BE435 , REFERENCE_B81EF4F6998BE435 , RUST_B5E097E0468FBC44 , REFERENCE_B5E097E0468FBC44 , RUST_B195B93D47C64084 , REFERENCE_B195B93D47C64084 , RUST_BEC4E0870052D2A3 , REFERENCE_BEC4E0870052D2A3 , RUST_DFE718E1AF5C8A3F , REFERENCE_DFE718E1AF5C8A3F , RUST_0335193DC8FD0B8C , REFERENCE_0335193DC8FD0B8C , RUST_0805A51D584C33B5 , REFERENCE_0805A51D584C33B5 , RUST_20F143D56BEF2CF8 , REFERENCE_20F143D56BEF2CF8 , RUST_EE57E752B8CC185A , REFERENCE_EE57E752B8CC185A , RUST_530CC055A0ED9256 , REFERENCE_530CC055A0ED9256 , RUST_A8A015C7E969EC68 , REFERENCE_A8A015C7E969EC68 , RUST_7D815C45484B34D1 , REFERENCE_7D815C45484B34D1 , RUST_C4D908CE03ACE46A , REFERENCE_C4D908CE03ACE46A , RUST_C0991147A1D1CE4C , REFERENCE_C0991147A1D1CE4C , RUST_AB656329343EDD95 , REFERENCE_AB656329343EDD95 , RUST_546204059660B213 , REFERENCE_546204059660B213 , RUST_0632467719ED6484 , REFERENCE_0632467719ED6484 , RUST_A874D12CEEDFA923 , REFERENCE_A874D12CEEDFA923 , RUST_419E321C2480B4D2 , REFERENCE_419E321C2480B4D2 , RUST_8C282A69E7118F56 , REFERENCE_8C282A69E7118F56 , RUST_B116250F8646769D , REFERENCE_B116250F8646769D , RUST_5503BAE51DDE879B , REFERENCE_5503BAE51DDE879B , RUST_886B2D4FA57D5C3D , REFERENCE_886B2D4FA57D5C3D , RUST_344EFFDF00FF7997 , REFERENCE_344EFFDF00FF7997] , } , } ,);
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
