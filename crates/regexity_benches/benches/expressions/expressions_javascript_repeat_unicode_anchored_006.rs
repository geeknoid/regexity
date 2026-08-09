//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_repeat_unicode_anchored_006";
regexity::regex!(Native0, "^-?\\d+$", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^-?\\d+$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^v?\\d+$", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^v?\\d+$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^\\*?\\s*$", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^\\*?\\s*$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^(?:\\/\\/)?\\s*$", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^(?:\\/\\/)?\\s*$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^-?\\d*\\.?\\d+", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^-?\\d*\\.?\\d+", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^(?:async)?\\s*function\\s*\\*?\\s*([\\w$]+)\\s*\\(",
    dialect = JavaScript
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^(?:async)?\\s*function\\s*\\*?\\s*([\\w$]+)\\s*\\(",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^\\\\?.$", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^\\\\?.$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^-?[A-Za-z_\u{80}-\u{ffff}][\\w\u{80}-\u{ffff}-]*$",
    dialect = JavaScript
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^-?[A-Za-z_\u{80}-\u{ffff}][\\w\u{80}-\u{ffff}-]*$",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^p?npm_config_(\\/\\/.+)$", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^p?npm_config_(\\/\\/.+)$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^0?\\.\\d+$", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^0?\\.\\d+$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^\\n?<.*>\\n?$", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^\\n?<.*>\\n?$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^[^.#].*", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^[^.#].*", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^[\\p{L}\\p{Nl}$_][\\p{L}\\p{Nl}$\\p{Mn}\\p{Mc}\\p{Nd}\\p{Pc}]*$",
    dialect = JavaScript
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^[\\p{L}\\p{Nl}$_][\\p{L}\\p{Nl}$\\p{Mn}\\p{Mc}\\p{Nd}\\p{Pc}]*$",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^[_\\p{L}][_0-9\\p{L}]*$", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^[_\\p{L}][_0-9\\p{L}]*$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^[$_\\p{ID_Start}][$\\p{ID_Continue}]*$",
    dialect = JavaScript
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^[$_\\p{ID_Start}][$\\p{ID_Continue}]*$",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^[$_\\p{ID_Start}][$\\u200C\\u200D\\p{ID_Continue}]*$",
    dialect = JavaScript
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "^[$_\\p{ID_Start}][$\\u200C\\u200D\\p{ID_Continue}]*$",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^[_$a-zA-Z\\xA0-\\uFFFF][_$a-zA-Z0-9\\xA0-\\uFFFF]*$",
    dialect = JavaScript
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "^[_$a-zA-Z\\xA0-\\uFFFF][_$a-zA-Z0-9\\xA0-\\uFFFF]*$",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^[^\\s].*:$", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^[^\\s].*:$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^[^/@:.\\s][^/@:\\s]*\\/[^@:\\s]*[^/@:\\s]#\\S+",
    dialect = JavaScript
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^[^/@:.\\s][^/@:\\s]*\\/[^@:\\s]*[^/@:\\s]#\\S+",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^\\w\\(\\w+\\):", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^\\w\\(\\w+\\):", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^\\/([a-zA-Z]:.*)$", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^\\/([a-zA-Z]:.*)$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "^data:([^/]+\\/[^;,]+)[^,]*,",
    dialect = JavaScript
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^data:([^/]+\\/[^;,]+)[^,]*,", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^Playwright\\/(\\d+\\.\\d+\\.\\d+)",
    dialect = JavaScript
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^Playwright\\/(\\d+\\.\\d+\\.\\d+)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^::ffff:(\\d+\\.\\d+\\.\\d+\\.\\d+)$",
    dialect = JavaScript
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^::ffff:(\\d+\\.\\d+\\.\\d+\\.\\d+)$",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^WebDriver BiDi listening on (ws:\\/\\/.*)$",
    dialect = JavaScript
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "^WebDriver BiDi listening on (ws:\\/\\/.*)$",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^Debugger listening on (ws:\\/\\/.*)$",
    dialect = JavaScript
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "^Debugger listening on (ws:\\/\\/.*)$",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^DevTools listening on (ws:\\/\\/.*)$",
    dialect = JavaScript
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^DevTools listening on (ws:\\/\\/.*)$",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^\\[\\[(?<linkContents>.+?)\\]\\]",
    dialect = JavaScript
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^\\[\\[(?<linkContents>.+?)\\]\\]", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^#!([^\\r\\n]+)", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^#!([^\\r\\n]+)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^@([^\\s({;]+)", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^@([^\\s({;]+)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^--no-(.+)", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^--no-(.+)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^--(.+)", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^--(.+)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 10349usize,
        id: "228fd63bd59b44f6",
        pattern: "^-?\\d+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/tailwindcss/src/utils/brace-expansion.ts",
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
        index: 12922usize,
        id: "97cbe8e3294b89c9",
        pattern: "^v?\\d+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/deps/github-actions/src/index.ts",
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
        index: 11753usize,
        id: "765f2bf703cd3f53",
        pattern: "^\\*?\\s*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/multiline-comment-style.js",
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
        index: 9178usize,
        id: "76ae935080c8b5dd",
        pattern: "^(?:\\/\\/)?\\s*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/compiler-sfc/src/parse.ts",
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
        index: 10348usize,
        id: "13fb113fc3dc98fd",
        pattern: "^-?\\d*\\.?\\d+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-css-data.js",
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
        index: 9241usize,
        id: "539a262c5f7f5224",
        pattern: "^(?:async)?\\s*function\\s*\\*?\\s*([\\w$]+)\\s*\\(",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/expect/src/asymmetricMatchers.ts",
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
        index: 11934usize,
        id: "e50703175bdc3248",
        pattern: "^\\\\?.$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-markdown/print/preprocess.js",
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
        index: 10344usize,
        id: "1ae00e99600d3c2a",
        pattern: "^-?[A-Za-z_\u{80}-\u{ffff}][\\w\u{80}-\u{ffff}-]*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 12774usize,
        id: "40e3203db89fb78d",
        pattern: "^p?npm_config_(\\/\\/.+)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/config/reader/src/loadNpmrcFiles.ts",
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
        index: 10497usize,
        id: "d7f6daaf5d8b1645",
        pattern: "^0?\\.\\d+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-upgrade/src/codemods/template/migrate-theme-to-var.ts",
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
        index: 12006usize,
        id: "6df43fc46c8480cf",
        pattern: "^\\n?<.*>\\n?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/markdown/remark/src/rehype-collect-headings.ts",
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
        index: 11340usize,
        id: "593c39a26e12e91a",
        pattern: "^[^.#].*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/config.ts",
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
        index: 11261usize,
        id: "5268aebc9fb3a57c",
        pattern: "^[\\p{L}\\p{Nl}$_][\\p{L}\\p{Nl}$\\p{Mn}\\p{Mc}\\p{Nd}\\p{Pc}]*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/library/AssignLibraryPlugin.js",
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
        index: 11411usize,
        id: "545e6b64ff8d528d",
        pattern: "^[_\\p{L}][_0-9\\p{L}]*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/RuntimeTemplate.js",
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
        index: 10949usize,
        id: "5527f1997d77e067",
        pattern: "^[$_\\p{ID_Start}][$\\p{ID_Continue}]*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/wasm.ts",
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
        index: 10950usize,
        id: "ad7bcbfb6ee97736",
        pattern: "^[$_\\p{ID_Start}][$\\u200C\\u200D\\p{ID_Continue}]*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/src/utils/identifierHelpers.ts",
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
        index: 11408usize,
        id: "e83326f8363cab33",
        pattern: "^[_$a-zA-Z\\xA0-\\uFFFF][_$a-zA-Z0-9\\xA0-\\uFFFF]*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/shared/src/general.ts",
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
        index: 11395usize,
        id: "d908f215f9dab426",
        pattern: "^[^\\s].*:$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/arborist/lib/yarn-lock.js",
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
        index: 11352usize,
        id: "3d928833c1194680",
        pattern: "^[^/@:.\\s][^/@:\\s]*\\/[^@:\\s]*[^/@:\\s]#\\S+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/sharing/utils.js",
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
        index: 12315usize,
        id: "29e75bd2142a2739",
        pattern: "^\\w\\(\\w+\\):",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-stage/sources/stageUtils.ts",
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
        index: 11814usize,
        id: "b11bce9bfc307e4b",
        pattern: "^\\/([a-zA-Z]:.*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/.pnp.loader.mjs",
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
        index: 12446usize,
        id: "3ee54cb744b1d96f",
        pattern: "^data:([^/]+\\/[^;,]+)[^,]*,",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-runtime/src/internals/dataUri.ts",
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
        index: 10827usize,
        id: "e33db5f107c5d317",
        pattern: "^Playwright\\/(\\d+\\.\\d+\\.\\d+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/remote/playwrightServer.ts",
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
        index: 10545usize,
        id: "7e513dc3d4f60500",
        pattern: "^::ffff:(\\d+\\.\\d+\\.\\d+\\.\\d+)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/helpers/shouldBypassProxy.js",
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
        index: 10897usize,
        id: "3be6524b2dd9a624",
        pattern: "^WebDriver BiDi listening on (ws:\\/\\/.*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/puppeteer/puppeteer/blob/18d58ff50af8075115c1c15916c97c16fac45796/packages/browsers/src/launch.ts",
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
        index: 10703usize,
        id: "43a171cc76e02a15",
        pattern: "^Debugger listening on (ws:\\/\\/.*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/server/electron/electron.ts",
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
        index: 10704usize,
        id: "7b7b4dd3362b6ea4",
        pattern: "^DevTools listening on (ws:\\/\\/.*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/server/electron/electron.ts",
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
        index: 11921usize,
        id: "1594da487b5dc2db",
        pattern: "^\\[\\[(?<linkContents>.+?)\\]\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-markdown/parse/unified-plugins/wiki-link.js",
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
        index: 8650usize,
        id: "1da96a260e159259",
        pattern: "^#!([^\\r\\n]+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/shared/ast-utils.js",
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
        index: 10634usize,
        id: "31b27d8b265f64c8",
        pattern: "^@([^\\s({;]+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 10328usize,
        id: "769084f599443bbd",
        pattern: "^--no-(.+)",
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
        index: 10303usize,
        id: "a82d7bf1624ea289",
        pattern: "^--(.+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/tools/cli-client/minimist.ts",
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
    fn setup_native_228fd63bd59b44f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_228FD63BD59B44F6,
        GROUP_NAME,
        "count_javascript_d_228fd63bd59b44f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_228fd63bd59b44f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_228fd63bd59b44f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_228fd63bd59b44f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_228fd63bd59b44f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_228fd63bd59b44f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_228fd63bd59b44f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_228fd63bd59b44f6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_228fd63bd59b44f6)]
    #[bench::space_run(args = (8usize), setup = setup_native_228fd63bd59b44f6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_228fd63bd59b44f6)]
    #[bench::alternating(args = (10usize), setup = setup_native_228fd63bd59b44f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_228fd63bd59b44f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_228fd63bd59b44f6)]
    fn native_228fd63bd59b44f6(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_228fd63bd59b44f6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_228fd63bd59b44f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_228FD63BD59B44F6, GROUP_NAME, "count_rust_d_228fd63bd59b44f6")]
    #[bench::empty(args = (0usize), setup = setup_rust_228fd63bd59b44f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_228fd63bd59b44f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_228fd63bd59b44f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_228fd63bd59b44f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_228fd63bd59b44f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_228fd63bd59b44f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_228fd63bd59b44f6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_228fd63bd59b44f6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_228fd63bd59b44f6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_228fd63bd59b44f6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_228fd63bd59b44f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_228fd63bd59b44f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_228fd63bd59b44f6)]
    fn rust_228fd63bd59b44f6(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_228fd63bd59b44f6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_228fd63bd59b44f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_228FD63BD59B44F6,
        GROUP_NAME,
        "count_rust_d_228fd63bd59b44f6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_228fd63bd59b44f6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_228fd63bd59b44f6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_228fd63bd59b44f6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_228fd63bd59b44f6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_228fd63bd59b44f6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_228fd63bd59b44f6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_228fd63bd59b44f6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_228fd63bd59b44f6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_228fd63bd59b44f6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_228fd63bd59b44f6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_228fd63bd59b44f6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_228fd63bd59b44f6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_228fd63bd59b44f6)]
    fn reference_228fd63bd59b44f6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_228fd63bd59b44f6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_97cbe8e3294b89c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_97CBE8E3294B89C9,
        GROUP_NAME,
        "count_javascript_v_d_97cbe8e3294b89c9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_97cbe8e3294b89c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_97cbe8e3294b89c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_97cbe8e3294b89c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_97cbe8e3294b89c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_97cbe8e3294b89c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_97cbe8e3294b89c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_97cbe8e3294b89c9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_97cbe8e3294b89c9)]
    #[bench::space_run(args = (8usize), setup = setup_native_97cbe8e3294b89c9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_97cbe8e3294b89c9)]
    #[bench::alternating(args = (10usize), setup = setup_native_97cbe8e3294b89c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_97cbe8e3294b89c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_97cbe8e3294b89c9)]
    fn native_97cbe8e3294b89c9(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_97cbe8e3294b89c9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_97cbe8e3294b89c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_97CBE8E3294B89C9, GROUP_NAME, "count_rust_v_d_97cbe8e3294b89c9")]
    #[bench::empty(args = (0usize), setup = setup_rust_97cbe8e3294b89c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_97cbe8e3294b89c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_97cbe8e3294b89c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_97cbe8e3294b89c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_97cbe8e3294b89c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_97cbe8e3294b89c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_97cbe8e3294b89c9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_97cbe8e3294b89c9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_97cbe8e3294b89c9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_97cbe8e3294b89c9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_97cbe8e3294b89c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_97cbe8e3294b89c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_97cbe8e3294b89c9)]
    fn rust_97cbe8e3294b89c9(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_97cbe8e3294b89c9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_97cbe8e3294b89c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_97CBE8E3294B89C9,
        GROUP_NAME,
        "count_rust_v_d_97cbe8e3294b89c9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_97cbe8e3294b89c9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_97cbe8e3294b89c9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_97cbe8e3294b89c9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_97cbe8e3294b89c9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_97cbe8e3294b89c9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_97cbe8e3294b89c9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_97cbe8e3294b89c9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_97cbe8e3294b89c9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_97cbe8e3294b89c9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_97cbe8e3294b89c9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_97cbe8e3294b89c9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_97cbe8e3294b89c9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_97cbe8e3294b89c9)]
    fn reference_97cbe8e3294b89c9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_97cbe8e3294b89c9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_765f2bf703cd3f53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_765F2BF703CD3F53,
        GROUP_NAME,
        "count_javascript_s_765f2bf703cd3f53"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_765f2bf703cd3f53)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_765f2bf703cd3f53)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_765f2bf703cd3f53)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_765f2bf703cd3f53)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_765f2bf703cd3f53)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_765f2bf703cd3f53)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_765f2bf703cd3f53)]
    #[bench::zero_run(args = (7usize), setup = setup_native_765f2bf703cd3f53)]
    #[bench::space_run(args = (8usize), setup = setup_native_765f2bf703cd3f53)]
    #[bench::newline_run(args = (9usize), setup = setup_native_765f2bf703cd3f53)]
    #[bench::alternating(args = (10usize), setup = setup_native_765f2bf703cd3f53)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_765f2bf703cd3f53)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_765f2bf703cd3f53)]
    fn native_765f2bf703cd3f53(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_765f2bf703cd3f53"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_765f2bf703cd3f53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_765F2BF703CD3F53, GROUP_NAME, "count_rust_s_765f2bf703cd3f53")]
    #[bench::empty(args = (0usize), setup = setup_rust_765f2bf703cd3f53)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_765f2bf703cd3f53)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_765f2bf703cd3f53)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_765f2bf703cd3f53)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_765f2bf703cd3f53)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_765f2bf703cd3f53)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_765f2bf703cd3f53)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_765f2bf703cd3f53)]
    #[bench::space_run(args = (8usize), setup = setup_rust_765f2bf703cd3f53)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_765f2bf703cd3f53)]
    #[bench::alternating(args = (10usize), setup = setup_rust_765f2bf703cd3f53)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_765f2bf703cd3f53)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_765f2bf703cd3f53)]
    fn rust_765f2bf703cd3f53(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_765f2bf703cd3f53"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_765f2bf703cd3f53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_765F2BF703CD3F53,
        GROUP_NAME,
        "count_rust_s_765f2bf703cd3f53"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_765f2bf703cd3f53)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_765f2bf703cd3f53)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_765f2bf703cd3f53)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_765f2bf703cd3f53)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_765f2bf703cd3f53)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_765f2bf703cd3f53)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_765f2bf703cd3f53)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_765f2bf703cd3f53)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_765f2bf703cd3f53)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_765f2bf703cd3f53)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_765f2bf703cd3f53)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_765f2bf703cd3f53)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_765f2bf703cd3f53)]
    fn reference_765f2bf703cd3f53(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_765f2bf703cd3f53"
        );
        std::hint::black_box(result)
    }
    fn setup_native_76ae935080c8b5dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_76AE935080C8B5DD,
        GROUP_NAME,
        "count_javascript_s_76ae935080c8b5dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_76ae935080c8b5dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_76ae935080c8b5dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_76ae935080c8b5dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_76ae935080c8b5dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_76ae935080c8b5dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_76ae935080c8b5dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_76ae935080c8b5dd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_76ae935080c8b5dd)]
    #[bench::space_run(args = (8usize), setup = setup_native_76ae935080c8b5dd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_76ae935080c8b5dd)]
    #[bench::alternating(args = (10usize), setup = setup_native_76ae935080c8b5dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_76ae935080c8b5dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_76ae935080c8b5dd)]
    fn native_76ae935080c8b5dd(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_76ae935080c8b5dd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_76ae935080c8b5dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_76AE935080C8B5DD, GROUP_NAME, "count_rust_s_76ae935080c8b5dd")]
    #[bench::empty(args = (0usize), setup = setup_rust_76ae935080c8b5dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_76ae935080c8b5dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_76ae935080c8b5dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_76ae935080c8b5dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_76ae935080c8b5dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_76ae935080c8b5dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_76ae935080c8b5dd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_76ae935080c8b5dd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_76ae935080c8b5dd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_76ae935080c8b5dd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_76ae935080c8b5dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_76ae935080c8b5dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_76ae935080c8b5dd)]
    fn rust_76ae935080c8b5dd(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_76ae935080c8b5dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_76ae935080c8b5dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_76AE935080C8B5DD,
        GROUP_NAME,
        "count_rust_s_76ae935080c8b5dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_76ae935080c8b5dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_76ae935080c8b5dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_76ae935080c8b5dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_76ae935080c8b5dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_76ae935080c8b5dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_76ae935080c8b5dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_76ae935080c8b5dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_76ae935080c8b5dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_76ae935080c8b5dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_76ae935080c8b5dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_76ae935080c8b5dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_76ae935080c8b5dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_76ae935080c8b5dd)]
    fn reference_76ae935080c8b5dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_76ae935080c8b5dd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_13fb113fc3dc98fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_13FB113FC3DC98FD,
        GROUP_NAME,
        "count_javascript_d_d_13fb113fc3dc98fd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_13fb113fc3dc98fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_13fb113fc3dc98fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_13fb113fc3dc98fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_13fb113fc3dc98fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_13fb113fc3dc98fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_13fb113fc3dc98fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_13fb113fc3dc98fd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_13fb113fc3dc98fd)]
    #[bench::space_run(args = (8usize), setup = setup_native_13fb113fc3dc98fd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_13fb113fc3dc98fd)]
    #[bench::alternating(args = (10usize), setup = setup_native_13fb113fc3dc98fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_13fb113fc3dc98fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_13fb113fc3dc98fd)]
    fn native_13fb113fc3dc98fd(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_13fb113fc3dc98fd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_13fb113fc3dc98fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_13FB113FC3DC98FD, GROUP_NAME, "count_rust_d_d_13fb113fc3dc98fd")]
    #[bench::empty(args = (0usize), setup = setup_rust_13fb113fc3dc98fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_13fb113fc3dc98fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_13fb113fc3dc98fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_13fb113fc3dc98fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_13fb113fc3dc98fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_13fb113fc3dc98fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_13fb113fc3dc98fd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_13fb113fc3dc98fd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_13fb113fc3dc98fd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_13fb113fc3dc98fd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_13fb113fc3dc98fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_13fb113fc3dc98fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_13fb113fc3dc98fd)]
    fn rust_13fb113fc3dc98fd(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_13fb113fc3dc98fd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_13fb113fc3dc98fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_13FB113FC3DC98FD,
        GROUP_NAME,
        "count_rust_d_d_13fb113fc3dc98fd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_13fb113fc3dc98fd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_13fb113fc3dc98fd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_13fb113fc3dc98fd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_13fb113fc3dc98fd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_13fb113fc3dc98fd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_13fb113fc3dc98fd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_13fb113fc3dc98fd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_13fb113fc3dc98fd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_13fb113fc3dc98fd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_13fb113fc3dc98fd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_13fb113fc3dc98fd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_13fb113fc3dc98fd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_13fb113fc3dc98fd)]
    fn reference_13fb113fc3dc98fd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_13fb113fc3dc98fd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_539a262c5f7f5224(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_539A262C5F7F5224,
        GROUP_NAME,
        "count_javascript_async_s_function_s_539a262c5f7f5224"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_539a262c5f7f5224)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_539a262c5f7f5224)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_539a262c5f7f5224)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_539a262c5f7f5224)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_539a262c5f7f5224)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_539a262c5f7f5224)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_539a262c5f7f5224)]
    #[bench::zero_run(args = (7usize), setup = setup_native_539a262c5f7f5224)]
    #[bench::space_run(args = (8usize), setup = setup_native_539a262c5f7f5224)]
    #[bench::newline_run(args = (9usize), setup = setup_native_539a262c5f7f5224)]
    #[bench::alternating(args = (10usize), setup = setup_native_539a262c5f7f5224)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_539a262c5f7f5224)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_539a262c5f7f5224)]
    fn native_539a262c5f7f5224(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_539a262c5f7f5224"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_539a262c5f7f5224(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_539A262C5F7F5224,
        GROUP_NAME,
        "count_rust_async_s_function_s_539a262c5f7f5224"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_539a262c5f7f5224)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_539a262c5f7f5224)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_539a262c5f7f5224)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_539a262c5f7f5224)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_539a262c5f7f5224)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_539a262c5f7f5224)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_539a262c5f7f5224)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_539a262c5f7f5224)]
    #[bench::space_run(args = (8usize), setup = setup_rust_539a262c5f7f5224)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_539a262c5f7f5224)]
    #[bench::alternating(args = (10usize), setup = setup_rust_539a262c5f7f5224)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_539a262c5f7f5224)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_539a262c5f7f5224)]
    fn rust_539a262c5f7f5224(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_539a262c5f7f5224"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_539a262c5f7f5224(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_539A262C5F7F5224,
        GROUP_NAME,
        "count_rust_async_s_function_s_539a262c5f7f5224"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_539a262c5f7f5224)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_539a262c5f7f5224)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_539a262c5f7f5224)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_539a262c5f7f5224)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_539a262c5f7f5224)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_539a262c5f7f5224)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_539a262c5f7f5224)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_539a262c5f7f5224)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_539a262c5f7f5224)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_539a262c5f7f5224)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_539a262c5f7f5224)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_539a262c5f7f5224)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_539a262c5f7f5224)]
    fn reference_539a262c5f7f5224(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_539a262c5f7f5224"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e50703175bdc3248(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E50703175BDC3248,
        GROUP_NAME,
        "count_javascript_pattern_e50703175bdc3248"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e50703175bdc3248)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e50703175bdc3248)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e50703175bdc3248)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e50703175bdc3248)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e50703175bdc3248)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e50703175bdc3248)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e50703175bdc3248)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e50703175bdc3248)]
    #[bench::space_run(args = (8usize), setup = setup_native_e50703175bdc3248)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e50703175bdc3248)]
    #[bench::alternating(args = (10usize), setup = setup_native_e50703175bdc3248)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e50703175bdc3248)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e50703175bdc3248)]
    fn native_e50703175bdc3248(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e50703175bdc3248"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e50703175bdc3248(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E50703175BDC3248,
        GROUP_NAME,
        "count_rust_pattern_e50703175bdc3248"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e50703175bdc3248)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e50703175bdc3248)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e50703175bdc3248)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e50703175bdc3248)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e50703175bdc3248)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e50703175bdc3248)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e50703175bdc3248)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e50703175bdc3248)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e50703175bdc3248)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e50703175bdc3248)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e50703175bdc3248)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e50703175bdc3248)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e50703175bdc3248)]
    fn rust_e50703175bdc3248(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e50703175bdc3248"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e50703175bdc3248(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E50703175BDC3248,
        GROUP_NAME,
        "count_rust_pattern_e50703175bdc3248"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e50703175bdc3248)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e50703175bdc3248)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e50703175bdc3248)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e50703175bdc3248)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e50703175bdc3248)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e50703175bdc3248)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e50703175bdc3248)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e50703175bdc3248)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e50703175bdc3248)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e50703175bdc3248)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e50703175bdc3248)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e50703175bdc3248)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e50703175bdc3248)]
    fn reference_e50703175bdc3248(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e50703175bdc3248"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1ae00e99600d3c2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1AE00E99600D3C2A,
        GROUP_NAME,
        "count_javascript_a_za_z_w_1ae00e99600d3c2a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1ae00e99600d3c2a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1ae00e99600d3c2a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1ae00e99600d3c2a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1ae00e99600d3c2a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1ae00e99600d3c2a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1ae00e99600d3c2a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1ae00e99600d3c2a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1ae00e99600d3c2a)]
    #[bench::space_run(args = (8usize), setup = setup_native_1ae00e99600d3c2a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1ae00e99600d3c2a)]
    #[bench::alternating(args = (10usize), setup = setup_native_1ae00e99600d3c2a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1ae00e99600d3c2a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1ae00e99600d3c2a)]
    fn native_1ae00e99600d3c2a(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1ae00e99600d3c2a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1ae00e99600d3c2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1AE00E99600D3C2A,
        GROUP_NAME,
        "count_rust_a_za_z_w_1ae00e99600d3c2a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1ae00e99600d3c2a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1ae00e99600d3c2a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1ae00e99600d3c2a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1ae00e99600d3c2a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1ae00e99600d3c2a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1ae00e99600d3c2a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1ae00e99600d3c2a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1ae00e99600d3c2a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1ae00e99600d3c2a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1ae00e99600d3c2a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1ae00e99600d3c2a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1ae00e99600d3c2a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1ae00e99600d3c2a)]
    fn rust_1ae00e99600d3c2a(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1ae00e99600d3c2a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1ae00e99600d3c2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1AE00E99600D3C2A,
        GROUP_NAME,
        "count_rust_a_za_z_w_1ae00e99600d3c2a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1ae00e99600d3c2a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1ae00e99600d3c2a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1ae00e99600d3c2a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1ae00e99600d3c2a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1ae00e99600d3c2a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1ae00e99600d3c2a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1ae00e99600d3c2a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1ae00e99600d3c2a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1ae00e99600d3c2a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1ae00e99600d3c2a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1ae00e99600d3c2a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1ae00e99600d3c2a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1ae00e99600d3c2a)]
    fn reference_1ae00e99600d3c2a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1ae00e99600d3c2a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_40e3203db89fb78d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_40E3203DB89FB78D,
        GROUP_NAME,
        "count_javascript_p_npm_config_40e3203db89fb78d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_40e3203db89fb78d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_40e3203db89fb78d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_40e3203db89fb78d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_40e3203db89fb78d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_40e3203db89fb78d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_40e3203db89fb78d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_40e3203db89fb78d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_40e3203db89fb78d)]
    #[bench::space_run(args = (8usize), setup = setup_native_40e3203db89fb78d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_40e3203db89fb78d)]
    #[bench::alternating(args = (10usize), setup = setup_native_40e3203db89fb78d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_40e3203db89fb78d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_40e3203db89fb78d)]
    fn native_40e3203db89fb78d(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_40e3203db89fb78d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_40e3203db89fb78d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_40E3203DB89FB78D,
        GROUP_NAME,
        "count_rust_p_npm_config_40e3203db89fb78d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_40e3203db89fb78d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_40e3203db89fb78d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_40e3203db89fb78d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_40e3203db89fb78d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_40e3203db89fb78d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_40e3203db89fb78d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_40e3203db89fb78d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_40e3203db89fb78d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_40e3203db89fb78d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_40e3203db89fb78d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_40e3203db89fb78d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_40e3203db89fb78d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_40e3203db89fb78d)]
    fn rust_40e3203db89fb78d(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_40e3203db89fb78d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_40e3203db89fb78d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_40E3203DB89FB78D,
        GROUP_NAME,
        "count_rust_p_npm_config_40e3203db89fb78d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_40e3203db89fb78d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_40e3203db89fb78d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_40e3203db89fb78d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_40e3203db89fb78d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_40e3203db89fb78d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_40e3203db89fb78d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_40e3203db89fb78d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_40e3203db89fb78d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_40e3203db89fb78d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_40e3203db89fb78d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_40e3203db89fb78d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_40e3203db89fb78d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_40e3203db89fb78d)]
    fn reference_40e3203db89fb78d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_40e3203db89fb78d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d7f6daaf5d8b1645(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D7F6DAAF5D8B1645,
        GROUP_NAME,
        "count_javascript_0_d_d7f6daaf5d8b1645"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d7f6daaf5d8b1645)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d7f6daaf5d8b1645)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d7f6daaf5d8b1645)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d7f6daaf5d8b1645)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d7f6daaf5d8b1645)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d7f6daaf5d8b1645)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d7f6daaf5d8b1645)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d7f6daaf5d8b1645)]
    #[bench::space_run(args = (8usize), setup = setup_native_d7f6daaf5d8b1645)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d7f6daaf5d8b1645)]
    #[bench::alternating(args = (10usize), setup = setup_native_d7f6daaf5d8b1645)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d7f6daaf5d8b1645)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d7f6daaf5d8b1645)]
    fn native_d7f6daaf5d8b1645(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d7f6daaf5d8b1645"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d7f6daaf5d8b1645(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D7F6DAAF5D8B1645, GROUP_NAME, "count_rust_0_d_d7f6daaf5d8b1645")]
    #[bench::empty(args = (0usize), setup = setup_rust_d7f6daaf5d8b1645)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d7f6daaf5d8b1645)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d7f6daaf5d8b1645)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d7f6daaf5d8b1645)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d7f6daaf5d8b1645)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d7f6daaf5d8b1645)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d7f6daaf5d8b1645)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d7f6daaf5d8b1645)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d7f6daaf5d8b1645)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d7f6daaf5d8b1645)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d7f6daaf5d8b1645)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d7f6daaf5d8b1645)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d7f6daaf5d8b1645)]
    fn rust_d7f6daaf5d8b1645(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d7f6daaf5d8b1645"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d7f6daaf5d8b1645(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D7F6DAAF5D8B1645,
        GROUP_NAME,
        "count_rust_0_d_d7f6daaf5d8b1645"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d7f6daaf5d8b1645)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d7f6daaf5d8b1645)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d7f6daaf5d8b1645)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d7f6daaf5d8b1645)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d7f6daaf5d8b1645)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d7f6daaf5d8b1645)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d7f6daaf5d8b1645)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d7f6daaf5d8b1645)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d7f6daaf5d8b1645)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d7f6daaf5d8b1645)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d7f6daaf5d8b1645)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d7f6daaf5d8b1645)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d7f6daaf5d8b1645)]
    fn reference_d7f6daaf5d8b1645(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d7f6daaf5d8b1645"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6df43fc46c8480cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6DF43FC46C8480CF,
        GROUP_NAME,
        "count_javascript_n_n_6df43fc46c8480cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6df43fc46c8480cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6df43fc46c8480cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6df43fc46c8480cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6df43fc46c8480cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6df43fc46c8480cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6df43fc46c8480cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6df43fc46c8480cf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6df43fc46c8480cf)]
    #[bench::space_run(args = (8usize), setup = setup_native_6df43fc46c8480cf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6df43fc46c8480cf)]
    #[bench::alternating(args = (10usize), setup = setup_native_6df43fc46c8480cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6df43fc46c8480cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6df43fc46c8480cf)]
    fn native_6df43fc46c8480cf(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6df43fc46c8480cf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6df43fc46c8480cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6DF43FC46C8480CF, GROUP_NAME, "count_rust_n_n_6df43fc46c8480cf")]
    #[bench::empty(args = (0usize), setup = setup_rust_6df43fc46c8480cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6df43fc46c8480cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6df43fc46c8480cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6df43fc46c8480cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6df43fc46c8480cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6df43fc46c8480cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6df43fc46c8480cf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6df43fc46c8480cf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6df43fc46c8480cf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6df43fc46c8480cf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6df43fc46c8480cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6df43fc46c8480cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6df43fc46c8480cf)]
    fn rust_6df43fc46c8480cf(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6df43fc46c8480cf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6df43fc46c8480cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6DF43FC46C8480CF,
        GROUP_NAME,
        "count_rust_n_n_6df43fc46c8480cf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6df43fc46c8480cf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6df43fc46c8480cf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6df43fc46c8480cf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6df43fc46c8480cf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6df43fc46c8480cf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6df43fc46c8480cf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6df43fc46c8480cf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6df43fc46c8480cf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6df43fc46c8480cf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6df43fc46c8480cf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6df43fc46c8480cf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6df43fc46c8480cf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6df43fc46c8480cf)]
    fn reference_6df43fc46c8480cf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6df43fc46c8480cf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_593c39a26e12e91a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_593C39A26E12E91A,
        GROUP_NAME,
        "count_javascript_pattern_593c39a26e12e91a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_593c39a26e12e91a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_593c39a26e12e91a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_593c39a26e12e91a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_593c39a26e12e91a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_593c39a26e12e91a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_593c39a26e12e91a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_593c39a26e12e91a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_593c39a26e12e91a)]
    #[bench::space_run(args = (8usize), setup = setup_native_593c39a26e12e91a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_593c39a26e12e91a)]
    #[bench::alternating(args = (10usize), setup = setup_native_593c39a26e12e91a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_593c39a26e12e91a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_593c39a26e12e91a)]
    fn native_593c39a26e12e91a(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_593c39a26e12e91a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_593c39a26e12e91a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_593C39A26E12E91A,
        GROUP_NAME,
        "count_rust_pattern_593c39a26e12e91a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_593c39a26e12e91a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_593c39a26e12e91a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_593c39a26e12e91a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_593c39a26e12e91a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_593c39a26e12e91a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_593c39a26e12e91a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_593c39a26e12e91a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_593c39a26e12e91a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_593c39a26e12e91a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_593c39a26e12e91a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_593c39a26e12e91a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_593c39a26e12e91a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_593c39a26e12e91a)]
    fn rust_593c39a26e12e91a(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_593c39a26e12e91a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_593c39a26e12e91a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_593C39A26E12E91A,
        GROUP_NAME,
        "count_rust_pattern_593c39a26e12e91a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_593c39a26e12e91a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_593c39a26e12e91a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_593c39a26e12e91a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_593c39a26e12e91a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_593c39a26e12e91a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_593c39a26e12e91a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_593c39a26e12e91a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_593c39a26e12e91a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_593c39a26e12e91a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_593c39a26e12e91a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_593c39a26e12e91a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_593c39a26e12e91a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_593c39a26e12e91a)]
    fn reference_593c39a26e12e91a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_593c39a26e12e91a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5268aebc9fb3a57c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5268AEBC9FB3A57C,
        GROUP_NAME,
        "count_rust_p_l_p_nl_5268aebc9fb3a57c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5268aebc9fb3a57c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5268aebc9fb3a57c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5268aebc9fb3a57c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5268aebc9fb3a57c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5268aebc9fb3a57c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5268aebc9fb3a57c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5268aebc9fb3a57c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5268aebc9fb3a57c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5268aebc9fb3a57c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5268aebc9fb3a57c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5268aebc9fb3a57c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5268aebc9fb3a57c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5268aebc9fb3a57c)]
    fn rust_5268aebc9fb3a57c(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5268aebc9fb3a57c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5268aebc9fb3a57c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5268AEBC9FB3A57C,
        GROUP_NAME,
        "count_rust_p_l_p_nl_5268aebc9fb3a57c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5268aebc9fb3a57c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5268aebc9fb3a57c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5268aebc9fb3a57c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5268aebc9fb3a57c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5268aebc9fb3a57c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5268aebc9fb3a57c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5268aebc9fb3a57c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5268aebc9fb3a57c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5268aebc9fb3a57c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5268aebc9fb3a57c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5268aebc9fb3a57c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5268aebc9fb3a57c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5268aebc9fb3a57c)]
    fn reference_5268aebc9fb3a57c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5268aebc9fb3a57c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_545e6b64ff8d528d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_545E6B64FF8D528D,
        GROUP_NAME,
        "count_rust_p_l_0_9_545e6b64ff8d528d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_545e6b64ff8d528d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_545e6b64ff8d528d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_545e6b64ff8d528d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_545e6b64ff8d528d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_545e6b64ff8d528d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_545e6b64ff8d528d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_545e6b64ff8d528d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_545e6b64ff8d528d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_545e6b64ff8d528d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_545e6b64ff8d528d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_545e6b64ff8d528d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_545e6b64ff8d528d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_545e6b64ff8d528d)]
    fn rust_545e6b64ff8d528d(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_545e6b64ff8d528d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_545e6b64ff8d528d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_545E6B64FF8D528D,
        GROUP_NAME,
        "count_rust_p_l_0_9_545e6b64ff8d528d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_545e6b64ff8d528d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_545e6b64ff8d528d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_545e6b64ff8d528d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_545e6b64ff8d528d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_545e6b64ff8d528d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_545e6b64ff8d528d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_545e6b64ff8d528d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_545e6b64ff8d528d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_545e6b64ff8d528d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_545e6b64ff8d528d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_545e6b64ff8d528d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_545e6b64ff8d528d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_545e6b64ff8d528d)]
    fn reference_545e6b64ff8d528d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_545e6b64ff8d528d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5527f1997d77e067(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5527F1997D77E067,
        GROUP_NAME,
        "count_rust_p_id_start_p_5527f1997d77e067"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5527f1997d77e067)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5527f1997d77e067)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5527f1997d77e067)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5527f1997d77e067)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5527f1997d77e067)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5527f1997d77e067)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5527f1997d77e067)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5527f1997d77e067)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5527f1997d77e067)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5527f1997d77e067)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5527f1997d77e067)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5527f1997d77e067)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5527f1997d77e067)]
    fn rust_5527f1997d77e067(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5527f1997d77e067"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5527f1997d77e067(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5527F1997D77E067,
        GROUP_NAME,
        "count_rust_p_id_start_p_5527f1997d77e067"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5527f1997d77e067)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5527f1997d77e067)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5527f1997d77e067)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5527f1997d77e067)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5527f1997d77e067)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5527f1997d77e067)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5527f1997d77e067)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5527f1997d77e067)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5527f1997d77e067)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5527f1997d77e067)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5527f1997d77e067)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5527f1997d77e067)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5527f1997d77e067)]
    fn reference_5527f1997d77e067(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5527f1997d77e067"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ad7bcbfb6ee97736(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AD7BCBFB6EE97736,
        GROUP_NAME,
        "count_rust_p_id_start_u200c_ad7bcbfb6ee97736"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ad7bcbfb6ee97736)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ad7bcbfb6ee97736)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ad7bcbfb6ee97736)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ad7bcbfb6ee97736)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ad7bcbfb6ee97736)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ad7bcbfb6ee97736)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ad7bcbfb6ee97736)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ad7bcbfb6ee97736)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ad7bcbfb6ee97736)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ad7bcbfb6ee97736)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ad7bcbfb6ee97736)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ad7bcbfb6ee97736)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ad7bcbfb6ee97736)]
    fn rust_ad7bcbfb6ee97736(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ad7bcbfb6ee97736"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad7bcbfb6ee97736(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD7BCBFB6EE97736,
        GROUP_NAME,
        "count_rust_p_id_start_u200c_ad7bcbfb6ee97736"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad7bcbfb6ee97736)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad7bcbfb6ee97736)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad7bcbfb6ee97736)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad7bcbfb6ee97736)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad7bcbfb6ee97736)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad7bcbfb6ee97736)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad7bcbfb6ee97736)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad7bcbfb6ee97736)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad7bcbfb6ee97736)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad7bcbfb6ee97736)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad7bcbfb6ee97736)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad7bcbfb6ee97736)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad7bcbfb6ee97736)]
    fn reference_ad7bcbfb6ee97736(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad7bcbfb6ee97736"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e83326f8363cab33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E83326F8363CAB33,
        GROUP_NAME,
        "count_rust_a_za_z_xa0_e83326f8363cab33"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e83326f8363cab33)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e83326f8363cab33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e83326f8363cab33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e83326f8363cab33)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e83326f8363cab33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e83326f8363cab33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e83326f8363cab33)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e83326f8363cab33)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e83326f8363cab33)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e83326f8363cab33)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e83326f8363cab33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e83326f8363cab33)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e83326f8363cab33)]
    fn rust_e83326f8363cab33(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e83326f8363cab33"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e83326f8363cab33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E83326F8363CAB33,
        GROUP_NAME,
        "count_rust_a_za_z_xa0_e83326f8363cab33"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e83326f8363cab33)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e83326f8363cab33)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e83326f8363cab33)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e83326f8363cab33)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e83326f8363cab33)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e83326f8363cab33)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e83326f8363cab33)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e83326f8363cab33)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e83326f8363cab33)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e83326f8363cab33)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e83326f8363cab33)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e83326f8363cab33)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e83326f8363cab33)]
    fn reference_e83326f8363cab33(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e83326f8363cab33"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d908f215f9dab426(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D908F215F9DAB426,
        GROUP_NAME,
        "count_javascript_s_d908f215f9dab426"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d908f215f9dab426)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d908f215f9dab426)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d908f215f9dab426)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d908f215f9dab426)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d908f215f9dab426)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d908f215f9dab426)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d908f215f9dab426)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d908f215f9dab426)]
    #[bench::space_run(args = (8usize), setup = setup_native_d908f215f9dab426)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d908f215f9dab426)]
    #[bench::alternating(args = (10usize), setup = setup_native_d908f215f9dab426)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d908f215f9dab426)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d908f215f9dab426)]
    fn native_d908f215f9dab426(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d908f215f9dab426"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d908f215f9dab426(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D908F215F9DAB426, GROUP_NAME, "count_rust_s_d908f215f9dab426")]
    #[bench::empty(args = (0usize), setup = setup_rust_d908f215f9dab426)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d908f215f9dab426)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d908f215f9dab426)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d908f215f9dab426)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d908f215f9dab426)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d908f215f9dab426)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d908f215f9dab426)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d908f215f9dab426)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d908f215f9dab426)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d908f215f9dab426)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d908f215f9dab426)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d908f215f9dab426)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d908f215f9dab426)]
    fn rust_d908f215f9dab426(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d908f215f9dab426"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d908f215f9dab426(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D908F215F9DAB426,
        GROUP_NAME,
        "count_rust_s_d908f215f9dab426"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d908f215f9dab426)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d908f215f9dab426)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d908f215f9dab426)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d908f215f9dab426)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d908f215f9dab426)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d908f215f9dab426)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d908f215f9dab426)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d908f215f9dab426)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d908f215f9dab426)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d908f215f9dab426)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d908f215f9dab426)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d908f215f9dab426)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d908f215f9dab426)]
    fn reference_d908f215f9dab426(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d908f215f9dab426"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3d928833c1194680(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3D928833C1194680,
        GROUP_NAME,
        "count_javascript_s_s_s_s_3d928833c1194680"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3d928833c1194680)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3d928833c1194680)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3d928833c1194680)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3d928833c1194680)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3d928833c1194680)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3d928833c1194680)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3d928833c1194680)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3d928833c1194680)]
    #[bench::space_run(args = (8usize), setup = setup_native_3d928833c1194680)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3d928833c1194680)]
    #[bench::alternating(args = (10usize), setup = setup_native_3d928833c1194680)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3d928833c1194680)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3d928833c1194680)]
    fn native_3d928833c1194680(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3d928833c1194680"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3d928833c1194680(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3D928833C1194680,
        GROUP_NAME,
        "count_rust_s_s_s_s_3d928833c1194680"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3d928833c1194680)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3d928833c1194680)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3d928833c1194680)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3d928833c1194680)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3d928833c1194680)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3d928833c1194680)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3d928833c1194680)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3d928833c1194680)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3d928833c1194680)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3d928833c1194680)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3d928833c1194680)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3d928833c1194680)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3d928833c1194680)]
    fn rust_3d928833c1194680(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3d928833c1194680"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3d928833c1194680(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3D928833C1194680,
        GROUP_NAME,
        "count_rust_s_s_s_s_3d928833c1194680"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3d928833c1194680)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3d928833c1194680)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3d928833c1194680)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3d928833c1194680)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3d928833c1194680)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3d928833c1194680)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3d928833c1194680)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3d928833c1194680)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3d928833c1194680)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3d928833c1194680)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3d928833c1194680)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3d928833c1194680)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3d928833c1194680)]
    fn reference_3d928833c1194680(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3d928833c1194680"
        );
        std::hint::black_box(result)
    }
    fn setup_native_29e75bd2142a2739(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_29E75BD2142A2739,
        GROUP_NAME,
        "count_javascript_w_w_29e75bd2142a2739"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_29e75bd2142a2739)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_29e75bd2142a2739)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_29e75bd2142a2739)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_29e75bd2142a2739)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_29e75bd2142a2739)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_29e75bd2142a2739)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_29e75bd2142a2739)]
    #[bench::zero_run(args = (7usize), setup = setup_native_29e75bd2142a2739)]
    #[bench::space_run(args = (8usize), setup = setup_native_29e75bd2142a2739)]
    #[bench::newline_run(args = (9usize), setup = setup_native_29e75bd2142a2739)]
    #[bench::alternating(args = (10usize), setup = setup_native_29e75bd2142a2739)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_29e75bd2142a2739)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_29e75bd2142a2739)]
    fn native_29e75bd2142a2739(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_29e75bd2142a2739"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_29e75bd2142a2739(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_29E75BD2142A2739, GROUP_NAME, "count_rust_w_w_29e75bd2142a2739")]
    #[bench::empty(args = (0usize), setup = setup_rust_29e75bd2142a2739)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_29e75bd2142a2739)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_29e75bd2142a2739)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_29e75bd2142a2739)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_29e75bd2142a2739)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_29e75bd2142a2739)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_29e75bd2142a2739)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_29e75bd2142a2739)]
    #[bench::space_run(args = (8usize), setup = setup_rust_29e75bd2142a2739)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_29e75bd2142a2739)]
    #[bench::alternating(args = (10usize), setup = setup_rust_29e75bd2142a2739)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_29e75bd2142a2739)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_29e75bd2142a2739)]
    fn rust_29e75bd2142a2739(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_29e75bd2142a2739"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_29e75bd2142a2739(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_29E75BD2142A2739,
        GROUP_NAME,
        "count_rust_w_w_29e75bd2142a2739"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_29e75bd2142a2739)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_29e75bd2142a2739)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_29e75bd2142a2739)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_29e75bd2142a2739)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_29e75bd2142a2739)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_29e75bd2142a2739)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_29e75bd2142a2739)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_29e75bd2142a2739)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_29e75bd2142a2739)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_29e75bd2142a2739)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_29e75bd2142a2739)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_29e75bd2142a2739)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_29e75bd2142a2739)]
    fn reference_29e75bd2142a2739(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_29e75bd2142a2739"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b11bce9bfc307e4b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B11BCE9BFC307E4B,
        GROUP_NAME,
        "count_javascript_a_za_z_b11bce9bfc307e4b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b11bce9bfc307e4b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b11bce9bfc307e4b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b11bce9bfc307e4b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b11bce9bfc307e4b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b11bce9bfc307e4b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b11bce9bfc307e4b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b11bce9bfc307e4b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b11bce9bfc307e4b)]
    #[bench::space_run(args = (8usize), setup = setup_native_b11bce9bfc307e4b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b11bce9bfc307e4b)]
    #[bench::alternating(args = (10usize), setup = setup_native_b11bce9bfc307e4b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b11bce9bfc307e4b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b11bce9bfc307e4b)]
    fn native_b11bce9bfc307e4b(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b11bce9bfc307e4b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b11bce9bfc307e4b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B11BCE9BFC307E4B,
        GROUP_NAME,
        "count_rust_a_za_z_b11bce9bfc307e4b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b11bce9bfc307e4b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b11bce9bfc307e4b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b11bce9bfc307e4b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b11bce9bfc307e4b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b11bce9bfc307e4b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b11bce9bfc307e4b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b11bce9bfc307e4b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b11bce9bfc307e4b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b11bce9bfc307e4b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b11bce9bfc307e4b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b11bce9bfc307e4b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b11bce9bfc307e4b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b11bce9bfc307e4b)]
    fn rust_b11bce9bfc307e4b(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b11bce9bfc307e4b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b11bce9bfc307e4b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B11BCE9BFC307E4B,
        GROUP_NAME,
        "count_rust_a_za_z_b11bce9bfc307e4b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b11bce9bfc307e4b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b11bce9bfc307e4b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b11bce9bfc307e4b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b11bce9bfc307e4b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b11bce9bfc307e4b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b11bce9bfc307e4b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b11bce9bfc307e4b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b11bce9bfc307e4b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b11bce9bfc307e4b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b11bce9bfc307e4b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b11bce9bfc307e4b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b11bce9bfc307e4b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b11bce9bfc307e4b)]
    fn reference_b11bce9bfc307e4b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b11bce9bfc307e4b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3ee54cb744b1d96f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3EE54CB744B1D96F, GROUP_NAME, "count_rust_data_3ee54cb744b1d96f")]
    #[bench::empty(args = (0usize), setup = setup_rust_3ee54cb744b1d96f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3ee54cb744b1d96f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3ee54cb744b1d96f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3ee54cb744b1d96f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3ee54cb744b1d96f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3ee54cb744b1d96f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3ee54cb744b1d96f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3ee54cb744b1d96f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3ee54cb744b1d96f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3ee54cb744b1d96f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3ee54cb744b1d96f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3ee54cb744b1d96f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3ee54cb744b1d96f)]
    fn rust_3ee54cb744b1d96f(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3ee54cb744b1d96f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3ee54cb744b1d96f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3EE54CB744B1D96F,
        GROUP_NAME,
        "count_rust_data_3ee54cb744b1d96f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3ee54cb744b1d96f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3ee54cb744b1d96f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3ee54cb744b1d96f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3ee54cb744b1d96f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3ee54cb744b1d96f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3ee54cb744b1d96f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3ee54cb744b1d96f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3ee54cb744b1d96f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3ee54cb744b1d96f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3ee54cb744b1d96f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3ee54cb744b1d96f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3ee54cb744b1d96f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3ee54cb744b1d96f)]
    fn reference_3ee54cb744b1d96f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3ee54cb744b1d96f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e33db5f107c5d317(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E33DB5F107C5D317,
        GROUP_NAME,
        "count_javascript_playwright_d_d_d_e33db5f107c5d317"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e33db5f107c5d317)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e33db5f107c5d317)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e33db5f107c5d317)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e33db5f107c5d317)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e33db5f107c5d317)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e33db5f107c5d317)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e33db5f107c5d317)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e33db5f107c5d317)]
    #[bench::space_run(args = (8usize), setup = setup_native_e33db5f107c5d317)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e33db5f107c5d317)]
    #[bench::alternating(args = (10usize), setup = setup_native_e33db5f107c5d317)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e33db5f107c5d317)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e33db5f107c5d317)]
    fn native_e33db5f107c5d317(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e33db5f107c5d317"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e33db5f107c5d317(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E33DB5F107C5D317,
        GROUP_NAME,
        "count_rust_playwright_d_d_d_e33db5f107c5d317"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e33db5f107c5d317)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e33db5f107c5d317)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e33db5f107c5d317)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e33db5f107c5d317)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e33db5f107c5d317)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e33db5f107c5d317)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e33db5f107c5d317)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e33db5f107c5d317)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e33db5f107c5d317)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e33db5f107c5d317)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e33db5f107c5d317)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e33db5f107c5d317)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e33db5f107c5d317)]
    fn rust_e33db5f107c5d317(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e33db5f107c5d317"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e33db5f107c5d317(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E33DB5F107C5D317,
        GROUP_NAME,
        "count_rust_playwright_d_d_d_e33db5f107c5d317"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e33db5f107c5d317)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e33db5f107c5d317)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e33db5f107c5d317)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e33db5f107c5d317)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e33db5f107c5d317)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e33db5f107c5d317)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e33db5f107c5d317)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e33db5f107c5d317)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e33db5f107c5d317)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e33db5f107c5d317)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e33db5f107c5d317)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e33db5f107c5d317)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e33db5f107c5d317)]
    fn reference_e33db5f107c5d317(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e33db5f107c5d317"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7e513dc3d4f60500(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7E513DC3D4F60500,
        GROUP_NAME,
        "count_javascript_ffff_d_d_d_7e513dc3d4f60500"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7e513dc3d4f60500)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7e513dc3d4f60500)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7e513dc3d4f60500)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7e513dc3d4f60500)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7e513dc3d4f60500)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7e513dc3d4f60500)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7e513dc3d4f60500)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7e513dc3d4f60500)]
    #[bench::space_run(args = (8usize), setup = setup_native_7e513dc3d4f60500)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7e513dc3d4f60500)]
    #[bench::alternating(args = (10usize), setup = setup_native_7e513dc3d4f60500)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7e513dc3d4f60500)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7e513dc3d4f60500)]
    fn native_7e513dc3d4f60500(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7e513dc3d4f60500"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7e513dc3d4f60500(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7E513DC3D4F60500,
        GROUP_NAME,
        "count_rust_ffff_d_d_d_7e513dc3d4f60500"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7e513dc3d4f60500)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7e513dc3d4f60500)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7e513dc3d4f60500)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7e513dc3d4f60500)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7e513dc3d4f60500)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7e513dc3d4f60500)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7e513dc3d4f60500)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7e513dc3d4f60500)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7e513dc3d4f60500)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7e513dc3d4f60500)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7e513dc3d4f60500)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7e513dc3d4f60500)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7e513dc3d4f60500)]
    fn rust_7e513dc3d4f60500(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7e513dc3d4f60500"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7e513dc3d4f60500(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7E513DC3D4F60500,
        GROUP_NAME,
        "count_rust_ffff_d_d_d_7e513dc3d4f60500"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7e513dc3d4f60500)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7e513dc3d4f60500)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7e513dc3d4f60500)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7e513dc3d4f60500)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7e513dc3d4f60500)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7e513dc3d4f60500)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7e513dc3d4f60500)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7e513dc3d4f60500)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7e513dc3d4f60500)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7e513dc3d4f60500)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7e513dc3d4f60500)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7e513dc3d4f60500)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7e513dc3d4f60500)]
    fn reference_7e513dc3d4f60500(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7e513dc3d4f60500"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3be6524b2dd9a624(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3BE6524B2DD9A624,
        GROUP_NAME,
        "count_javascript_webdriver_bidi_listening_on_3be6524b2dd9a624"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3be6524b2dd9a624)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3be6524b2dd9a624)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3be6524b2dd9a624)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3be6524b2dd9a624)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3be6524b2dd9a624)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3be6524b2dd9a624)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3be6524b2dd9a624)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3be6524b2dd9a624)]
    #[bench::space_run(args = (8usize), setup = setup_native_3be6524b2dd9a624)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3be6524b2dd9a624)]
    #[bench::alternating(args = (10usize), setup = setup_native_3be6524b2dd9a624)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3be6524b2dd9a624)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3be6524b2dd9a624)]
    fn native_3be6524b2dd9a624(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3be6524b2dd9a624"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3be6524b2dd9a624(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3BE6524B2DD9A624,
        GROUP_NAME,
        "count_rust_webdriver_bidi_listening_on_3be6524b2dd9a624"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3be6524b2dd9a624)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3be6524b2dd9a624)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3be6524b2dd9a624)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3be6524b2dd9a624)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3be6524b2dd9a624)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3be6524b2dd9a624)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3be6524b2dd9a624)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3be6524b2dd9a624)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3be6524b2dd9a624)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3be6524b2dd9a624)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3be6524b2dd9a624)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3be6524b2dd9a624)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3be6524b2dd9a624)]
    fn rust_3be6524b2dd9a624(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3be6524b2dd9a624"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3be6524b2dd9a624(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3BE6524B2DD9A624,
        GROUP_NAME,
        "count_rust_webdriver_bidi_listening_on_3be6524b2dd9a624"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3be6524b2dd9a624)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3be6524b2dd9a624)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3be6524b2dd9a624)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3be6524b2dd9a624)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3be6524b2dd9a624)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3be6524b2dd9a624)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3be6524b2dd9a624)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3be6524b2dd9a624)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3be6524b2dd9a624)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3be6524b2dd9a624)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3be6524b2dd9a624)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3be6524b2dd9a624)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3be6524b2dd9a624)]
    fn reference_3be6524b2dd9a624(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3be6524b2dd9a624"
        );
        std::hint::black_box(result)
    }
    fn setup_native_43a171cc76e02a15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_43A171CC76E02A15,
        GROUP_NAME,
        "count_javascript_debugger_listening_on_ws_43a171cc76e02a15"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_43a171cc76e02a15)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_43a171cc76e02a15)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_43a171cc76e02a15)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_43a171cc76e02a15)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_43a171cc76e02a15)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_43a171cc76e02a15)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_43a171cc76e02a15)]
    #[bench::zero_run(args = (7usize), setup = setup_native_43a171cc76e02a15)]
    #[bench::space_run(args = (8usize), setup = setup_native_43a171cc76e02a15)]
    #[bench::newline_run(args = (9usize), setup = setup_native_43a171cc76e02a15)]
    #[bench::alternating(args = (10usize), setup = setup_native_43a171cc76e02a15)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_43a171cc76e02a15)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_43a171cc76e02a15)]
    fn native_43a171cc76e02a15(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_43a171cc76e02a15"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_43a171cc76e02a15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_43A171CC76E02A15,
        GROUP_NAME,
        "count_rust_debugger_listening_on_ws_43a171cc76e02a15"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_43a171cc76e02a15)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_43a171cc76e02a15)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_43a171cc76e02a15)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_43a171cc76e02a15)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_43a171cc76e02a15)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_43a171cc76e02a15)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_43a171cc76e02a15)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_43a171cc76e02a15)]
    #[bench::space_run(args = (8usize), setup = setup_rust_43a171cc76e02a15)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_43a171cc76e02a15)]
    #[bench::alternating(args = (10usize), setup = setup_rust_43a171cc76e02a15)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_43a171cc76e02a15)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_43a171cc76e02a15)]
    fn rust_43a171cc76e02a15(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_43a171cc76e02a15"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_43a171cc76e02a15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_43A171CC76E02A15,
        GROUP_NAME,
        "count_rust_debugger_listening_on_ws_43a171cc76e02a15"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_43a171cc76e02a15)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_43a171cc76e02a15)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_43a171cc76e02a15)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_43a171cc76e02a15)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_43a171cc76e02a15)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_43a171cc76e02a15)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_43a171cc76e02a15)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_43a171cc76e02a15)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_43a171cc76e02a15)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_43a171cc76e02a15)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_43a171cc76e02a15)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_43a171cc76e02a15)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_43a171cc76e02a15)]
    fn reference_43a171cc76e02a15(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_43a171cc76e02a15"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7b7b4dd3362b6ea4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7B7B4DD3362B6EA4,
        GROUP_NAME,
        "count_javascript_devtools_listening_on_ws_7b7b4dd3362b6ea4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7b7b4dd3362b6ea4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7b7b4dd3362b6ea4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7b7b4dd3362b6ea4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7b7b4dd3362b6ea4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7b7b4dd3362b6ea4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7b7b4dd3362b6ea4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7b7b4dd3362b6ea4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7b7b4dd3362b6ea4)]
    #[bench::space_run(args = (8usize), setup = setup_native_7b7b4dd3362b6ea4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7b7b4dd3362b6ea4)]
    #[bench::alternating(args = (10usize), setup = setup_native_7b7b4dd3362b6ea4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7b7b4dd3362b6ea4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7b7b4dd3362b6ea4)]
    fn native_7b7b4dd3362b6ea4(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7b7b4dd3362b6ea4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b7b4dd3362b6ea4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7B7B4DD3362B6EA4,
        GROUP_NAME,
        "count_rust_devtools_listening_on_ws_7b7b4dd3362b6ea4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7b7b4dd3362b6ea4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b7b4dd3362b6ea4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b7b4dd3362b6ea4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b7b4dd3362b6ea4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b7b4dd3362b6ea4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b7b4dd3362b6ea4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b7b4dd3362b6ea4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b7b4dd3362b6ea4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b7b4dd3362b6ea4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b7b4dd3362b6ea4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b7b4dd3362b6ea4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b7b4dd3362b6ea4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b7b4dd3362b6ea4)]
    fn rust_7b7b4dd3362b6ea4(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b7b4dd3362b6ea4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b7b4dd3362b6ea4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B7B4DD3362B6EA4,
        GROUP_NAME,
        "count_rust_devtools_listening_on_ws_7b7b4dd3362b6ea4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b7b4dd3362b6ea4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b7b4dd3362b6ea4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b7b4dd3362b6ea4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b7b4dd3362b6ea4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b7b4dd3362b6ea4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b7b4dd3362b6ea4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b7b4dd3362b6ea4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b7b4dd3362b6ea4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b7b4dd3362b6ea4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b7b4dd3362b6ea4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b7b4dd3362b6ea4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b7b4dd3362b6ea4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b7b4dd3362b6ea4)]
    fn reference_7b7b4dd3362b6ea4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b7b4dd3362b6ea4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1594da487b5dc2db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1594DA487B5DC2DB,
        GROUP_NAME,
        "count_javascript_linkcontents_1594da487b5dc2db"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1594da487b5dc2db)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1594da487b5dc2db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1594da487b5dc2db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1594da487b5dc2db)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1594da487b5dc2db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1594da487b5dc2db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1594da487b5dc2db)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1594da487b5dc2db)]
    #[bench::space_run(args = (8usize), setup = setup_native_1594da487b5dc2db)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1594da487b5dc2db)]
    #[bench::alternating(args = (10usize), setup = setup_native_1594da487b5dc2db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1594da487b5dc2db)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1594da487b5dc2db)]
    fn native_1594da487b5dc2db(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1594da487b5dc2db"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1594da487b5dc2db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1594DA487B5DC2DB,
        GROUP_NAME,
        "count_rust_linkcontents_1594da487b5dc2db"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1594da487b5dc2db)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1594da487b5dc2db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1594da487b5dc2db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1594da487b5dc2db)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1594da487b5dc2db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1594da487b5dc2db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1594da487b5dc2db)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1594da487b5dc2db)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1594da487b5dc2db)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1594da487b5dc2db)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1594da487b5dc2db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1594da487b5dc2db)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1594da487b5dc2db)]
    fn rust_1594da487b5dc2db(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1594da487b5dc2db"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1594da487b5dc2db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1594DA487B5DC2DB,
        GROUP_NAME,
        "count_rust_linkcontents_1594da487b5dc2db"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1594da487b5dc2db)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1594da487b5dc2db)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1594da487b5dc2db)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1594da487b5dc2db)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1594da487b5dc2db)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1594da487b5dc2db)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1594da487b5dc2db)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1594da487b5dc2db)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1594da487b5dc2db)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1594da487b5dc2db)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1594da487b5dc2db)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1594da487b5dc2db)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1594da487b5dc2db)]
    fn reference_1594da487b5dc2db(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1594da487b5dc2db"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1da96a260e159259(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1DA96A260E159259, GROUP_NAME, "count_rust_r_n_1da96a260e159259")]
    #[bench::empty(args = (0usize), setup = setup_rust_1da96a260e159259)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1da96a260e159259)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1da96a260e159259)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1da96a260e159259)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1da96a260e159259)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1da96a260e159259)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1da96a260e159259)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1da96a260e159259)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1da96a260e159259)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1da96a260e159259)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1da96a260e159259)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1da96a260e159259)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1da96a260e159259)]
    fn rust_1da96a260e159259(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1da96a260e159259"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1da96a260e159259(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1DA96A260E159259,
        GROUP_NAME,
        "count_rust_r_n_1da96a260e159259"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1da96a260e159259)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1da96a260e159259)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1da96a260e159259)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1da96a260e159259)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1da96a260e159259)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1da96a260e159259)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1da96a260e159259)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1da96a260e159259)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1da96a260e159259)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1da96a260e159259)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1da96a260e159259)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1da96a260e159259)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1da96a260e159259)]
    fn reference_1da96a260e159259(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1da96a260e159259"
        );
        std::hint::black_box(result)
    }
    fn setup_native_31b27d8b265f64c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_31B27D8B265F64C8,
        GROUP_NAME,
        "count_javascript_s_31b27d8b265f64c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_31b27d8b265f64c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_31b27d8b265f64c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_31b27d8b265f64c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_31b27d8b265f64c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_31b27d8b265f64c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_31b27d8b265f64c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_31b27d8b265f64c8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_31b27d8b265f64c8)]
    #[bench::space_run(args = (8usize), setup = setup_native_31b27d8b265f64c8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_31b27d8b265f64c8)]
    #[bench::alternating(args = (10usize), setup = setup_native_31b27d8b265f64c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_31b27d8b265f64c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_31b27d8b265f64c8)]
    fn native_31b27d8b265f64c8(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_31b27d8b265f64c8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_31b27d8b265f64c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_31B27D8B265F64C8, GROUP_NAME, "count_rust_s_31b27d8b265f64c8")]
    #[bench::empty(args = (0usize), setup = setup_rust_31b27d8b265f64c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_31b27d8b265f64c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_31b27d8b265f64c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_31b27d8b265f64c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_31b27d8b265f64c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_31b27d8b265f64c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_31b27d8b265f64c8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_31b27d8b265f64c8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_31b27d8b265f64c8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_31b27d8b265f64c8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_31b27d8b265f64c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_31b27d8b265f64c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_31b27d8b265f64c8)]
    fn rust_31b27d8b265f64c8(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_31b27d8b265f64c8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_31b27d8b265f64c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_31B27D8B265F64C8,
        GROUP_NAME,
        "count_rust_s_31b27d8b265f64c8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_31b27d8b265f64c8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_31b27d8b265f64c8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_31b27d8b265f64c8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_31b27d8b265f64c8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_31b27d8b265f64c8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_31b27d8b265f64c8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_31b27d8b265f64c8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_31b27d8b265f64c8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_31b27d8b265f64c8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_31b27d8b265f64c8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_31b27d8b265f64c8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_31b27d8b265f64c8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_31b27d8b265f64c8)]
    fn reference_31b27d8b265f64c8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_31b27d8b265f64c8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_769084f599443bbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_769084F599443BBD,
        GROUP_NAME,
        "count_javascript_no_769084f599443bbd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_769084f599443bbd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_769084f599443bbd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_769084f599443bbd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_769084f599443bbd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_769084f599443bbd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_769084f599443bbd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_769084f599443bbd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_769084f599443bbd)]
    #[bench::space_run(args = (8usize), setup = setup_native_769084f599443bbd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_769084f599443bbd)]
    #[bench::alternating(args = (10usize), setup = setup_native_769084f599443bbd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_769084f599443bbd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_769084f599443bbd)]
    fn native_769084f599443bbd(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_769084f599443bbd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_769084f599443bbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_769084F599443BBD, GROUP_NAME, "count_rust_no_769084f599443bbd")]
    #[bench::empty(args = (0usize), setup = setup_rust_769084f599443bbd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_769084f599443bbd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_769084f599443bbd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_769084f599443bbd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_769084f599443bbd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_769084f599443bbd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_769084f599443bbd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_769084f599443bbd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_769084f599443bbd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_769084f599443bbd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_769084f599443bbd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_769084f599443bbd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_769084f599443bbd)]
    fn rust_769084f599443bbd(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_769084f599443bbd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_769084f599443bbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_769084F599443BBD,
        GROUP_NAME,
        "count_rust_no_769084f599443bbd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_769084f599443bbd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_769084f599443bbd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_769084f599443bbd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_769084f599443bbd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_769084f599443bbd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_769084f599443bbd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_769084f599443bbd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_769084f599443bbd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_769084f599443bbd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_769084f599443bbd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_769084f599443bbd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_769084f599443bbd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_769084f599443bbd)]
    fn reference_769084f599443bbd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_769084f599443bbd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a82d7bf1624ea289(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A82D7BF1624EA289,
        GROUP_NAME,
        "count_javascript_pattern_a82d7bf1624ea289"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a82d7bf1624ea289)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a82d7bf1624ea289)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a82d7bf1624ea289)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a82d7bf1624ea289)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a82d7bf1624ea289)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a82d7bf1624ea289)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a82d7bf1624ea289)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a82d7bf1624ea289)]
    #[bench::space_run(args = (8usize), setup = setup_native_a82d7bf1624ea289)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a82d7bf1624ea289)]
    #[bench::alternating(args = (10usize), setup = setup_native_a82d7bf1624ea289)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a82d7bf1624ea289)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a82d7bf1624ea289)]
    fn native_a82d7bf1624ea289(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a82d7bf1624ea289"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a82d7bf1624ea289(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A82D7BF1624EA289,
        GROUP_NAME,
        "count_rust_pattern_a82d7bf1624ea289"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a82d7bf1624ea289)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a82d7bf1624ea289)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a82d7bf1624ea289)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a82d7bf1624ea289)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a82d7bf1624ea289)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a82d7bf1624ea289)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a82d7bf1624ea289)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a82d7bf1624ea289)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a82d7bf1624ea289)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a82d7bf1624ea289)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a82d7bf1624ea289)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a82d7bf1624ea289)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a82d7bf1624ea289)]
    fn rust_a82d7bf1624ea289(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a82d7bf1624ea289"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a82d7bf1624ea289(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A82D7BF1624EA289,
        GROUP_NAME,
        "count_rust_pattern_a82d7bf1624ea289"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a82d7bf1624ea289)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a82d7bf1624ea289)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a82d7bf1624ea289)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a82d7bf1624ea289)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a82d7bf1624ea289)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a82d7bf1624ea289)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a82d7bf1624ea289)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a82d7bf1624ea289)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a82d7bf1624ea289)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a82d7bf1624ea289)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a82d7bf1624ea289)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a82d7bf1624ea289)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a82d7bf1624ea289)]
    fn reference_a82d7bf1624ea289(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a82d7bf1624ea289"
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
                criterion::BenchmarkId::new(NATIVE_228FD63BD59B44F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_228fd63bd59b44f6(regime);
                    bencher.iter(|| native_228fd63bd59b44f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_228FD63BD59B44F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_228fd63bd59b44f6(regime);
                    bencher.iter(|| rust_228fd63bd59b44f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_228FD63BD59B44F6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_228fd63bd59b44f6(regime);
                    bencher.iter(|| reference_228fd63bd59b44f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_97CBE8E3294B89C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_97cbe8e3294b89c9(regime);
                    bencher.iter(|| native_97cbe8e3294b89c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_97CBE8E3294B89C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_97cbe8e3294b89c9(regime);
                    bencher.iter(|| rust_97cbe8e3294b89c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_97CBE8E3294B89C9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_97cbe8e3294b89c9(regime);
                    bencher.iter(|| reference_97cbe8e3294b89c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_765F2BF703CD3F53.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_765f2bf703cd3f53(regime);
                    bencher.iter(|| native_765f2bf703cd3f53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_765F2BF703CD3F53.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_765f2bf703cd3f53(regime);
                    bencher.iter(|| rust_765f2bf703cd3f53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_765F2BF703CD3F53.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_765f2bf703cd3f53(regime);
                    bencher.iter(|| reference_765f2bf703cd3f53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_76AE935080C8B5DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_76ae935080c8b5dd(regime);
                    bencher.iter(|| native_76ae935080c8b5dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_76AE935080C8B5DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_76ae935080c8b5dd(regime);
                    bencher.iter(|| rust_76ae935080c8b5dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_76AE935080C8B5DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_76ae935080c8b5dd(regime);
                    bencher.iter(|| reference_76ae935080c8b5dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_13FB113FC3DC98FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_13fb113fc3dc98fd(regime);
                    bencher.iter(|| native_13fb113fc3dc98fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_13FB113FC3DC98FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_13fb113fc3dc98fd(regime);
                    bencher.iter(|| rust_13fb113fc3dc98fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_13FB113FC3DC98FD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_13fb113fc3dc98fd(regime);
                    bencher.iter(|| reference_13fb113fc3dc98fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_539A262C5F7F5224.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_539a262c5f7f5224(regime);
                    bencher.iter(|| native_539a262c5f7f5224(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_539A262C5F7F5224.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_539a262c5f7f5224(regime);
                    bencher.iter(|| rust_539a262c5f7f5224(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_539A262C5F7F5224.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_539a262c5f7f5224(regime);
                    bencher.iter(|| reference_539a262c5f7f5224(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E50703175BDC3248.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e50703175bdc3248(regime);
                    bencher.iter(|| native_e50703175bdc3248(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E50703175BDC3248.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e50703175bdc3248(regime);
                    bencher.iter(|| rust_e50703175bdc3248(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E50703175BDC3248.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e50703175bdc3248(regime);
                    bencher.iter(|| reference_e50703175bdc3248(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1AE00E99600D3C2A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1ae00e99600d3c2a(regime);
                    bencher.iter(|| native_1ae00e99600d3c2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1AE00E99600D3C2A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1ae00e99600d3c2a(regime);
                    bencher.iter(|| rust_1ae00e99600d3c2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1AE00E99600D3C2A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1ae00e99600d3c2a(regime);
                    bencher.iter(|| reference_1ae00e99600d3c2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_40E3203DB89FB78D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_40e3203db89fb78d(regime);
                    bencher.iter(|| native_40e3203db89fb78d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_40E3203DB89FB78D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_40e3203db89fb78d(regime);
                    bencher.iter(|| rust_40e3203db89fb78d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_40E3203DB89FB78D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_40e3203db89fb78d(regime);
                    bencher.iter(|| reference_40e3203db89fb78d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D7F6DAAF5D8B1645.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d7f6daaf5d8b1645(regime);
                    bencher.iter(|| native_d7f6daaf5d8b1645(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D7F6DAAF5D8B1645.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d7f6daaf5d8b1645(regime);
                    bencher.iter(|| rust_d7f6daaf5d8b1645(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D7F6DAAF5D8B1645.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d7f6daaf5d8b1645(regime);
                    bencher.iter(|| reference_d7f6daaf5d8b1645(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6DF43FC46C8480CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6df43fc46c8480cf(regime);
                    bencher.iter(|| native_6df43fc46c8480cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6DF43FC46C8480CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6df43fc46c8480cf(regime);
                    bencher.iter(|| rust_6df43fc46c8480cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6DF43FC46C8480CF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6df43fc46c8480cf(regime);
                    bencher.iter(|| reference_6df43fc46c8480cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_593C39A26E12E91A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_593c39a26e12e91a(regime);
                    bencher.iter(|| native_593c39a26e12e91a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_593C39A26E12E91A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_593c39a26e12e91a(regime);
                    bencher.iter(|| rust_593c39a26e12e91a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_593C39A26E12E91A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_593c39a26e12e91a(regime);
                    bencher.iter(|| reference_593c39a26e12e91a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5268AEBC9FB3A57C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5268aebc9fb3a57c(regime);
                    bencher.iter(|| rust_5268aebc9fb3a57c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5268AEBC9FB3A57C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5268aebc9fb3a57c(regime);
                    bencher.iter(|| reference_5268aebc9fb3a57c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_545E6B64FF8D528D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_545e6b64ff8d528d(regime);
                    bencher.iter(|| rust_545e6b64ff8d528d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_545E6B64FF8D528D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_545e6b64ff8d528d(regime);
                    bencher.iter(|| reference_545e6b64ff8d528d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5527F1997D77E067.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5527f1997d77e067(regime);
                    bencher.iter(|| rust_5527f1997d77e067(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5527F1997D77E067.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5527f1997d77e067(regime);
                    bencher.iter(|| reference_5527f1997d77e067(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AD7BCBFB6EE97736.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ad7bcbfb6ee97736(regime);
                    bencher.iter(|| rust_ad7bcbfb6ee97736(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD7BCBFB6EE97736.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad7bcbfb6ee97736(regime);
                    bencher.iter(|| reference_ad7bcbfb6ee97736(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E83326F8363CAB33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e83326f8363cab33(regime);
                    bencher.iter(|| rust_e83326f8363cab33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E83326F8363CAB33.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e83326f8363cab33(regime);
                    bencher.iter(|| reference_e83326f8363cab33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D908F215F9DAB426.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d908f215f9dab426(regime);
                    bencher.iter(|| native_d908f215f9dab426(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D908F215F9DAB426.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d908f215f9dab426(regime);
                    bencher.iter(|| rust_d908f215f9dab426(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D908F215F9DAB426.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d908f215f9dab426(regime);
                    bencher.iter(|| reference_d908f215f9dab426(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3D928833C1194680.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3d928833c1194680(regime);
                    bencher.iter(|| native_3d928833c1194680(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3D928833C1194680.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3d928833c1194680(regime);
                    bencher.iter(|| rust_3d928833c1194680(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3D928833C1194680.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3d928833c1194680(regime);
                    bencher.iter(|| reference_3d928833c1194680(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_29E75BD2142A2739.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_29e75bd2142a2739(regime);
                    bencher.iter(|| native_29e75bd2142a2739(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_29E75BD2142A2739.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_29e75bd2142a2739(regime);
                    bencher.iter(|| rust_29e75bd2142a2739(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_29E75BD2142A2739.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_29e75bd2142a2739(regime);
                    bencher.iter(|| reference_29e75bd2142a2739(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B11BCE9BFC307E4B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b11bce9bfc307e4b(regime);
                    bencher.iter(|| native_b11bce9bfc307e4b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B11BCE9BFC307E4B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b11bce9bfc307e4b(regime);
                    bencher.iter(|| rust_b11bce9bfc307e4b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B11BCE9BFC307E4B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b11bce9bfc307e4b(regime);
                    bencher.iter(|| reference_b11bce9bfc307e4b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3EE54CB744B1D96F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3ee54cb744b1d96f(regime);
                    bencher.iter(|| rust_3ee54cb744b1d96f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3EE54CB744B1D96F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3ee54cb744b1d96f(regime);
                    bencher.iter(|| reference_3ee54cb744b1d96f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E33DB5F107C5D317.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e33db5f107c5d317(regime);
                    bencher.iter(|| native_e33db5f107c5d317(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E33DB5F107C5D317.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e33db5f107c5d317(regime);
                    bencher.iter(|| rust_e33db5f107c5d317(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E33DB5F107C5D317.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e33db5f107c5d317(regime);
                    bencher.iter(|| reference_e33db5f107c5d317(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7E513DC3D4F60500.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7e513dc3d4f60500(regime);
                    bencher.iter(|| native_7e513dc3d4f60500(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7E513DC3D4F60500.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7e513dc3d4f60500(regime);
                    bencher.iter(|| rust_7e513dc3d4f60500(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7E513DC3D4F60500.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7e513dc3d4f60500(regime);
                    bencher.iter(|| reference_7e513dc3d4f60500(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3BE6524B2DD9A624.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3be6524b2dd9a624(regime);
                    bencher.iter(|| native_3be6524b2dd9a624(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3BE6524B2DD9A624.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3be6524b2dd9a624(regime);
                    bencher.iter(|| rust_3be6524b2dd9a624(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3BE6524B2DD9A624.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3be6524b2dd9a624(regime);
                    bencher.iter(|| reference_3be6524b2dd9a624(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_43A171CC76E02A15.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_43a171cc76e02a15(regime);
                    bencher.iter(|| native_43a171cc76e02a15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_43A171CC76E02A15.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_43a171cc76e02a15(regime);
                    bencher.iter(|| rust_43a171cc76e02a15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_43A171CC76E02A15.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_43a171cc76e02a15(regime);
                    bencher.iter(|| reference_43a171cc76e02a15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7B7B4DD3362B6EA4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7b7b4dd3362b6ea4(regime);
                    bencher.iter(|| native_7b7b4dd3362b6ea4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B7B4DD3362B6EA4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b7b4dd3362b6ea4(regime);
                    bencher.iter(|| rust_7b7b4dd3362b6ea4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B7B4DD3362B6EA4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b7b4dd3362b6ea4(regime);
                    bencher.iter(|| reference_7b7b4dd3362b6ea4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1594DA487B5DC2DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1594da487b5dc2db(regime);
                    bencher.iter(|| native_1594da487b5dc2db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1594DA487B5DC2DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1594da487b5dc2db(regime);
                    bencher.iter(|| rust_1594da487b5dc2db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1594DA487B5DC2DB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1594da487b5dc2db(regime);
                    bencher.iter(|| reference_1594da487b5dc2db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1DA96A260E159259.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1da96a260e159259(regime);
                    bencher.iter(|| rust_1da96a260e159259(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1DA96A260E159259.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1da96a260e159259(regime);
                    bencher.iter(|| reference_1da96a260e159259(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_31B27D8B265F64C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_31b27d8b265f64c8(regime);
                    bencher.iter(|| native_31b27d8b265f64c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_31B27D8B265F64C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_31b27d8b265f64c8(regime);
                    bencher.iter(|| rust_31b27d8b265f64c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_31B27D8B265F64C8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_31b27d8b265f64c8(regime);
                    bencher.iter(|| reference_31b27d8b265f64c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_769084F599443BBD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_769084f599443bbd(regime);
                    bencher.iter(|| native_769084f599443bbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_769084F599443BBD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_769084f599443bbd(regime);
                    bencher.iter(|| rust_769084f599443bbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_769084F599443BBD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_769084f599443bbd(regime);
                    bencher.iter(|| reference_769084f599443bbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A82D7BF1624EA289.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a82d7bf1624ea289(regime);
                    bencher.iter(|| native_a82d7bf1624ea289(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A82D7BF1624EA289.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a82d7bf1624ea289(regime);
                    bencher.iter(|| rust_a82d7bf1624ea289(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A82D7BF1624EA289.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a82d7bf1624ea289(regime);
                    bencher.iter(|| reference_a82d7bf1624ea289(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_228FD63BD59B44F6 , RUST_228FD63BD59B44F6 , REFERENCE_228FD63BD59B44F6 , NATIVE_97CBE8E3294B89C9 , RUST_97CBE8E3294B89C9 , REFERENCE_97CBE8E3294B89C9 , NATIVE_765F2BF703CD3F53 , RUST_765F2BF703CD3F53 , REFERENCE_765F2BF703CD3F53 , NATIVE_76AE935080C8B5DD , RUST_76AE935080C8B5DD , REFERENCE_76AE935080C8B5DD , NATIVE_13FB113FC3DC98FD , RUST_13FB113FC3DC98FD , REFERENCE_13FB113FC3DC98FD , NATIVE_539A262C5F7F5224 , RUST_539A262C5F7F5224 , REFERENCE_539A262C5F7F5224 , NATIVE_E50703175BDC3248 , RUST_E50703175BDC3248 , REFERENCE_E50703175BDC3248 , NATIVE_1AE00E99600D3C2A , RUST_1AE00E99600D3C2A , REFERENCE_1AE00E99600D3C2A , NATIVE_40E3203DB89FB78D , RUST_40E3203DB89FB78D , REFERENCE_40E3203DB89FB78D , NATIVE_D7F6DAAF5D8B1645 , RUST_D7F6DAAF5D8B1645 , REFERENCE_D7F6DAAF5D8B1645 , NATIVE_6DF43FC46C8480CF , RUST_6DF43FC46C8480CF , REFERENCE_6DF43FC46C8480CF , NATIVE_593C39A26E12E91A , RUST_593C39A26E12E91A , REFERENCE_593C39A26E12E91A , RUST_5268AEBC9FB3A57C , REFERENCE_5268AEBC9FB3A57C , RUST_545E6B64FF8D528D , REFERENCE_545E6B64FF8D528D , RUST_5527F1997D77E067 , REFERENCE_5527F1997D77E067 , RUST_AD7BCBFB6EE97736 , REFERENCE_AD7BCBFB6EE97736 , RUST_E83326F8363CAB33 , REFERENCE_E83326F8363CAB33 , NATIVE_D908F215F9DAB426 , RUST_D908F215F9DAB426 , REFERENCE_D908F215F9DAB426 , NATIVE_3D928833C1194680 , RUST_3D928833C1194680 , REFERENCE_3D928833C1194680 , NATIVE_29E75BD2142A2739 , RUST_29E75BD2142A2739 , REFERENCE_29E75BD2142A2739 , NATIVE_B11BCE9BFC307E4B , RUST_B11BCE9BFC307E4B , REFERENCE_B11BCE9BFC307E4B , RUST_3EE54CB744B1D96F , REFERENCE_3EE54CB744B1D96F , NATIVE_E33DB5F107C5D317 , RUST_E33DB5F107C5D317 , REFERENCE_E33DB5F107C5D317 , NATIVE_7E513DC3D4F60500 , RUST_7E513DC3D4F60500 , REFERENCE_7E513DC3D4F60500 , NATIVE_3BE6524B2DD9A624 , RUST_3BE6524B2DD9A624 , REFERENCE_3BE6524B2DD9A624 , NATIVE_43A171CC76E02A15 , RUST_43A171CC76E02A15 , REFERENCE_43A171CC76E02A15 , NATIVE_7B7B4DD3362B6EA4 , RUST_7B7B4DD3362B6EA4 , REFERENCE_7B7B4DD3362B6EA4 , NATIVE_1594DA487B5DC2DB , RUST_1594DA487B5DC2DB , REFERENCE_1594DA487B5DC2DB , RUST_1DA96A260E159259 , REFERENCE_1DA96A260E159259 , NATIVE_31B27D8B265F64C8 , RUST_31B27D8B265F64C8 , REFERENCE_31B27D8B265F64C8 , NATIVE_769084F599443BBD , RUST_769084F599443BBD , REFERENCE_769084F599443BBD , NATIVE_A82D7BF1624EA289 , RUST_A82D7BF1624EA289 , REFERENCE_A82D7BF1624EA289] , } , } ,);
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
