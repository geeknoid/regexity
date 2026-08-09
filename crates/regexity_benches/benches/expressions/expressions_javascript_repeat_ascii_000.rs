//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_repeat_ascii_000";
regexity::regex!(Native0, "(\\r?\\n)", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(\\r?\\n)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "([\\t\\n ]+)", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "([\\t\\n ]+)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "([a-z]+)", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "([a-z]+)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "([a-f0-9]{64})", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "([a-f0-9]{64})", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "( +)\\n", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "( +)\\n", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "([ \\t]*)<\\/head>", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "([ \\t]*)<\\/head>", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "([ \\t]*)<\\/body>", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "([ \\t]*)<\\/body>", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "((?:\\\\\\\\)*)\\\\`", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "((?:\\\\\\\\)*)\\\\`", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(\\\\*)`", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(\\\\*)`", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "[.\\-_/]+([a-zA-Z])", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "[.\\-_/]+([a-zA-Z])", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "[\\t\\n\\f\\r ]*([,;=])[\\t\\n\\f\\r ]*",
    dialect = JavaScript
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "[\\t\\n\\f\\r ]*([,;=])[\\t\\n\\f\\r ]*",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "[ \\t]*\\r?\\n[ \\t\\r\\n]*",
    dialect = JavaScript
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "[ \\t]*\\r?\\n[ \\t\\r\\n]*", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "[a-zA-Z-]*:", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "[a-zA-Z-]*:", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, " *, *", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, " *, *", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "(\\\\)?\\\\n", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "(\\\\)?\\\\n", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "[~^$*|]?=", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "[~^$*|]?=", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "['\"]?autoprefixer['\"]?: ?\\{\\}",
    dialect = JavaScript
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "['\"]?autoprefixer['\"]?: ?\\{\\}", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "['\"]?tailwindcss['\"]?: ?\\{\\}",
    dialect = JavaScript
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "['\"]?tailwindcss['\"]?: ?\\{\\}", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "['\"]?postcss-import['\"]?: ?\\{\\}",
    dialect = JavaScript
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "['\"]?postcss-import['\"]?: ?\\{\\}",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "[-_./]?astro(?:js)?[-_.]?", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "[-_./]?astro(?:js)?[-_.]?", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\\\?[\"`]", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\\\?[\"`]", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\r?\\n", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\r?\\n", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, ",? & ", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, ",? & ", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\.{0,1}\\/", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\.{0,1}\\/", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "return (new THREE\\.[a-zA-Z]+Geometry)",
    dialect = JavaScript
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "return (new THREE\\.[a-zA-Z]+Geometry)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "debug-digest-([a-f0-9]+)", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "debug-digest-([a-f0-9]+)", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "__WEBPACK_HTML_CHUNK_URL__([0-9a-f]+)__([a-z]+)__END__",
    dialect = JavaScript
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "__WEBPACK_HTML_CHUNK_URL__([0-9a-f]+)__([a-z]+)__END__",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "fingerprint: \"([0-9A-F]+)\"",
    dialect = JavaScript
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "fingerprint: \"([0-9A-F]+)\"", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "__WEBPACK_HTML_PAGE_URL__([0-9a-f]+)__END__",
    dialect = JavaScript
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "__WEBPACK_HTML_PAGE_URL__([0-9a-f]+)__END__",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "__WEBPACK_HTML_ASSET_URL__([0-9a-f]+)__END__",
    dialect = JavaScript
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "__WEBPACK_HTML_ASSET_URL__([0-9a-f]+)__END__",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "fingerprint: '([0-9A-F]+)'", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "fingerprint: '([0-9A-F]+)'", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "<([a-z-]+)>", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "<([a-z-]+)>", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2810usize,
        id: "7bdb88a10fc610bf",
        pattern: "(\\r?\\n)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/shared/src/codeframe.ts",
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
        index: 2432usize,
        id: "33c7737ef936fcd5",
        pattern: "([\\t\\n ]+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-markdown/utilities.js",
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
        index: 2563usize,
        id: "6de747e34e53607b",
        pattern: "([a-z]+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-upgrade/src/codemods/template/migrate-prefix.ts",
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
        index: 2536usize,
        id: "a6b2a3a6ffc5f24a",
        pattern: "([a-f0-9]{64})",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/engine/runtime/deno-resolver/src/index.ts",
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
        index: 492usize,
        id: "0da025c3061e6573",
        pattern: "( +)\\n",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/generate_types/index.js",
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
        index: 2274usize,
        id: "2645dd3ef0e4e3ed",
        pattern: "([ \\t]*)<\\/head>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/html.ts",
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
        index: 2273usize,
        id: "828e812ec091fa87",
        pattern: "([ \\t]*)<\\/body>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/html.ts",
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
        index: 559usize,
        id: "2f350da4050bdbbe",
        pattern: "((?:\\\\\\\\)*)\\\\`",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-js/embed/markdown.js",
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
        index: 2698usize,
        id: "5e0a369de9af55be",
        pattern: "(\\\\*)`",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-js/print/template-literal.js",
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
        index: 5460usize,
        id: "5aa51326569b8262",
        pattern: "[.\\-_/]+([a-zA-Z])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/cli/add/index.ts",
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
        index: 5751usize,
        id: "37756e407d4c867a",
        pattern: "[\\t\\n\\f\\r ]*([,;=])[\\t\\n\\f\\r ]*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/html/syntax.js",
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
        index: 5311usize,
        id: "9952e7ef137c745a",
        pattern: "[ \\t]*\\r?\\n[ \\t\\r\\n]*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/src/ast/nodes/JSXText.ts",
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
        index: 6146usize,
        id: "6a49b89eb0e90904",
        pattern: "[a-zA-Z-]*:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/migrate/index.js",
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
        index: 133usize,
        id: "930b632a7eea7243",
        pattern: " *, *",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/installing/commands/src/import/yarnUtil.ts",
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
        index: 2694usize,
        id: "c4142308b245a943",
        pattern: "(\\\\)?\\\\n",
        engine: "ECMAScript RegExp",
        url: "https://github.com/socketio/socket.io/blob/ae7fb46e08c5ed964b4a1ea8b1703e816511598e/packages/engine.io/lib/transports/polling-jsonp.ts",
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
        index: 6224usize,
        id: "f2660ed3b5acf367",
        pattern: "[~^$*|]?=",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/1-parse/read/style.js",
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
        index: 5375usize,
        id: "05f02a58c5bdd802",
        pattern: "['\"]?autoprefixer['\"]?: ?\\{\\}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-upgrade/src/codemods/config/migrate-postcss.ts",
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
        index: 5377usize,
        id: "0d9c7fdcdd1010a3",
        pattern: "['\"]?tailwindcss['\"]?: ?\\{\\}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-upgrade/src/codemods/config/migrate-postcss.ts",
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
        index: 5376usize,
        id: "32b18e2caee932fb",
        pattern: "['\"]?postcss-import['\"]?: ?\\{\\}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-upgrade/src/codemods/config/migrate-postcss.ts",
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
        index: 5439usize,
        id: "f3dbf2775df6cfe3",
        pattern: "[-_./]?astro(?:js)?[-_.]?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/cli/add/index.ts",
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
        index: 7502usize,
        id: "f7bfacb58fa02098",
        pattern: "\\\\?[\"`]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 8130usize,
        id: "05bfbd54172aa48a",
        pattern: "\\r?\\n",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/serialize.js",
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
        index: 3273usize,
        id: "357cf889dbb55a02",
        pattern: ",? & ",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lodash.js",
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
        index: 6794usize,
        id: "c082850c8f4245ef",
        pattern: "\\.{0,1}\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-pack/sources/packUtils.ts",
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
        index: 13706usize,
        id: "eec7eb96283f9039",
        pattern: "return (new THREE\\.[a-zA-Z]+Geometry)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/threejs-primitives.js",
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
        index: 13193usize,
        id: "89bf1fe2bc67f648",
        pattern: "debug-digest-([a-f0-9]+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/decode-debug-hash.js",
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
        index: 13009usize,
        id: "4a983c1329de0233",
        pattern: "__WEBPACK_HTML_CHUNK_URL__([0-9a-f]+)__([a-z]+)__END__",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/html/HtmlGenerator.js",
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
        index: 13287usize,
        id: "1aa432c9ebd9fd95",
        pattern: "fingerprint: \"([0-9A-F]+)\"",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/crypto/shasums-file/scripts/update-node-release-keys.mjs",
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
        index: 13012usize,
        id: "265d4ed7558a438b",
        pattern: "__WEBPACK_HTML_PAGE_URL__([0-9a-f]+)__END__",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/html/HtmlGenerator.js",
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
        index: 13008usize,
        id: "2e200595df3d4db2",
        pattern: "__WEBPACK_HTML_ASSET_URL__([0-9a-f]+)__END__",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/html/HtmlGenerator.js",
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
        index: 13288usize,
        id: "aad8633f029eb085",
        pattern: "fingerprint: '([0-9A-F]+)'",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/crypto/shasums-file/scripts/update-node-release-keys.mjs",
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
        index: 4257usize,
        id: "becaaf002ac97c76",
        pattern: "<([a-z-]+)>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-css-data.js",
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
    fn setup_rust_7bdb88a10fc610bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7BDB88A10FC610BF, GROUP_NAME, "count_rust_r_n_7bdb88a10fc610bf")]
    #[bench::empty(args = (0usize), setup = setup_rust_7bdb88a10fc610bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7bdb88a10fc610bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7bdb88a10fc610bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7bdb88a10fc610bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7bdb88a10fc610bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7bdb88a10fc610bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7bdb88a10fc610bf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7bdb88a10fc610bf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7bdb88a10fc610bf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7bdb88a10fc610bf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7bdb88a10fc610bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7bdb88a10fc610bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7bdb88a10fc610bf)]
    fn rust_7bdb88a10fc610bf(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7bdb88a10fc610bf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7bdb88a10fc610bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7BDB88A10FC610BF,
        GROUP_NAME,
        "count_rust_r_n_7bdb88a10fc610bf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7bdb88a10fc610bf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7bdb88a10fc610bf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7bdb88a10fc610bf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7bdb88a10fc610bf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7bdb88a10fc610bf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7bdb88a10fc610bf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7bdb88a10fc610bf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7bdb88a10fc610bf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7bdb88a10fc610bf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7bdb88a10fc610bf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7bdb88a10fc610bf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7bdb88a10fc610bf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7bdb88a10fc610bf)]
    fn reference_7bdb88a10fc610bf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7bdb88a10fc610bf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_33c7737ef936fcd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_33C7737EF936FCD5, GROUP_NAME, "count_rust_t_n_33c7737ef936fcd5")]
    #[bench::empty(args = (0usize), setup = setup_rust_33c7737ef936fcd5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_33c7737ef936fcd5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_33c7737ef936fcd5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_33c7737ef936fcd5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_33c7737ef936fcd5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_33c7737ef936fcd5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_33c7737ef936fcd5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_33c7737ef936fcd5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_33c7737ef936fcd5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_33c7737ef936fcd5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_33c7737ef936fcd5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_33c7737ef936fcd5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_33c7737ef936fcd5)]
    fn rust_33c7737ef936fcd5(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_33c7737ef936fcd5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_33c7737ef936fcd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_33C7737EF936FCD5,
        GROUP_NAME,
        "count_rust_t_n_33c7737ef936fcd5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_33c7737ef936fcd5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_33c7737ef936fcd5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_33c7737ef936fcd5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_33c7737ef936fcd5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_33c7737ef936fcd5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_33c7737ef936fcd5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_33c7737ef936fcd5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_33c7737ef936fcd5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_33c7737ef936fcd5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_33c7737ef936fcd5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_33c7737ef936fcd5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_33c7737ef936fcd5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_33c7737ef936fcd5)]
    fn reference_33c7737ef936fcd5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_33c7737ef936fcd5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6de747e34e53607b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6DE747E34E53607B, GROUP_NAME, "count_rust_a_z_6de747e34e53607b")]
    #[bench::empty(args = (0usize), setup = setup_rust_6de747e34e53607b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6de747e34e53607b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6de747e34e53607b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6de747e34e53607b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6de747e34e53607b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6de747e34e53607b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6de747e34e53607b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6de747e34e53607b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6de747e34e53607b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6de747e34e53607b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6de747e34e53607b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6de747e34e53607b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6de747e34e53607b)]
    fn rust_6de747e34e53607b(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6de747e34e53607b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6de747e34e53607b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6DE747E34E53607B,
        GROUP_NAME,
        "count_rust_a_z_6de747e34e53607b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6de747e34e53607b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6de747e34e53607b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6de747e34e53607b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6de747e34e53607b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6de747e34e53607b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6de747e34e53607b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6de747e34e53607b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6de747e34e53607b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6de747e34e53607b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6de747e34e53607b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6de747e34e53607b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6de747e34e53607b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6de747e34e53607b)]
    fn reference_6de747e34e53607b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6de747e34e53607b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a6b2a3a6ffc5f24a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A6B2A3A6FFC5F24A,
        GROUP_NAME,
        "count_rust_a_f0_9_64_a6b2a3a6ffc5f24a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a6b2a3a6ffc5f24a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a6b2a3a6ffc5f24a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a6b2a3a6ffc5f24a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a6b2a3a6ffc5f24a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a6b2a3a6ffc5f24a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a6b2a3a6ffc5f24a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a6b2a3a6ffc5f24a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a6b2a3a6ffc5f24a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a6b2a3a6ffc5f24a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a6b2a3a6ffc5f24a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a6b2a3a6ffc5f24a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a6b2a3a6ffc5f24a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a6b2a3a6ffc5f24a)]
    fn rust_a6b2a3a6ffc5f24a(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a6b2a3a6ffc5f24a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a6b2a3a6ffc5f24a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A6B2A3A6FFC5F24A,
        GROUP_NAME,
        "count_rust_a_f0_9_64_a6b2a3a6ffc5f24a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a6b2a3a6ffc5f24a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a6b2a3a6ffc5f24a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a6b2a3a6ffc5f24a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a6b2a3a6ffc5f24a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a6b2a3a6ffc5f24a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a6b2a3a6ffc5f24a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a6b2a3a6ffc5f24a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a6b2a3a6ffc5f24a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a6b2a3a6ffc5f24a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a6b2a3a6ffc5f24a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a6b2a3a6ffc5f24a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a6b2a3a6ffc5f24a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a6b2a3a6ffc5f24a)]
    fn reference_a6b2a3a6ffc5f24a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a6b2a3a6ffc5f24a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0da025c3061e6573(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0DA025C3061E6573, GROUP_NAME, "count_rust_n_0da025c3061e6573")]
    #[bench::empty(args = (0usize), setup = setup_rust_0da025c3061e6573)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0da025c3061e6573)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0da025c3061e6573)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0da025c3061e6573)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0da025c3061e6573)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0da025c3061e6573)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0da025c3061e6573)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0da025c3061e6573)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0da025c3061e6573)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0da025c3061e6573)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0da025c3061e6573)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0da025c3061e6573)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0da025c3061e6573)]
    fn rust_0da025c3061e6573(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0da025c3061e6573"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0da025c3061e6573(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0DA025C3061E6573,
        GROUP_NAME,
        "count_rust_n_0da025c3061e6573"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0da025c3061e6573)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0da025c3061e6573)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0da025c3061e6573)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0da025c3061e6573)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0da025c3061e6573)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0da025c3061e6573)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0da025c3061e6573)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0da025c3061e6573)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0da025c3061e6573)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0da025c3061e6573)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0da025c3061e6573)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0da025c3061e6573)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0da025c3061e6573)]
    fn reference_0da025c3061e6573(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0da025c3061e6573"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2645dd3ef0e4e3ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2645DD3EF0E4E3ED,
        GROUP_NAME,
        "count_rust_t_head_2645dd3ef0e4e3ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2645dd3ef0e4e3ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2645dd3ef0e4e3ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2645dd3ef0e4e3ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2645dd3ef0e4e3ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2645dd3ef0e4e3ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2645dd3ef0e4e3ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2645dd3ef0e4e3ed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2645dd3ef0e4e3ed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2645dd3ef0e4e3ed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2645dd3ef0e4e3ed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2645dd3ef0e4e3ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2645dd3ef0e4e3ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2645dd3ef0e4e3ed)]
    fn rust_2645dd3ef0e4e3ed(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2645dd3ef0e4e3ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2645dd3ef0e4e3ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2645DD3EF0E4E3ED,
        GROUP_NAME,
        "count_rust_t_head_2645dd3ef0e4e3ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2645dd3ef0e4e3ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2645dd3ef0e4e3ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2645dd3ef0e4e3ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2645dd3ef0e4e3ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2645dd3ef0e4e3ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2645dd3ef0e4e3ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2645dd3ef0e4e3ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2645dd3ef0e4e3ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2645dd3ef0e4e3ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2645dd3ef0e4e3ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2645dd3ef0e4e3ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2645dd3ef0e4e3ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2645dd3ef0e4e3ed)]
    fn reference_2645dd3ef0e4e3ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2645dd3ef0e4e3ed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_828e812ec091fa87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_828E812EC091FA87,
        GROUP_NAME,
        "count_rust_t_body_828e812ec091fa87"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_828e812ec091fa87)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_828e812ec091fa87)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_828e812ec091fa87)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_828e812ec091fa87)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_828e812ec091fa87)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_828e812ec091fa87)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_828e812ec091fa87)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_828e812ec091fa87)]
    #[bench::space_run(args = (8usize), setup = setup_rust_828e812ec091fa87)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_828e812ec091fa87)]
    #[bench::alternating(args = (10usize), setup = setup_rust_828e812ec091fa87)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_828e812ec091fa87)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_828e812ec091fa87)]
    fn rust_828e812ec091fa87(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_828e812ec091fa87"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_828e812ec091fa87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_828E812EC091FA87,
        GROUP_NAME,
        "count_rust_t_body_828e812ec091fa87"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_828e812ec091fa87)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_828e812ec091fa87)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_828e812ec091fa87)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_828e812ec091fa87)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_828e812ec091fa87)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_828e812ec091fa87)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_828e812ec091fa87)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_828e812ec091fa87)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_828e812ec091fa87)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_828e812ec091fa87)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_828e812ec091fa87)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_828e812ec091fa87)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_828e812ec091fa87)]
    fn reference_828e812ec091fa87(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_828e812ec091fa87"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2f350da4050bdbbe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2F350DA4050BDBBE,
        GROUP_NAME,
        "count_rust_pattern_2f350da4050bdbbe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2f350da4050bdbbe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2f350da4050bdbbe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2f350da4050bdbbe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2f350da4050bdbbe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2f350da4050bdbbe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2f350da4050bdbbe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2f350da4050bdbbe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2f350da4050bdbbe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2f350da4050bdbbe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2f350da4050bdbbe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2f350da4050bdbbe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2f350da4050bdbbe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2f350da4050bdbbe)]
    fn rust_2f350da4050bdbbe(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2f350da4050bdbbe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f350da4050bdbbe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F350DA4050BDBBE,
        GROUP_NAME,
        "count_rust_pattern_2f350da4050bdbbe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f350da4050bdbbe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f350da4050bdbbe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f350da4050bdbbe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f350da4050bdbbe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f350da4050bdbbe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f350da4050bdbbe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f350da4050bdbbe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f350da4050bdbbe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f350da4050bdbbe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f350da4050bdbbe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f350da4050bdbbe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f350da4050bdbbe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f350da4050bdbbe)]
    fn reference_2f350da4050bdbbe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f350da4050bdbbe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5e0a369de9af55be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5E0A369DE9AF55BE,
        GROUP_NAME,
        "count_rust_pattern_5e0a369de9af55be"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5e0a369de9af55be)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5e0a369de9af55be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5e0a369de9af55be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5e0a369de9af55be)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5e0a369de9af55be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5e0a369de9af55be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5e0a369de9af55be)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5e0a369de9af55be)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5e0a369de9af55be)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5e0a369de9af55be)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5e0a369de9af55be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5e0a369de9af55be)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5e0a369de9af55be)]
    fn rust_5e0a369de9af55be(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5e0a369de9af55be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5e0a369de9af55be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5E0A369DE9AF55BE,
        GROUP_NAME,
        "count_rust_pattern_5e0a369de9af55be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5e0a369de9af55be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5e0a369de9af55be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5e0a369de9af55be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5e0a369de9af55be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5e0a369de9af55be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5e0a369de9af55be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5e0a369de9af55be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5e0a369de9af55be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5e0a369de9af55be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5e0a369de9af55be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5e0a369de9af55be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5e0a369de9af55be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5e0a369de9af55be)]
    fn reference_5e0a369de9af55be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5e0a369de9af55be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5aa51326569b8262(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5AA51326569B8262,
        GROUP_NAME,
        "count_rust_a_za_z_5aa51326569b8262"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5aa51326569b8262)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5aa51326569b8262)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5aa51326569b8262)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5aa51326569b8262)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5aa51326569b8262)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5aa51326569b8262)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5aa51326569b8262)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5aa51326569b8262)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5aa51326569b8262)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5aa51326569b8262)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5aa51326569b8262)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5aa51326569b8262)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5aa51326569b8262)]
    fn rust_5aa51326569b8262(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5aa51326569b8262"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5aa51326569b8262(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5AA51326569B8262,
        GROUP_NAME,
        "count_rust_a_za_z_5aa51326569b8262"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5aa51326569b8262)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5aa51326569b8262)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5aa51326569b8262)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5aa51326569b8262)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5aa51326569b8262)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5aa51326569b8262)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5aa51326569b8262)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5aa51326569b8262)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5aa51326569b8262)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5aa51326569b8262)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5aa51326569b8262)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5aa51326569b8262)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5aa51326569b8262)]
    fn reference_5aa51326569b8262(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5aa51326569b8262"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_37756e407d4c867a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_37756E407D4C867A,
        GROUP_NAME,
        "count_rust_t_n_f_r_37756e407d4c867a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_37756e407d4c867a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_37756e407d4c867a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_37756e407d4c867a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_37756e407d4c867a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_37756e407d4c867a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_37756e407d4c867a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_37756e407d4c867a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_37756e407d4c867a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_37756e407d4c867a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_37756e407d4c867a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_37756e407d4c867a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_37756e407d4c867a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_37756e407d4c867a)]
    fn rust_37756e407d4c867a(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_37756e407d4c867a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_37756e407d4c867a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_37756E407D4C867A,
        GROUP_NAME,
        "count_rust_t_n_f_r_37756e407d4c867a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_37756e407d4c867a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_37756e407d4c867a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_37756e407d4c867a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_37756e407d4c867a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_37756e407d4c867a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_37756e407d4c867a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_37756e407d4c867a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_37756e407d4c867a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_37756e407d4c867a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_37756e407d4c867a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_37756e407d4c867a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_37756e407d4c867a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_37756e407d4c867a)]
    fn reference_37756e407d4c867a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_37756e407d4c867a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9952e7ef137c745a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9952E7EF137C745A,
        GROUP_NAME,
        "count_rust_t_r_n_t_9952e7ef137c745a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9952e7ef137c745a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9952e7ef137c745a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9952e7ef137c745a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9952e7ef137c745a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9952e7ef137c745a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9952e7ef137c745a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9952e7ef137c745a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9952e7ef137c745a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9952e7ef137c745a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9952e7ef137c745a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9952e7ef137c745a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9952e7ef137c745a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9952e7ef137c745a)]
    fn rust_9952e7ef137c745a(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9952e7ef137c745a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9952e7ef137c745a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9952E7EF137C745A,
        GROUP_NAME,
        "count_rust_t_r_n_t_9952e7ef137c745a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9952e7ef137c745a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9952e7ef137c745a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9952e7ef137c745a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9952e7ef137c745a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9952e7ef137c745a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9952e7ef137c745a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9952e7ef137c745a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9952e7ef137c745a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9952e7ef137c745a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9952e7ef137c745a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9952e7ef137c745a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9952e7ef137c745a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9952e7ef137c745a)]
    fn reference_9952e7ef137c745a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9952e7ef137c745a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a49b89eb0e90904(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6A49B89EB0E90904,
        GROUP_NAME,
        "count_rust_a_za_z_6a49b89eb0e90904"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6a49b89eb0e90904)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a49b89eb0e90904)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a49b89eb0e90904)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a49b89eb0e90904)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a49b89eb0e90904)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a49b89eb0e90904)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a49b89eb0e90904)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a49b89eb0e90904)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a49b89eb0e90904)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a49b89eb0e90904)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a49b89eb0e90904)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a49b89eb0e90904)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a49b89eb0e90904)]
    fn rust_6a49b89eb0e90904(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a49b89eb0e90904"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a49b89eb0e90904(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A49B89EB0E90904,
        GROUP_NAME,
        "count_rust_a_za_z_6a49b89eb0e90904"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a49b89eb0e90904)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a49b89eb0e90904)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a49b89eb0e90904)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a49b89eb0e90904)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a49b89eb0e90904)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a49b89eb0e90904)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a49b89eb0e90904)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a49b89eb0e90904)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a49b89eb0e90904)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a49b89eb0e90904)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a49b89eb0e90904)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a49b89eb0e90904)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a49b89eb0e90904)]
    fn reference_6a49b89eb0e90904(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a49b89eb0e90904"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_930b632a7eea7243(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_930B632A7EEA7243,
        GROUP_NAME,
        "count_rust_pattern_930b632a7eea7243"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_930b632a7eea7243)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_930b632a7eea7243)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_930b632a7eea7243)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_930b632a7eea7243)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_930b632a7eea7243)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_930b632a7eea7243)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_930b632a7eea7243)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_930b632a7eea7243)]
    #[bench::space_run(args = (8usize), setup = setup_rust_930b632a7eea7243)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_930b632a7eea7243)]
    #[bench::alternating(args = (10usize), setup = setup_rust_930b632a7eea7243)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_930b632a7eea7243)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_930b632a7eea7243)]
    fn rust_930b632a7eea7243(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_930b632a7eea7243"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_930b632a7eea7243(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_930B632A7EEA7243,
        GROUP_NAME,
        "count_rust_pattern_930b632a7eea7243"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_930b632a7eea7243)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_930b632a7eea7243)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_930b632a7eea7243)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_930b632a7eea7243)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_930b632a7eea7243)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_930b632a7eea7243)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_930b632a7eea7243)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_930b632a7eea7243)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_930b632a7eea7243)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_930b632a7eea7243)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_930b632a7eea7243)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_930b632a7eea7243)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_930b632a7eea7243)]
    fn reference_930b632a7eea7243(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_930b632a7eea7243"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c4142308b245a943(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C4142308B245A943, GROUP_NAME, "count_rust_n_c4142308b245a943")]
    #[bench::empty(args = (0usize), setup = setup_rust_c4142308b245a943)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c4142308b245a943)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c4142308b245a943)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c4142308b245a943)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c4142308b245a943)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c4142308b245a943)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c4142308b245a943)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c4142308b245a943)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c4142308b245a943)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c4142308b245a943)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c4142308b245a943)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c4142308b245a943)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c4142308b245a943)]
    fn rust_c4142308b245a943(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c4142308b245a943"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c4142308b245a943(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C4142308B245A943,
        GROUP_NAME,
        "count_rust_n_c4142308b245a943"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c4142308b245a943)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c4142308b245a943)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c4142308b245a943)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c4142308b245a943)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c4142308b245a943)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c4142308b245a943)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c4142308b245a943)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c4142308b245a943)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c4142308b245a943)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c4142308b245a943)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c4142308b245a943)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c4142308b245a943)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c4142308b245a943)]
    fn reference_c4142308b245a943(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c4142308b245a943"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f2660ed3b5acf367(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F2660ED3B5ACF367,
        GROUP_NAME,
        "count_rust_pattern_f2660ed3b5acf367"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f2660ed3b5acf367)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f2660ed3b5acf367)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f2660ed3b5acf367)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f2660ed3b5acf367)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f2660ed3b5acf367)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f2660ed3b5acf367)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f2660ed3b5acf367)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f2660ed3b5acf367)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f2660ed3b5acf367)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f2660ed3b5acf367)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f2660ed3b5acf367)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f2660ed3b5acf367)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f2660ed3b5acf367)]
    fn rust_f2660ed3b5acf367(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f2660ed3b5acf367"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f2660ed3b5acf367(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F2660ED3B5ACF367,
        GROUP_NAME,
        "count_rust_pattern_f2660ed3b5acf367"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f2660ed3b5acf367)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f2660ed3b5acf367)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f2660ed3b5acf367)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f2660ed3b5acf367)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f2660ed3b5acf367)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f2660ed3b5acf367)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f2660ed3b5acf367)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f2660ed3b5acf367)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f2660ed3b5acf367)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f2660ed3b5acf367)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f2660ed3b5acf367)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f2660ed3b5acf367)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f2660ed3b5acf367)]
    fn reference_f2660ed3b5acf367(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f2660ed3b5acf367"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_05f02a58c5bdd802(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_05F02A58C5BDD802,
        GROUP_NAME,
        "count_rust_autoprefixer_05f02a58c5bdd802"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_05f02a58c5bdd802)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_05f02a58c5bdd802)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_05f02a58c5bdd802)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_05f02a58c5bdd802)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_05f02a58c5bdd802)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_05f02a58c5bdd802)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_05f02a58c5bdd802)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_05f02a58c5bdd802)]
    #[bench::space_run(args = (8usize), setup = setup_rust_05f02a58c5bdd802)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_05f02a58c5bdd802)]
    #[bench::alternating(args = (10usize), setup = setup_rust_05f02a58c5bdd802)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_05f02a58c5bdd802)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_05f02a58c5bdd802)]
    fn rust_05f02a58c5bdd802(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_05f02a58c5bdd802"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_05f02a58c5bdd802(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_05F02A58C5BDD802,
        GROUP_NAME,
        "count_rust_autoprefixer_05f02a58c5bdd802"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_05f02a58c5bdd802)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_05f02a58c5bdd802)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_05f02a58c5bdd802)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_05f02a58c5bdd802)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_05f02a58c5bdd802)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_05f02a58c5bdd802)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_05f02a58c5bdd802)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_05f02a58c5bdd802)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_05f02a58c5bdd802)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_05f02a58c5bdd802)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_05f02a58c5bdd802)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_05f02a58c5bdd802)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_05f02a58c5bdd802)]
    fn reference_05f02a58c5bdd802(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_05f02a58c5bdd802"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0d9c7fdcdd1010a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0D9C7FDCDD1010A3,
        GROUP_NAME,
        "count_rust_tailwindcss_0d9c7fdcdd1010a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0d9c7fdcdd1010a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0d9c7fdcdd1010a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0d9c7fdcdd1010a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0d9c7fdcdd1010a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0d9c7fdcdd1010a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0d9c7fdcdd1010a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0d9c7fdcdd1010a3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0d9c7fdcdd1010a3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0d9c7fdcdd1010a3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0d9c7fdcdd1010a3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0d9c7fdcdd1010a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0d9c7fdcdd1010a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0d9c7fdcdd1010a3)]
    fn rust_0d9c7fdcdd1010a3(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0d9c7fdcdd1010a3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0d9c7fdcdd1010a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0D9C7FDCDD1010A3,
        GROUP_NAME,
        "count_rust_tailwindcss_0d9c7fdcdd1010a3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0d9c7fdcdd1010a3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0d9c7fdcdd1010a3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0d9c7fdcdd1010a3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0d9c7fdcdd1010a3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0d9c7fdcdd1010a3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0d9c7fdcdd1010a3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0d9c7fdcdd1010a3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0d9c7fdcdd1010a3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0d9c7fdcdd1010a3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0d9c7fdcdd1010a3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0d9c7fdcdd1010a3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0d9c7fdcdd1010a3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0d9c7fdcdd1010a3)]
    fn reference_0d9c7fdcdd1010a3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0d9c7fdcdd1010a3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_32b18e2caee932fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_32B18E2CAEE932FB,
        GROUP_NAME,
        "count_rust_postcss_import_32b18e2caee932fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_32b18e2caee932fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_32b18e2caee932fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_32b18e2caee932fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_32b18e2caee932fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_32b18e2caee932fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_32b18e2caee932fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_32b18e2caee932fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_32b18e2caee932fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_32b18e2caee932fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_32b18e2caee932fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_32b18e2caee932fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_32b18e2caee932fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_32b18e2caee932fb)]
    fn rust_32b18e2caee932fb(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_32b18e2caee932fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_32b18e2caee932fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_32B18E2CAEE932FB,
        GROUP_NAME,
        "count_rust_postcss_import_32b18e2caee932fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_32b18e2caee932fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_32b18e2caee932fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_32b18e2caee932fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_32b18e2caee932fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_32b18e2caee932fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_32b18e2caee932fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_32b18e2caee932fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_32b18e2caee932fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_32b18e2caee932fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_32b18e2caee932fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_32b18e2caee932fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_32b18e2caee932fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_32b18e2caee932fb)]
    fn reference_32b18e2caee932fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_32b18e2caee932fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f3dbf2775df6cfe3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F3DBF2775DF6CFE3,
        GROUP_NAME,
        "count_rust_astro_js_f3dbf2775df6cfe3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f3dbf2775df6cfe3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f3dbf2775df6cfe3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f3dbf2775df6cfe3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f3dbf2775df6cfe3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f3dbf2775df6cfe3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f3dbf2775df6cfe3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f3dbf2775df6cfe3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f3dbf2775df6cfe3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f3dbf2775df6cfe3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f3dbf2775df6cfe3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f3dbf2775df6cfe3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f3dbf2775df6cfe3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f3dbf2775df6cfe3)]
    fn rust_f3dbf2775df6cfe3(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f3dbf2775df6cfe3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f3dbf2775df6cfe3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F3DBF2775DF6CFE3,
        GROUP_NAME,
        "count_rust_astro_js_f3dbf2775df6cfe3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f3dbf2775df6cfe3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f3dbf2775df6cfe3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f3dbf2775df6cfe3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f3dbf2775df6cfe3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f3dbf2775df6cfe3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f3dbf2775df6cfe3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f3dbf2775df6cfe3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f3dbf2775df6cfe3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f3dbf2775df6cfe3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f3dbf2775df6cfe3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f3dbf2775df6cfe3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f3dbf2775df6cfe3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f3dbf2775df6cfe3)]
    fn reference_f3dbf2775df6cfe3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f3dbf2775df6cfe3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f7bfacb58fa02098(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F7BFACB58FA02098,
        GROUP_NAME,
        "count_rust_pattern_f7bfacb58fa02098"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f7bfacb58fa02098)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f7bfacb58fa02098)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f7bfacb58fa02098)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f7bfacb58fa02098)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f7bfacb58fa02098)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f7bfacb58fa02098)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f7bfacb58fa02098)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f7bfacb58fa02098)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f7bfacb58fa02098)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f7bfacb58fa02098)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f7bfacb58fa02098)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f7bfacb58fa02098)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f7bfacb58fa02098)]
    fn rust_f7bfacb58fa02098(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f7bfacb58fa02098"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f7bfacb58fa02098(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F7BFACB58FA02098,
        GROUP_NAME,
        "count_rust_pattern_f7bfacb58fa02098"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f7bfacb58fa02098)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f7bfacb58fa02098)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f7bfacb58fa02098)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f7bfacb58fa02098)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f7bfacb58fa02098)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f7bfacb58fa02098)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f7bfacb58fa02098)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f7bfacb58fa02098)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f7bfacb58fa02098)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f7bfacb58fa02098)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f7bfacb58fa02098)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f7bfacb58fa02098)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f7bfacb58fa02098)]
    fn reference_f7bfacb58fa02098(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f7bfacb58fa02098"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_05bfbd54172aa48a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_05BFBD54172AA48A, GROUP_NAME, "count_rust_r_n_05bfbd54172aa48a")]
    #[bench::empty(args = (0usize), setup = setup_rust_05bfbd54172aa48a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_05bfbd54172aa48a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_05bfbd54172aa48a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_05bfbd54172aa48a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_05bfbd54172aa48a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_05bfbd54172aa48a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_05bfbd54172aa48a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_05bfbd54172aa48a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_05bfbd54172aa48a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_05bfbd54172aa48a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_05bfbd54172aa48a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_05bfbd54172aa48a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_05bfbd54172aa48a)]
    fn rust_05bfbd54172aa48a(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_05bfbd54172aa48a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_05bfbd54172aa48a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_05BFBD54172AA48A,
        GROUP_NAME,
        "count_rust_r_n_05bfbd54172aa48a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_05bfbd54172aa48a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_05bfbd54172aa48a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_05bfbd54172aa48a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_05bfbd54172aa48a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_05bfbd54172aa48a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_05bfbd54172aa48a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_05bfbd54172aa48a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_05bfbd54172aa48a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_05bfbd54172aa48a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_05bfbd54172aa48a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_05bfbd54172aa48a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_05bfbd54172aa48a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_05bfbd54172aa48a)]
    fn reference_05bfbd54172aa48a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_05bfbd54172aa48a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_357cf889dbb55a02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_357CF889DBB55A02,
        GROUP_NAME,
        "count_rust_pattern_357cf889dbb55a02"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_357cf889dbb55a02)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_357cf889dbb55a02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_357cf889dbb55a02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_357cf889dbb55a02)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_357cf889dbb55a02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_357cf889dbb55a02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_357cf889dbb55a02)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_357cf889dbb55a02)]
    #[bench::space_run(args = (8usize), setup = setup_rust_357cf889dbb55a02)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_357cf889dbb55a02)]
    #[bench::alternating(args = (10usize), setup = setup_rust_357cf889dbb55a02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_357cf889dbb55a02)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_357cf889dbb55a02)]
    fn rust_357cf889dbb55a02(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_357cf889dbb55a02"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_357cf889dbb55a02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_357CF889DBB55A02,
        GROUP_NAME,
        "count_rust_pattern_357cf889dbb55a02"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_357cf889dbb55a02)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_357cf889dbb55a02)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_357cf889dbb55a02)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_357cf889dbb55a02)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_357cf889dbb55a02)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_357cf889dbb55a02)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_357cf889dbb55a02)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_357cf889dbb55a02)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_357cf889dbb55a02)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_357cf889dbb55a02)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_357cf889dbb55a02)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_357cf889dbb55a02)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_357cf889dbb55a02)]
    fn reference_357cf889dbb55a02(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_357cf889dbb55a02"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c082850c8f4245ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C082850C8F4245EF, GROUP_NAME, "count_rust_0_1_c082850c8f4245ef")]
    #[bench::empty(args = (0usize), setup = setup_rust_c082850c8f4245ef)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c082850c8f4245ef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c082850c8f4245ef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c082850c8f4245ef)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c082850c8f4245ef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c082850c8f4245ef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c082850c8f4245ef)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c082850c8f4245ef)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c082850c8f4245ef)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c082850c8f4245ef)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c082850c8f4245ef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c082850c8f4245ef)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c082850c8f4245ef)]
    fn rust_c082850c8f4245ef(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c082850c8f4245ef"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c082850c8f4245ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C082850C8F4245EF,
        GROUP_NAME,
        "count_rust_0_1_c082850c8f4245ef"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c082850c8f4245ef)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c082850c8f4245ef)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c082850c8f4245ef)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c082850c8f4245ef)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c082850c8f4245ef)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c082850c8f4245ef)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c082850c8f4245ef)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c082850c8f4245ef)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c082850c8f4245ef)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c082850c8f4245ef)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c082850c8f4245ef)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c082850c8f4245ef)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c082850c8f4245ef)]
    fn reference_c082850c8f4245ef(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c082850c8f4245ef"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eec7eb96283f9039(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EEC7EB96283F9039,
        GROUP_NAME,
        "count_rust_return_new_three_a_eec7eb96283f9039"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eec7eb96283f9039)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eec7eb96283f9039)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eec7eb96283f9039)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eec7eb96283f9039)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eec7eb96283f9039)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eec7eb96283f9039)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eec7eb96283f9039)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eec7eb96283f9039)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eec7eb96283f9039)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eec7eb96283f9039)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eec7eb96283f9039)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eec7eb96283f9039)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eec7eb96283f9039)]
    fn rust_eec7eb96283f9039(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eec7eb96283f9039"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eec7eb96283f9039(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EEC7EB96283F9039,
        GROUP_NAME,
        "count_rust_return_new_three_a_eec7eb96283f9039"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eec7eb96283f9039)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eec7eb96283f9039)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eec7eb96283f9039)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eec7eb96283f9039)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eec7eb96283f9039)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eec7eb96283f9039)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eec7eb96283f9039)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eec7eb96283f9039)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eec7eb96283f9039)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eec7eb96283f9039)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eec7eb96283f9039)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eec7eb96283f9039)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eec7eb96283f9039)]
    fn reference_eec7eb96283f9039(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eec7eb96283f9039"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_89bf1fe2bc67f648(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_89BF1FE2BC67F648,
        GROUP_NAME,
        "count_rust_debug_digest_a_f0_89bf1fe2bc67f648"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_89bf1fe2bc67f648)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_89bf1fe2bc67f648)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_89bf1fe2bc67f648)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_89bf1fe2bc67f648)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_89bf1fe2bc67f648)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_89bf1fe2bc67f648)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_89bf1fe2bc67f648)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_89bf1fe2bc67f648)]
    #[bench::space_run(args = (8usize), setup = setup_rust_89bf1fe2bc67f648)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_89bf1fe2bc67f648)]
    #[bench::alternating(args = (10usize), setup = setup_rust_89bf1fe2bc67f648)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_89bf1fe2bc67f648)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_89bf1fe2bc67f648)]
    fn rust_89bf1fe2bc67f648(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_89bf1fe2bc67f648"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_89bf1fe2bc67f648(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_89BF1FE2BC67F648,
        GROUP_NAME,
        "count_rust_debug_digest_a_f0_89bf1fe2bc67f648"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_89bf1fe2bc67f648)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_89bf1fe2bc67f648)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_89bf1fe2bc67f648)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_89bf1fe2bc67f648)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_89bf1fe2bc67f648)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_89bf1fe2bc67f648)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_89bf1fe2bc67f648)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_89bf1fe2bc67f648)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_89bf1fe2bc67f648)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_89bf1fe2bc67f648)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_89bf1fe2bc67f648)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_89bf1fe2bc67f648)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_89bf1fe2bc67f648)]
    fn reference_89bf1fe2bc67f648(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_89bf1fe2bc67f648"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4a983c1329de0233(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4A983C1329DE0233,
        GROUP_NAME,
        "count_rust_webpack_html_chunk_url_4a983c1329de0233"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4a983c1329de0233)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4a983c1329de0233)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4a983c1329de0233)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4a983c1329de0233)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4a983c1329de0233)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4a983c1329de0233)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4a983c1329de0233)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4a983c1329de0233)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4a983c1329de0233)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4a983c1329de0233)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4a983c1329de0233)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4a983c1329de0233)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4a983c1329de0233)]
    fn rust_4a983c1329de0233(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4a983c1329de0233"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4a983c1329de0233(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4A983C1329DE0233,
        GROUP_NAME,
        "count_rust_webpack_html_chunk_url_4a983c1329de0233"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4a983c1329de0233)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4a983c1329de0233)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4a983c1329de0233)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4a983c1329de0233)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4a983c1329de0233)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4a983c1329de0233)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4a983c1329de0233)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4a983c1329de0233)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4a983c1329de0233)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4a983c1329de0233)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4a983c1329de0233)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4a983c1329de0233)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4a983c1329de0233)]
    fn reference_4a983c1329de0233(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4a983c1329de0233"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1aa432c9ebd9fd95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1AA432C9EBD9FD95,
        GROUP_NAME,
        "count_rust_fingerprint_0_9a_f_1aa432c9ebd9fd95"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1aa432c9ebd9fd95)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1aa432c9ebd9fd95)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1aa432c9ebd9fd95)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1aa432c9ebd9fd95)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1aa432c9ebd9fd95)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1aa432c9ebd9fd95)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1aa432c9ebd9fd95)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1aa432c9ebd9fd95)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1aa432c9ebd9fd95)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1aa432c9ebd9fd95)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1aa432c9ebd9fd95)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1aa432c9ebd9fd95)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1aa432c9ebd9fd95)]
    fn rust_1aa432c9ebd9fd95(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1aa432c9ebd9fd95"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1aa432c9ebd9fd95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1AA432C9EBD9FD95,
        GROUP_NAME,
        "count_rust_fingerprint_0_9a_f_1aa432c9ebd9fd95"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1aa432c9ebd9fd95)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1aa432c9ebd9fd95)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1aa432c9ebd9fd95)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1aa432c9ebd9fd95)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1aa432c9ebd9fd95)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1aa432c9ebd9fd95)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1aa432c9ebd9fd95)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1aa432c9ebd9fd95)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1aa432c9ebd9fd95)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1aa432c9ebd9fd95)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1aa432c9ebd9fd95)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1aa432c9ebd9fd95)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1aa432c9ebd9fd95)]
    fn reference_1aa432c9ebd9fd95(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1aa432c9ebd9fd95"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_265d4ed7558a438b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_265D4ED7558A438B,
        GROUP_NAME,
        "count_rust_webpack_html_page_url_265d4ed7558a438b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_265d4ed7558a438b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_265d4ed7558a438b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_265d4ed7558a438b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_265d4ed7558a438b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_265d4ed7558a438b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_265d4ed7558a438b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_265d4ed7558a438b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_265d4ed7558a438b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_265d4ed7558a438b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_265d4ed7558a438b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_265d4ed7558a438b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_265d4ed7558a438b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_265d4ed7558a438b)]
    fn rust_265d4ed7558a438b(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_265d4ed7558a438b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_265d4ed7558a438b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_265D4ED7558A438B,
        GROUP_NAME,
        "count_rust_webpack_html_page_url_265d4ed7558a438b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_265d4ed7558a438b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_265d4ed7558a438b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_265d4ed7558a438b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_265d4ed7558a438b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_265d4ed7558a438b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_265d4ed7558a438b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_265d4ed7558a438b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_265d4ed7558a438b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_265d4ed7558a438b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_265d4ed7558a438b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_265d4ed7558a438b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_265d4ed7558a438b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_265d4ed7558a438b)]
    fn reference_265d4ed7558a438b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_265d4ed7558a438b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2e200595df3d4db2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2E200595DF3D4DB2,
        GROUP_NAME,
        "count_rust_webpack_html_asset_url_2e200595df3d4db2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2e200595df3d4db2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2e200595df3d4db2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2e200595df3d4db2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2e200595df3d4db2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2e200595df3d4db2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2e200595df3d4db2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2e200595df3d4db2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2e200595df3d4db2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2e200595df3d4db2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2e200595df3d4db2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2e200595df3d4db2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2e200595df3d4db2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2e200595df3d4db2)]
    fn rust_2e200595df3d4db2(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2e200595df3d4db2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2e200595df3d4db2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2E200595DF3D4DB2,
        GROUP_NAME,
        "count_rust_webpack_html_asset_url_2e200595df3d4db2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2e200595df3d4db2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2e200595df3d4db2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2e200595df3d4db2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2e200595df3d4db2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2e200595df3d4db2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2e200595df3d4db2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2e200595df3d4db2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2e200595df3d4db2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2e200595df3d4db2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2e200595df3d4db2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2e200595df3d4db2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2e200595df3d4db2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2e200595df3d4db2)]
    fn reference_2e200595df3d4db2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2e200595df3d4db2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aad8633f029eb085(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AAD8633F029EB085,
        GROUP_NAME,
        "count_rust_fingerprint_0_9a_f_aad8633f029eb085"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aad8633f029eb085)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aad8633f029eb085)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aad8633f029eb085)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aad8633f029eb085)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aad8633f029eb085)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aad8633f029eb085)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aad8633f029eb085)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aad8633f029eb085)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aad8633f029eb085)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aad8633f029eb085)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aad8633f029eb085)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aad8633f029eb085)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aad8633f029eb085)]
    fn rust_aad8633f029eb085(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aad8633f029eb085"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aad8633f029eb085(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AAD8633F029EB085,
        GROUP_NAME,
        "count_rust_fingerprint_0_9a_f_aad8633f029eb085"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aad8633f029eb085)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aad8633f029eb085)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aad8633f029eb085)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aad8633f029eb085)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aad8633f029eb085)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aad8633f029eb085)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aad8633f029eb085)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aad8633f029eb085)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aad8633f029eb085)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aad8633f029eb085)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aad8633f029eb085)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aad8633f029eb085)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aad8633f029eb085)]
    fn reference_aad8633f029eb085(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aad8633f029eb085"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_becaaf002ac97c76(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BECAAF002AC97C76, GROUP_NAME, "count_rust_a_z_becaaf002ac97c76")]
    #[bench::empty(args = (0usize), setup = setup_rust_becaaf002ac97c76)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_becaaf002ac97c76)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_becaaf002ac97c76)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_becaaf002ac97c76)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_becaaf002ac97c76)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_becaaf002ac97c76)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_becaaf002ac97c76)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_becaaf002ac97c76)]
    #[bench::space_run(args = (8usize), setup = setup_rust_becaaf002ac97c76)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_becaaf002ac97c76)]
    #[bench::alternating(args = (10usize), setup = setup_rust_becaaf002ac97c76)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_becaaf002ac97c76)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_becaaf002ac97c76)]
    fn rust_becaaf002ac97c76(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_becaaf002ac97c76"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_becaaf002ac97c76(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BECAAF002AC97C76,
        GROUP_NAME,
        "count_rust_a_z_becaaf002ac97c76"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_becaaf002ac97c76)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_becaaf002ac97c76)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_becaaf002ac97c76)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_becaaf002ac97c76)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_becaaf002ac97c76)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_becaaf002ac97c76)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_becaaf002ac97c76)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_becaaf002ac97c76)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_becaaf002ac97c76)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_becaaf002ac97c76)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_becaaf002ac97c76)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_becaaf002ac97c76)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_becaaf002ac97c76)]
    fn reference_becaaf002ac97c76(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_becaaf002ac97c76"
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
                criterion::BenchmarkId::new(RUST_7BDB88A10FC610BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7bdb88a10fc610bf(regime);
                    bencher.iter(|| rust_7bdb88a10fc610bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7BDB88A10FC610BF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7bdb88a10fc610bf(regime);
                    bencher.iter(|| reference_7bdb88a10fc610bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_33C7737EF936FCD5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_33c7737ef936fcd5(regime);
                    bencher.iter(|| rust_33c7737ef936fcd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_33C7737EF936FCD5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_33c7737ef936fcd5(regime);
                    bencher.iter(|| reference_33c7737ef936fcd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6DE747E34E53607B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6de747e34e53607b(regime);
                    bencher.iter(|| rust_6de747e34e53607b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6DE747E34E53607B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6de747e34e53607b(regime);
                    bencher.iter(|| reference_6de747e34e53607b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A6B2A3A6FFC5F24A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a6b2a3a6ffc5f24a(regime);
                    bencher.iter(|| rust_a6b2a3a6ffc5f24a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A6B2A3A6FFC5F24A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a6b2a3a6ffc5f24a(regime);
                    bencher.iter(|| reference_a6b2a3a6ffc5f24a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0DA025C3061E6573.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0da025c3061e6573(regime);
                    bencher.iter(|| rust_0da025c3061e6573(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0DA025C3061E6573.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0da025c3061e6573(regime);
                    bencher.iter(|| reference_0da025c3061e6573(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2645DD3EF0E4E3ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2645dd3ef0e4e3ed(regime);
                    bencher.iter(|| rust_2645dd3ef0e4e3ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2645DD3EF0E4E3ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2645dd3ef0e4e3ed(regime);
                    bencher.iter(|| reference_2645dd3ef0e4e3ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_828E812EC091FA87.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_828e812ec091fa87(regime);
                    bencher.iter(|| rust_828e812ec091fa87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_828E812EC091FA87.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_828e812ec091fa87(regime);
                    bencher.iter(|| reference_828e812ec091fa87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2F350DA4050BDBBE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2f350da4050bdbbe(regime);
                    bencher.iter(|| rust_2f350da4050bdbbe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F350DA4050BDBBE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f350da4050bdbbe(regime);
                    bencher.iter(|| reference_2f350da4050bdbbe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5E0A369DE9AF55BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5e0a369de9af55be(regime);
                    bencher.iter(|| rust_5e0a369de9af55be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5E0A369DE9AF55BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5e0a369de9af55be(regime);
                    bencher.iter(|| reference_5e0a369de9af55be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5AA51326569B8262.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5aa51326569b8262(regime);
                    bencher.iter(|| rust_5aa51326569b8262(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5AA51326569B8262.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5aa51326569b8262(regime);
                    bencher.iter(|| reference_5aa51326569b8262(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_37756E407D4C867A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_37756e407d4c867a(regime);
                    bencher.iter(|| rust_37756e407d4c867a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_37756E407D4C867A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_37756e407d4c867a(regime);
                    bencher.iter(|| reference_37756e407d4c867a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9952E7EF137C745A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9952e7ef137c745a(regime);
                    bencher.iter(|| rust_9952e7ef137c745a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9952E7EF137C745A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9952e7ef137c745a(regime);
                    bencher.iter(|| reference_9952e7ef137c745a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A49B89EB0E90904.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a49b89eb0e90904(regime);
                    bencher.iter(|| rust_6a49b89eb0e90904(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A49B89EB0E90904.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a49b89eb0e90904(regime);
                    bencher.iter(|| reference_6a49b89eb0e90904(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_930B632A7EEA7243.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_930b632a7eea7243(regime);
                    bencher.iter(|| rust_930b632a7eea7243(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_930B632A7EEA7243.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_930b632a7eea7243(regime);
                    bencher.iter(|| reference_930b632a7eea7243(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C4142308B245A943.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c4142308b245a943(regime);
                    bencher.iter(|| rust_c4142308b245a943(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C4142308B245A943.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c4142308b245a943(regime);
                    bencher.iter(|| reference_c4142308b245a943(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F2660ED3B5ACF367.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f2660ed3b5acf367(regime);
                    bencher.iter(|| rust_f2660ed3b5acf367(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F2660ED3B5ACF367.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f2660ed3b5acf367(regime);
                    bencher.iter(|| reference_f2660ed3b5acf367(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_05F02A58C5BDD802.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_05f02a58c5bdd802(regime);
                    bencher.iter(|| rust_05f02a58c5bdd802(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_05F02A58C5BDD802.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_05f02a58c5bdd802(regime);
                    bencher.iter(|| reference_05f02a58c5bdd802(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0D9C7FDCDD1010A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0d9c7fdcdd1010a3(regime);
                    bencher.iter(|| rust_0d9c7fdcdd1010a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0D9C7FDCDD1010A3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0d9c7fdcdd1010a3(regime);
                    bencher.iter(|| reference_0d9c7fdcdd1010a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_32B18E2CAEE932FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_32b18e2caee932fb(regime);
                    bencher.iter(|| rust_32b18e2caee932fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_32B18E2CAEE932FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_32b18e2caee932fb(regime);
                    bencher.iter(|| reference_32b18e2caee932fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F3DBF2775DF6CFE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f3dbf2775df6cfe3(regime);
                    bencher.iter(|| rust_f3dbf2775df6cfe3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F3DBF2775DF6CFE3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f3dbf2775df6cfe3(regime);
                    bencher.iter(|| reference_f3dbf2775df6cfe3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F7BFACB58FA02098.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f7bfacb58fa02098(regime);
                    bencher.iter(|| rust_f7bfacb58fa02098(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F7BFACB58FA02098.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f7bfacb58fa02098(regime);
                    bencher.iter(|| reference_f7bfacb58fa02098(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_05BFBD54172AA48A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_05bfbd54172aa48a(regime);
                    bencher.iter(|| rust_05bfbd54172aa48a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_05BFBD54172AA48A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_05bfbd54172aa48a(regime);
                    bencher.iter(|| reference_05bfbd54172aa48a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_357CF889DBB55A02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_357cf889dbb55a02(regime);
                    bencher.iter(|| rust_357cf889dbb55a02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_357CF889DBB55A02.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_357cf889dbb55a02(regime);
                    bencher.iter(|| reference_357cf889dbb55a02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C082850C8F4245EF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c082850c8f4245ef(regime);
                    bencher.iter(|| rust_c082850c8f4245ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C082850C8F4245EF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c082850c8f4245ef(regime);
                    bencher.iter(|| reference_c082850c8f4245ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EEC7EB96283F9039.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eec7eb96283f9039(regime);
                    bencher.iter(|| rust_eec7eb96283f9039(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EEC7EB96283F9039.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eec7eb96283f9039(regime);
                    bencher.iter(|| reference_eec7eb96283f9039(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_89BF1FE2BC67F648.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_89bf1fe2bc67f648(regime);
                    bencher.iter(|| rust_89bf1fe2bc67f648(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_89BF1FE2BC67F648.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_89bf1fe2bc67f648(regime);
                    bencher.iter(|| reference_89bf1fe2bc67f648(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4A983C1329DE0233.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4a983c1329de0233(regime);
                    bencher.iter(|| rust_4a983c1329de0233(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4A983C1329DE0233.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4a983c1329de0233(regime);
                    bencher.iter(|| reference_4a983c1329de0233(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1AA432C9EBD9FD95.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1aa432c9ebd9fd95(regime);
                    bencher.iter(|| rust_1aa432c9ebd9fd95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1AA432C9EBD9FD95.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1aa432c9ebd9fd95(regime);
                    bencher.iter(|| reference_1aa432c9ebd9fd95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_265D4ED7558A438B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_265d4ed7558a438b(regime);
                    bencher.iter(|| rust_265d4ed7558a438b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_265D4ED7558A438B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_265d4ed7558a438b(regime);
                    bencher.iter(|| reference_265d4ed7558a438b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2E200595DF3D4DB2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2e200595df3d4db2(regime);
                    bencher.iter(|| rust_2e200595df3d4db2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2E200595DF3D4DB2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2e200595df3d4db2(regime);
                    bencher.iter(|| reference_2e200595df3d4db2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AAD8633F029EB085.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aad8633f029eb085(regime);
                    bencher.iter(|| rust_aad8633f029eb085(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AAD8633F029EB085.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aad8633f029eb085(regime);
                    bencher.iter(|| reference_aad8633f029eb085(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BECAAF002AC97C76.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_becaaf002ac97c76(regime);
                    bencher.iter(|| rust_becaaf002ac97c76(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BECAAF002AC97C76.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_becaaf002ac97c76(regime);
                    bencher.iter(|| reference_becaaf002ac97c76(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_7BDB88A10FC610BF , REFERENCE_7BDB88A10FC610BF , RUST_33C7737EF936FCD5 , REFERENCE_33C7737EF936FCD5 , RUST_6DE747E34E53607B , REFERENCE_6DE747E34E53607B , RUST_A6B2A3A6FFC5F24A , REFERENCE_A6B2A3A6FFC5F24A , RUST_0DA025C3061E6573 , REFERENCE_0DA025C3061E6573 , RUST_2645DD3EF0E4E3ED , REFERENCE_2645DD3EF0E4E3ED , RUST_828E812EC091FA87 , REFERENCE_828E812EC091FA87 , RUST_2F350DA4050BDBBE , REFERENCE_2F350DA4050BDBBE , RUST_5E0A369DE9AF55BE , REFERENCE_5E0A369DE9AF55BE , RUST_5AA51326569B8262 , REFERENCE_5AA51326569B8262 , RUST_37756E407D4C867A , REFERENCE_37756E407D4C867A , RUST_9952E7EF137C745A , REFERENCE_9952E7EF137C745A , RUST_6A49B89EB0E90904 , REFERENCE_6A49B89EB0E90904 , RUST_930B632A7EEA7243 , REFERENCE_930B632A7EEA7243 , RUST_C4142308B245A943 , REFERENCE_C4142308B245A943 , RUST_F2660ED3B5ACF367 , REFERENCE_F2660ED3B5ACF367 , RUST_05F02A58C5BDD802 , REFERENCE_05F02A58C5BDD802 , RUST_0D9C7FDCDD1010A3 , REFERENCE_0D9C7FDCDD1010A3 , RUST_32B18E2CAEE932FB , REFERENCE_32B18E2CAEE932FB , RUST_F3DBF2775DF6CFE3 , REFERENCE_F3DBF2775DF6CFE3 , RUST_F7BFACB58FA02098 , REFERENCE_F7BFACB58FA02098 , RUST_05BFBD54172AA48A , REFERENCE_05BFBD54172AA48A , RUST_357CF889DBB55A02 , REFERENCE_357CF889DBB55A02 , RUST_C082850C8F4245EF , REFERENCE_C082850C8F4245EF , RUST_EEC7EB96283F9039 , REFERENCE_EEC7EB96283F9039 , RUST_89BF1FE2BC67F648 , REFERENCE_89BF1FE2BC67F648 , RUST_4A983C1329DE0233 , REFERENCE_4A983C1329DE0233 , RUST_1AA432C9EBD9FD95 , REFERENCE_1AA432C9EBD9FD95 , RUST_265D4ED7558A438B , REFERENCE_265D4ED7558A438B , RUST_2E200595DF3D4DB2 , REFERENCE_2E200595DF3D4DB2 , RUST_AAD8633F029EB085 , REFERENCE_AAD8633F029EB085 , RUST_BECAAF002AC97C76 , REFERENCE_BECAAF002AC97C76] , } , } ,);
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
