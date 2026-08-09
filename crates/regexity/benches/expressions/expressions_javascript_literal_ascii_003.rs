//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_literal_ascii_003";
regexity::regex!(Native0, "\\[loaders\\]", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\[loaders\\]", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "<S>", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "<S>", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "see license", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "see license", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "WTF", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "WTF", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "\\$hmrInvalidateModuleHandlers\\$",
    dialect = JavaScript
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\$hmrInvalidateModuleHandlers\\$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "prettier main", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "prettier main", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "NUM_SPOT_LIGHT_SHADOWS", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "NUM_SPOT_LIGHT_SHADOWS", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\{workspaces\\}", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\{workspaces\\}", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "else", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "else", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "global", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "global", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "string=", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "string=", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "@yarnpkg\\/", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "@yarnpkg\\/", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "Waiting for the debugger to disconnect\\.\\.\\.",
    dialect = JavaScript
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "Waiting for the debugger to disconnect\\.\\.\\.",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\/\\.\\/", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\/\\.\\/", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\*\\/", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\*\\/", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "--STAR--", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "--STAR--", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "esm-bundler", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "esm-bundler", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\$position", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\$position", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "@license", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "@license", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "@pnpm\\/", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "@pnpm\\/", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\[mode\\]", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\[mode\\]", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "<\\/body>", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "<\\/body>", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "Apache", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "Apache", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "%2f", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "%2f", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "%2F", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "%2F", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "%2C", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "%2C", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "%24", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "%24", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "%20", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "%20", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "%3A", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "%3A", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "%5E", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "%5E", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "%5D", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "%5D", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "%5C", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "%5C", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 7447usize,
        id: "6f82e2ea6f04da53",
        pattern: "\\[loaders\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/ModuleFilenameHelpers.js",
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
        index: 4297usize,
        id: "70410a18303f4472",
        pattern: "<S>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro-prism/src/plugin.ts",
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
        index: 13724usize,
        id: "72ce31d6e93da323",
        pattern: "see license",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/deps/compliance/license-resolver/src/index.ts",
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
        index: 5237usize,
        id: "74dcd319e65636c0",
        pattern: "WTF",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/Makefile.js",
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
        index: 6334usize,
        id: "74e260f2afd520f0",
        pattern: "\\$hmrInvalidateModuleHandlers\\$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/hmr/HotModuleReplacementRuntimeModule.js",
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
        index: 13659usize,
        id: "784f2c7a4126b683",
        pattern: "prettier main",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/scripts/utilities/changelog.js",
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
        index: 5014usize,
        id: "78d33fd8bb7911a9",
        pattern: "NUM_SPOT_LIGHT_SHADOWS",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/renderers/webgl/WebGLProgram.js",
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
        index: 8542usize,
        id: "791b23124f119b8d",
        pattern: "\\{workspaces\\}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/config/lib/definitions/definitions.js",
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
        index: 13228usize,
        id: "7f2b6c605332dd30",
        pattern: "else",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/compiler-ssr/src/transforms/ssrInjectFallthroughAttrs.ts",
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
        index: 13337usize,
        id: "7fb43557b54149ce",
        pattern: "global",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/rollup.config.js",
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
        index: 13775usize,
        id: "80eb75b1f909df9f",
        pattern: "string=",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 4583usize,
        id: "84f28978769e6400",
        pattern: "@yarnpkg\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-essentials/sources/commands/plugin/import/sources.ts",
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
        index: 5238usize,
        id: "866e2cc172d0fe4c",
        pattern: "Waiting for the debugger to disconnect\\.\\.\\.",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/server/electron/electron.ts",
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
        index: 6863usize,
        id: "87b2c6d860ef9777",
        pattern: "\\/\\.\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/TypeScript/blob/5739027c9a7df24e27123f453a50c011b37717b6/packages/typescript/src/api/path.ts",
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
        index: 6567usize,
        id: "897bf83c52f79b66",
        pattern: "\\*\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/generate_types/index.js",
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
        index: 3338usize,
        id: "897f8b53f57914b5",
        pattern: "--STAR--",
        engine: "ECMAScript RegExp",
        url: "https://github.com/puppeteer/puppeteer/blob/18d58ff50af8075115c1c15916c97c16fac45796/tools/mocha-runner/src/utils.ts",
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
        index: 13241usize,
        id: "8a554bb90fbd5733",
        pattern: "esm-bundler",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/rollup.config.js",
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
        index: 6343usize,
        id: "8ee04fca833554c2",
        pattern: "\\$position",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/scripts/generate-buffer-parsers.js",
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
        index: 4571usize,
        id: "9404e085e6028666",
        pattern: "@license",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lib/common/uglify.options.js",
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
        index: 4573usize,
        id: "943c163cbefda5cf",
        pattern: "@pnpm\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/pnpm/dev/pd.js",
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
        index: 7451usize,
        id: "9622ceb14fe6dd20",
        pattern: "\\[mode\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/DotenvPlugin.js",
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
        index: 4327usize,
        id: "9707249f055fc6a4",
        pattern: "<\\/body>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright/src/reporters/html.ts",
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
        index: 4622usize,
        id: "98be53638dab1493",
        pattern: "Apache",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/Makefile.js",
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
        index: 377usize,
        id: "9977d117b71711b0",
        pattern: "%2f",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/mock-registry/lib/index.js",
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
        index: 376usize,
        id: "9977f117b7174810",
        pattern: "%2F",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/EvalDevToolModulePlugin.js",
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
        index: 375usize,
        id: "9977f617b717508f",
        pattern: "%2C",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/helpers/buildURL.js",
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
        index: 374usize,
        id: "99780317b71766a6",
        pattern: "%24",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/helpers/buildURL.js",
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
        index: 373usize,
        id: "99780717b7176d72",
        pattern: "%20",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/helpers/buildURL.js",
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
        index: 378usize,
        id: "997bdc17b71b0d38",
        pattern: "%3A",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/helpers/buildURL.js",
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
        index: 382usize,
        id: "9982a417b720ccbe",
        pattern: "%5E",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/EvalDevToolModulePlugin.js",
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
        index: 381usize,
        id: "9982a517b720ce71",
        pattern: "%5D",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/routing/generator.ts",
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
        index: 380usize,
        id: "9982a617b720d024",
        pattern: "%5C",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/EvalDevToolModulePlugin.js",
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
    fn setup_rust_6f82e2ea6f04da53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6F82E2EA6F04DA53,
        GROUP_NAME,
        "count_rust_loaders_6f82e2ea6f04da53"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6f82e2ea6f04da53)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6f82e2ea6f04da53)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6f82e2ea6f04da53)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6f82e2ea6f04da53)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6f82e2ea6f04da53)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6f82e2ea6f04da53)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6f82e2ea6f04da53)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6f82e2ea6f04da53)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6f82e2ea6f04da53)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6f82e2ea6f04da53)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6f82e2ea6f04da53)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6f82e2ea6f04da53)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6f82e2ea6f04da53)]
    fn rust_6f82e2ea6f04da53(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6f82e2ea6f04da53"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6f82e2ea6f04da53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6F82E2EA6F04DA53,
        GROUP_NAME,
        "count_rust_loaders_6f82e2ea6f04da53"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6f82e2ea6f04da53)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6f82e2ea6f04da53)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6f82e2ea6f04da53)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6f82e2ea6f04da53)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6f82e2ea6f04da53)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6f82e2ea6f04da53)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6f82e2ea6f04da53)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6f82e2ea6f04da53)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6f82e2ea6f04da53)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6f82e2ea6f04da53)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6f82e2ea6f04da53)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6f82e2ea6f04da53)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6f82e2ea6f04da53)]
    fn reference_6f82e2ea6f04da53(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6f82e2ea6f04da53"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_70410a18303f4472(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_70410A18303F4472, GROUP_NAME, "count_rust_s_70410a18303f4472")]
    #[bench::empty(args = (0usize), setup = setup_rust_70410a18303f4472)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_70410a18303f4472)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_70410a18303f4472)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_70410a18303f4472)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_70410a18303f4472)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_70410a18303f4472)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_70410a18303f4472)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_70410a18303f4472)]
    #[bench::space_run(args = (8usize), setup = setup_rust_70410a18303f4472)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_70410a18303f4472)]
    #[bench::alternating(args = (10usize), setup = setup_rust_70410a18303f4472)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_70410a18303f4472)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_70410a18303f4472)]
    fn rust_70410a18303f4472(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_70410a18303f4472"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_70410a18303f4472(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_70410A18303F4472,
        GROUP_NAME,
        "count_rust_s_70410a18303f4472"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_70410a18303f4472)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_70410a18303f4472)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_70410a18303f4472)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_70410a18303f4472)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_70410a18303f4472)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_70410a18303f4472)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_70410a18303f4472)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_70410a18303f4472)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_70410a18303f4472)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_70410a18303f4472)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_70410a18303f4472)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_70410a18303f4472)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_70410a18303f4472)]
    fn reference_70410a18303f4472(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_70410a18303f4472"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_72ce31d6e93da323(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_72CE31D6E93DA323,
        GROUP_NAME,
        "count_rust_see_license_72ce31d6e93da323"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_72ce31d6e93da323)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_72ce31d6e93da323)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_72ce31d6e93da323)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_72ce31d6e93da323)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_72ce31d6e93da323)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_72ce31d6e93da323)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_72ce31d6e93da323)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_72ce31d6e93da323)]
    #[bench::space_run(args = (8usize), setup = setup_rust_72ce31d6e93da323)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_72ce31d6e93da323)]
    #[bench::alternating(args = (10usize), setup = setup_rust_72ce31d6e93da323)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_72ce31d6e93da323)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_72ce31d6e93da323)]
    fn rust_72ce31d6e93da323(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_72ce31d6e93da323"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_72ce31d6e93da323(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_72CE31D6E93DA323,
        GROUP_NAME,
        "count_rust_see_license_72ce31d6e93da323"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_72ce31d6e93da323)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_72ce31d6e93da323)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_72ce31d6e93da323)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_72ce31d6e93da323)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_72ce31d6e93da323)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_72ce31d6e93da323)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_72ce31d6e93da323)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_72ce31d6e93da323)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_72ce31d6e93da323)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_72ce31d6e93da323)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_72ce31d6e93da323)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_72ce31d6e93da323)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_72ce31d6e93da323)]
    fn reference_72ce31d6e93da323(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_72ce31d6e93da323"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_74dcd319e65636c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_74DCD319E65636C0, GROUP_NAME, "count_rust_wtf_74dcd319e65636c0")]
    #[bench::empty(args = (0usize), setup = setup_rust_74dcd319e65636c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_74dcd319e65636c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_74dcd319e65636c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_74dcd319e65636c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_74dcd319e65636c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_74dcd319e65636c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_74dcd319e65636c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_74dcd319e65636c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_74dcd319e65636c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_74dcd319e65636c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_74dcd319e65636c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_74dcd319e65636c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_74dcd319e65636c0)]
    fn rust_74dcd319e65636c0(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_74dcd319e65636c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_74dcd319e65636c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_74DCD319E65636C0,
        GROUP_NAME,
        "count_rust_wtf_74dcd319e65636c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_74dcd319e65636c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_74dcd319e65636c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_74dcd319e65636c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_74dcd319e65636c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_74dcd319e65636c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_74dcd319e65636c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_74dcd319e65636c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_74dcd319e65636c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_74dcd319e65636c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_74dcd319e65636c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_74dcd319e65636c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_74dcd319e65636c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_74dcd319e65636c0)]
    fn reference_74dcd319e65636c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_74dcd319e65636c0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_74e260f2afd520f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_74E260F2AFD520F0,
        GROUP_NAME,
        "count_rust_hmrinvalidatemodulehandlers_74e260f2afd520f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_74e260f2afd520f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_74e260f2afd520f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_74e260f2afd520f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_74e260f2afd520f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_74e260f2afd520f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_74e260f2afd520f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_74e260f2afd520f0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_74e260f2afd520f0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_74e260f2afd520f0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_74e260f2afd520f0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_74e260f2afd520f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_74e260f2afd520f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_74e260f2afd520f0)]
    fn rust_74e260f2afd520f0(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_74e260f2afd520f0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_74e260f2afd520f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_74E260F2AFD520F0,
        GROUP_NAME,
        "count_rust_hmrinvalidatemodulehandlers_74e260f2afd520f0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_74e260f2afd520f0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_74e260f2afd520f0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_74e260f2afd520f0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_74e260f2afd520f0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_74e260f2afd520f0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_74e260f2afd520f0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_74e260f2afd520f0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_74e260f2afd520f0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_74e260f2afd520f0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_74e260f2afd520f0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_74e260f2afd520f0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_74e260f2afd520f0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_74e260f2afd520f0)]
    fn reference_74e260f2afd520f0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_74e260f2afd520f0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_784f2c7a4126b683(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_784F2C7A4126B683,
        GROUP_NAME,
        "count_rust_prettier_main_784f2c7a4126b683"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_784f2c7a4126b683)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_784f2c7a4126b683)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_784f2c7a4126b683)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_784f2c7a4126b683)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_784f2c7a4126b683)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_784f2c7a4126b683)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_784f2c7a4126b683)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_784f2c7a4126b683)]
    #[bench::space_run(args = (8usize), setup = setup_rust_784f2c7a4126b683)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_784f2c7a4126b683)]
    #[bench::alternating(args = (10usize), setup = setup_rust_784f2c7a4126b683)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_784f2c7a4126b683)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_784f2c7a4126b683)]
    fn rust_784f2c7a4126b683(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_784f2c7a4126b683"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_784f2c7a4126b683(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_784F2C7A4126B683,
        GROUP_NAME,
        "count_rust_prettier_main_784f2c7a4126b683"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_784f2c7a4126b683)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_784f2c7a4126b683)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_784f2c7a4126b683)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_784f2c7a4126b683)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_784f2c7a4126b683)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_784f2c7a4126b683)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_784f2c7a4126b683)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_784f2c7a4126b683)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_784f2c7a4126b683)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_784f2c7a4126b683)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_784f2c7a4126b683)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_784f2c7a4126b683)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_784f2c7a4126b683)]
    fn reference_784f2c7a4126b683(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_784f2c7a4126b683"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_78d33fd8bb7911a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_78D33FD8BB7911A9,
        GROUP_NAME,
        "count_rust_num_spot_light_shadows_78d33fd8bb7911a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_78d33fd8bb7911a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_78d33fd8bb7911a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_78d33fd8bb7911a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_78d33fd8bb7911a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_78d33fd8bb7911a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_78d33fd8bb7911a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_78d33fd8bb7911a9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_78d33fd8bb7911a9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_78d33fd8bb7911a9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_78d33fd8bb7911a9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_78d33fd8bb7911a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_78d33fd8bb7911a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_78d33fd8bb7911a9)]
    fn rust_78d33fd8bb7911a9(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_78d33fd8bb7911a9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_78d33fd8bb7911a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_78D33FD8BB7911A9,
        GROUP_NAME,
        "count_rust_num_spot_light_shadows_78d33fd8bb7911a9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_78d33fd8bb7911a9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_78d33fd8bb7911a9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_78d33fd8bb7911a9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_78d33fd8bb7911a9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_78d33fd8bb7911a9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_78d33fd8bb7911a9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_78d33fd8bb7911a9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_78d33fd8bb7911a9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_78d33fd8bb7911a9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_78d33fd8bb7911a9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_78d33fd8bb7911a9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_78d33fd8bb7911a9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_78d33fd8bb7911a9)]
    fn reference_78d33fd8bb7911a9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_78d33fd8bb7911a9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_791b23124f119b8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_791B23124F119B8D,
        GROUP_NAME,
        "count_rust_workspaces_791b23124f119b8d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_791b23124f119b8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_791b23124f119b8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_791b23124f119b8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_791b23124f119b8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_791b23124f119b8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_791b23124f119b8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_791b23124f119b8d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_791b23124f119b8d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_791b23124f119b8d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_791b23124f119b8d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_791b23124f119b8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_791b23124f119b8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_791b23124f119b8d)]
    fn rust_791b23124f119b8d(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_791b23124f119b8d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_791b23124f119b8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_791B23124F119B8D,
        GROUP_NAME,
        "count_rust_workspaces_791b23124f119b8d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_791b23124f119b8d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_791b23124f119b8d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_791b23124f119b8d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_791b23124f119b8d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_791b23124f119b8d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_791b23124f119b8d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_791b23124f119b8d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_791b23124f119b8d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_791b23124f119b8d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_791b23124f119b8d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_791b23124f119b8d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_791b23124f119b8d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_791b23124f119b8d)]
    fn reference_791b23124f119b8d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_791b23124f119b8d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7f2b6c605332dd30(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7F2B6C605332DD30, GROUP_NAME, "count_rust_else_7f2b6c605332dd30")]
    #[bench::empty(args = (0usize), setup = setup_rust_7f2b6c605332dd30)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7f2b6c605332dd30)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7f2b6c605332dd30)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7f2b6c605332dd30)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7f2b6c605332dd30)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7f2b6c605332dd30)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7f2b6c605332dd30)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7f2b6c605332dd30)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7f2b6c605332dd30)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7f2b6c605332dd30)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7f2b6c605332dd30)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7f2b6c605332dd30)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7f2b6c605332dd30)]
    fn rust_7f2b6c605332dd30(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7f2b6c605332dd30"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7f2b6c605332dd30(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7F2B6C605332DD30,
        GROUP_NAME,
        "count_rust_else_7f2b6c605332dd30"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7f2b6c605332dd30)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7f2b6c605332dd30)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7f2b6c605332dd30)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7f2b6c605332dd30)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7f2b6c605332dd30)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7f2b6c605332dd30)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7f2b6c605332dd30)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7f2b6c605332dd30)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7f2b6c605332dd30)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7f2b6c605332dd30)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7f2b6c605332dd30)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7f2b6c605332dd30)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7f2b6c605332dd30)]
    fn reference_7f2b6c605332dd30(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7f2b6c605332dd30"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7fb43557b54149ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7FB43557B54149CE,
        GROUP_NAME,
        "count_rust_global_7fb43557b54149ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7fb43557b54149ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7fb43557b54149ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7fb43557b54149ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7fb43557b54149ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7fb43557b54149ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7fb43557b54149ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7fb43557b54149ce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7fb43557b54149ce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7fb43557b54149ce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7fb43557b54149ce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7fb43557b54149ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7fb43557b54149ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7fb43557b54149ce)]
    fn rust_7fb43557b54149ce(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7fb43557b54149ce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7fb43557b54149ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7FB43557B54149CE,
        GROUP_NAME,
        "count_rust_global_7fb43557b54149ce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7fb43557b54149ce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7fb43557b54149ce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7fb43557b54149ce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7fb43557b54149ce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7fb43557b54149ce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7fb43557b54149ce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7fb43557b54149ce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7fb43557b54149ce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7fb43557b54149ce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7fb43557b54149ce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7fb43557b54149ce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7fb43557b54149ce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7fb43557b54149ce)]
    fn reference_7fb43557b54149ce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7fb43557b54149ce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_80eb75b1f909df9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_80EB75B1F909DF9F,
        GROUP_NAME,
        "count_rust_string_80eb75b1f909df9f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_80eb75b1f909df9f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_80eb75b1f909df9f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_80eb75b1f909df9f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_80eb75b1f909df9f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_80eb75b1f909df9f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_80eb75b1f909df9f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_80eb75b1f909df9f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_80eb75b1f909df9f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_80eb75b1f909df9f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_80eb75b1f909df9f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_80eb75b1f909df9f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_80eb75b1f909df9f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_80eb75b1f909df9f)]
    fn rust_80eb75b1f909df9f(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_80eb75b1f909df9f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_80eb75b1f909df9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_80EB75B1F909DF9F,
        GROUP_NAME,
        "count_rust_string_80eb75b1f909df9f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_80eb75b1f909df9f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_80eb75b1f909df9f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_80eb75b1f909df9f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_80eb75b1f909df9f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_80eb75b1f909df9f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_80eb75b1f909df9f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_80eb75b1f909df9f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_80eb75b1f909df9f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_80eb75b1f909df9f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_80eb75b1f909df9f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_80eb75b1f909df9f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_80eb75b1f909df9f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_80eb75b1f909df9f)]
    fn reference_80eb75b1f909df9f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_80eb75b1f909df9f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_84f28978769e6400(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_84F28978769E6400,
        GROUP_NAME,
        "count_rust_yarnpkg_84f28978769e6400"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_84f28978769e6400)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_84f28978769e6400)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_84f28978769e6400)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_84f28978769e6400)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_84f28978769e6400)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_84f28978769e6400)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_84f28978769e6400)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_84f28978769e6400)]
    #[bench::space_run(args = (8usize), setup = setup_rust_84f28978769e6400)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_84f28978769e6400)]
    #[bench::alternating(args = (10usize), setup = setup_rust_84f28978769e6400)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_84f28978769e6400)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_84f28978769e6400)]
    fn rust_84f28978769e6400(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_84f28978769e6400"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_84f28978769e6400(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_84F28978769E6400,
        GROUP_NAME,
        "count_rust_yarnpkg_84f28978769e6400"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_84f28978769e6400)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_84f28978769e6400)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_84f28978769e6400)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_84f28978769e6400)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_84f28978769e6400)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_84f28978769e6400)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_84f28978769e6400)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_84f28978769e6400)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_84f28978769e6400)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_84f28978769e6400)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_84f28978769e6400)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_84f28978769e6400)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_84f28978769e6400)]
    fn reference_84f28978769e6400(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_84f28978769e6400"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_866e2cc172d0fe4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_866E2CC172D0FE4C,
        GROUP_NAME,
        "count_rust_waiting_for_the_debugger_866e2cc172d0fe4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_866e2cc172d0fe4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_866e2cc172d0fe4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_866e2cc172d0fe4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_866e2cc172d0fe4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_866e2cc172d0fe4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_866e2cc172d0fe4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_866e2cc172d0fe4c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_866e2cc172d0fe4c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_866e2cc172d0fe4c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_866e2cc172d0fe4c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_866e2cc172d0fe4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_866e2cc172d0fe4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_866e2cc172d0fe4c)]
    fn rust_866e2cc172d0fe4c(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_866e2cc172d0fe4c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_866e2cc172d0fe4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_866E2CC172D0FE4C,
        GROUP_NAME,
        "count_rust_waiting_for_the_debugger_866e2cc172d0fe4c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_866e2cc172d0fe4c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_866e2cc172d0fe4c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_866e2cc172d0fe4c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_866e2cc172d0fe4c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_866e2cc172d0fe4c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_866e2cc172d0fe4c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_866e2cc172d0fe4c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_866e2cc172d0fe4c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_866e2cc172d0fe4c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_866e2cc172d0fe4c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_866e2cc172d0fe4c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_866e2cc172d0fe4c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_866e2cc172d0fe4c)]
    fn reference_866e2cc172d0fe4c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_866e2cc172d0fe4c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_87b2c6d860ef9777(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_87B2C6D860EF9777,
        GROUP_NAME,
        "count_rust_pattern_87b2c6d860ef9777"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_87b2c6d860ef9777)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_87b2c6d860ef9777)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_87b2c6d860ef9777)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_87b2c6d860ef9777)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_87b2c6d860ef9777)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_87b2c6d860ef9777)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_87b2c6d860ef9777)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_87b2c6d860ef9777)]
    #[bench::space_run(args = (8usize), setup = setup_rust_87b2c6d860ef9777)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_87b2c6d860ef9777)]
    #[bench::alternating(args = (10usize), setup = setup_rust_87b2c6d860ef9777)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_87b2c6d860ef9777)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_87b2c6d860ef9777)]
    fn rust_87b2c6d860ef9777(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_87b2c6d860ef9777"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_87b2c6d860ef9777(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_87B2C6D860EF9777,
        GROUP_NAME,
        "count_rust_pattern_87b2c6d860ef9777"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_87b2c6d860ef9777)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_87b2c6d860ef9777)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_87b2c6d860ef9777)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_87b2c6d860ef9777)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_87b2c6d860ef9777)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_87b2c6d860ef9777)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_87b2c6d860ef9777)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_87b2c6d860ef9777)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_87b2c6d860ef9777)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_87b2c6d860ef9777)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_87b2c6d860ef9777)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_87b2c6d860ef9777)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_87b2c6d860ef9777)]
    fn reference_87b2c6d860ef9777(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_87b2c6d860ef9777"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_897bf83c52f79b66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_897BF83C52F79B66,
        GROUP_NAME,
        "count_rust_pattern_897bf83c52f79b66"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_897bf83c52f79b66)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_897bf83c52f79b66)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_897bf83c52f79b66)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_897bf83c52f79b66)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_897bf83c52f79b66)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_897bf83c52f79b66)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_897bf83c52f79b66)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_897bf83c52f79b66)]
    #[bench::space_run(args = (8usize), setup = setup_rust_897bf83c52f79b66)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_897bf83c52f79b66)]
    #[bench::alternating(args = (10usize), setup = setup_rust_897bf83c52f79b66)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_897bf83c52f79b66)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_897bf83c52f79b66)]
    fn rust_897bf83c52f79b66(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_897bf83c52f79b66"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_897bf83c52f79b66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_897BF83C52F79B66,
        GROUP_NAME,
        "count_rust_pattern_897bf83c52f79b66"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_897bf83c52f79b66)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_897bf83c52f79b66)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_897bf83c52f79b66)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_897bf83c52f79b66)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_897bf83c52f79b66)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_897bf83c52f79b66)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_897bf83c52f79b66)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_897bf83c52f79b66)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_897bf83c52f79b66)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_897bf83c52f79b66)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_897bf83c52f79b66)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_897bf83c52f79b66)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_897bf83c52f79b66)]
    fn reference_897bf83c52f79b66(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_897bf83c52f79b66"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_897f8b53f57914b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_897F8B53F57914B5, GROUP_NAME, "count_rust_star_897f8b53f57914b5")]
    #[bench::empty(args = (0usize), setup = setup_rust_897f8b53f57914b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_897f8b53f57914b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_897f8b53f57914b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_897f8b53f57914b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_897f8b53f57914b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_897f8b53f57914b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_897f8b53f57914b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_897f8b53f57914b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_897f8b53f57914b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_897f8b53f57914b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_897f8b53f57914b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_897f8b53f57914b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_897f8b53f57914b5)]
    fn rust_897f8b53f57914b5(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_897f8b53f57914b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_897f8b53f57914b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_897F8B53F57914B5,
        GROUP_NAME,
        "count_rust_star_897f8b53f57914b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_897f8b53f57914b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_897f8b53f57914b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_897f8b53f57914b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_897f8b53f57914b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_897f8b53f57914b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_897f8b53f57914b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_897f8b53f57914b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_897f8b53f57914b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_897f8b53f57914b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_897f8b53f57914b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_897f8b53f57914b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_897f8b53f57914b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_897f8b53f57914b5)]
    fn reference_897f8b53f57914b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_897f8b53f57914b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8a554bb90fbd5733(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8A554BB90FBD5733,
        GROUP_NAME,
        "count_rust_esm_bundler_8a554bb90fbd5733"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8a554bb90fbd5733)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8a554bb90fbd5733)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8a554bb90fbd5733)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8a554bb90fbd5733)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8a554bb90fbd5733)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8a554bb90fbd5733)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8a554bb90fbd5733)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8a554bb90fbd5733)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8a554bb90fbd5733)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8a554bb90fbd5733)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8a554bb90fbd5733)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8a554bb90fbd5733)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8a554bb90fbd5733)]
    fn rust_8a554bb90fbd5733(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8a554bb90fbd5733"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8a554bb90fbd5733(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8A554BB90FBD5733,
        GROUP_NAME,
        "count_rust_esm_bundler_8a554bb90fbd5733"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8a554bb90fbd5733)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8a554bb90fbd5733)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8a554bb90fbd5733)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8a554bb90fbd5733)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8a554bb90fbd5733)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8a554bb90fbd5733)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8a554bb90fbd5733)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8a554bb90fbd5733)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8a554bb90fbd5733)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8a554bb90fbd5733)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8a554bb90fbd5733)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8a554bb90fbd5733)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8a554bb90fbd5733)]
    fn reference_8a554bb90fbd5733(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8a554bb90fbd5733"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8ee04fca833554c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8EE04FCA833554C2,
        GROUP_NAME,
        "count_rust_position_8ee04fca833554c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8ee04fca833554c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8ee04fca833554c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8ee04fca833554c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8ee04fca833554c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8ee04fca833554c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8ee04fca833554c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8ee04fca833554c2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8ee04fca833554c2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8ee04fca833554c2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8ee04fca833554c2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8ee04fca833554c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8ee04fca833554c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8ee04fca833554c2)]
    fn rust_8ee04fca833554c2(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8ee04fca833554c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8ee04fca833554c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8EE04FCA833554C2,
        GROUP_NAME,
        "count_rust_position_8ee04fca833554c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8ee04fca833554c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8ee04fca833554c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8ee04fca833554c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8ee04fca833554c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8ee04fca833554c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8ee04fca833554c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8ee04fca833554c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8ee04fca833554c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8ee04fca833554c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8ee04fca833554c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8ee04fca833554c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8ee04fca833554c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8ee04fca833554c2)]
    fn reference_8ee04fca833554c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8ee04fca833554c2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9404e085e6028666(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9404E085E6028666,
        GROUP_NAME,
        "count_rust_license_9404e085e6028666"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9404e085e6028666)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9404e085e6028666)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9404e085e6028666)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9404e085e6028666)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9404e085e6028666)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9404e085e6028666)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9404e085e6028666)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9404e085e6028666)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9404e085e6028666)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9404e085e6028666)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9404e085e6028666)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9404e085e6028666)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9404e085e6028666)]
    fn rust_9404e085e6028666(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9404e085e6028666"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9404e085e6028666(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9404E085E6028666,
        GROUP_NAME,
        "count_rust_license_9404e085e6028666"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9404e085e6028666)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9404e085e6028666)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9404e085e6028666)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9404e085e6028666)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9404e085e6028666)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9404e085e6028666)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9404e085e6028666)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9404e085e6028666)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9404e085e6028666)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9404e085e6028666)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9404e085e6028666)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9404e085e6028666)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9404e085e6028666)]
    fn reference_9404e085e6028666(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9404e085e6028666"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_943c163cbefda5cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_943C163CBEFDA5CF, GROUP_NAME, "count_rust_pnpm_943c163cbefda5cf")]
    #[bench::empty(args = (0usize), setup = setup_rust_943c163cbefda5cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_943c163cbefda5cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_943c163cbefda5cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_943c163cbefda5cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_943c163cbefda5cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_943c163cbefda5cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_943c163cbefda5cf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_943c163cbefda5cf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_943c163cbefda5cf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_943c163cbefda5cf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_943c163cbefda5cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_943c163cbefda5cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_943c163cbefda5cf)]
    fn rust_943c163cbefda5cf(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_943c163cbefda5cf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_943c163cbefda5cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_943C163CBEFDA5CF,
        GROUP_NAME,
        "count_rust_pnpm_943c163cbefda5cf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_943c163cbefda5cf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_943c163cbefda5cf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_943c163cbefda5cf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_943c163cbefda5cf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_943c163cbefda5cf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_943c163cbefda5cf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_943c163cbefda5cf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_943c163cbefda5cf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_943c163cbefda5cf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_943c163cbefda5cf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_943c163cbefda5cf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_943c163cbefda5cf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_943c163cbefda5cf)]
    fn reference_943c163cbefda5cf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_943c163cbefda5cf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9622ceb14fe6dd20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9622CEB14FE6DD20, GROUP_NAME, "count_rust_mode_9622ceb14fe6dd20")]
    #[bench::empty(args = (0usize), setup = setup_rust_9622ceb14fe6dd20)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9622ceb14fe6dd20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9622ceb14fe6dd20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9622ceb14fe6dd20)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9622ceb14fe6dd20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9622ceb14fe6dd20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9622ceb14fe6dd20)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9622ceb14fe6dd20)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9622ceb14fe6dd20)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9622ceb14fe6dd20)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9622ceb14fe6dd20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9622ceb14fe6dd20)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9622ceb14fe6dd20)]
    fn rust_9622ceb14fe6dd20(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9622ceb14fe6dd20"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9622ceb14fe6dd20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9622CEB14FE6DD20,
        GROUP_NAME,
        "count_rust_mode_9622ceb14fe6dd20"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9622ceb14fe6dd20)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9622ceb14fe6dd20)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9622ceb14fe6dd20)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9622ceb14fe6dd20)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9622ceb14fe6dd20)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9622ceb14fe6dd20)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9622ceb14fe6dd20)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9622ceb14fe6dd20)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9622ceb14fe6dd20)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9622ceb14fe6dd20)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9622ceb14fe6dd20)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9622ceb14fe6dd20)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9622ceb14fe6dd20)]
    fn reference_9622ceb14fe6dd20(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9622ceb14fe6dd20"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9707249f055fc6a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9707249F055FC6A4, GROUP_NAME, "count_rust_body_9707249f055fc6a4")]
    #[bench::empty(args = (0usize), setup = setup_rust_9707249f055fc6a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9707249f055fc6a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9707249f055fc6a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9707249f055fc6a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9707249f055fc6a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9707249f055fc6a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9707249f055fc6a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9707249f055fc6a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9707249f055fc6a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9707249f055fc6a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9707249f055fc6a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9707249f055fc6a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9707249f055fc6a4)]
    fn rust_9707249f055fc6a4(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9707249f055fc6a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9707249f055fc6a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9707249F055FC6A4,
        GROUP_NAME,
        "count_rust_body_9707249f055fc6a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9707249f055fc6a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9707249f055fc6a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9707249f055fc6a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9707249f055fc6a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9707249f055fc6a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9707249f055fc6a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9707249f055fc6a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9707249f055fc6a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9707249f055fc6a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9707249f055fc6a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9707249f055fc6a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9707249f055fc6a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9707249f055fc6a4)]
    fn reference_9707249f055fc6a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9707249f055fc6a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_98be53638dab1493(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_98BE53638DAB1493,
        GROUP_NAME,
        "count_rust_apache_98be53638dab1493"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_98be53638dab1493)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_98be53638dab1493)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_98be53638dab1493)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_98be53638dab1493)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_98be53638dab1493)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_98be53638dab1493)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_98be53638dab1493)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_98be53638dab1493)]
    #[bench::space_run(args = (8usize), setup = setup_rust_98be53638dab1493)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_98be53638dab1493)]
    #[bench::alternating(args = (10usize), setup = setup_rust_98be53638dab1493)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_98be53638dab1493)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_98be53638dab1493)]
    fn rust_98be53638dab1493(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_98be53638dab1493"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_98be53638dab1493(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_98BE53638DAB1493,
        GROUP_NAME,
        "count_rust_apache_98be53638dab1493"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_98be53638dab1493)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_98be53638dab1493)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_98be53638dab1493)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_98be53638dab1493)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_98be53638dab1493)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_98be53638dab1493)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_98be53638dab1493)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_98be53638dab1493)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_98be53638dab1493)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_98be53638dab1493)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_98be53638dab1493)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_98be53638dab1493)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_98be53638dab1493)]
    fn reference_98be53638dab1493(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_98be53638dab1493"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9977d117b71711b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9977D117B71711B0, GROUP_NAME, "count_rust_2f_9977d117b71711b0")]
    #[bench::empty(args = (0usize), setup = setup_rust_9977d117b71711b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9977d117b71711b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9977d117b71711b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9977d117b71711b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9977d117b71711b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9977d117b71711b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9977d117b71711b0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9977d117b71711b0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9977d117b71711b0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9977d117b71711b0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9977d117b71711b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9977d117b71711b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9977d117b71711b0)]
    fn rust_9977d117b71711b0(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9977d117b71711b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9977d117b71711b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9977D117B71711B0,
        GROUP_NAME,
        "count_rust_2f_9977d117b71711b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9977d117b71711b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9977d117b71711b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9977d117b71711b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9977d117b71711b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9977d117b71711b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9977d117b71711b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9977d117b71711b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9977d117b71711b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9977d117b71711b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9977d117b71711b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9977d117b71711b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9977d117b71711b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9977d117b71711b0)]
    fn reference_9977d117b71711b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9977d117b71711b0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9977f117b7174810(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9977F117B7174810, GROUP_NAME, "count_rust_2f_9977f117b7174810")]
    #[bench::empty(args = (0usize), setup = setup_rust_9977f117b7174810)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9977f117b7174810)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9977f117b7174810)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9977f117b7174810)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9977f117b7174810)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9977f117b7174810)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9977f117b7174810)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9977f117b7174810)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9977f117b7174810)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9977f117b7174810)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9977f117b7174810)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9977f117b7174810)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9977f117b7174810)]
    fn rust_9977f117b7174810(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9977f117b7174810"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9977f117b7174810(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9977F117B7174810,
        GROUP_NAME,
        "count_rust_2f_9977f117b7174810"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9977f117b7174810)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9977f117b7174810)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9977f117b7174810)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9977f117b7174810)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9977f117b7174810)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9977f117b7174810)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9977f117b7174810)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9977f117b7174810)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9977f117b7174810)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9977f117b7174810)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9977f117b7174810)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9977f117b7174810)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9977f117b7174810)]
    fn reference_9977f117b7174810(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9977f117b7174810"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9977f617b717508f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9977F617B717508F, GROUP_NAME, "count_rust_2c_9977f617b717508f")]
    #[bench::empty(args = (0usize), setup = setup_rust_9977f617b717508f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9977f617b717508f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9977f617b717508f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9977f617b717508f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9977f617b717508f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9977f617b717508f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9977f617b717508f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9977f617b717508f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9977f617b717508f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9977f617b717508f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9977f617b717508f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9977f617b717508f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9977f617b717508f)]
    fn rust_9977f617b717508f(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9977f617b717508f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9977f617b717508f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9977F617B717508F,
        GROUP_NAME,
        "count_rust_2c_9977f617b717508f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9977f617b717508f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9977f617b717508f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9977f617b717508f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9977f617b717508f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9977f617b717508f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9977f617b717508f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9977f617b717508f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9977f617b717508f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9977f617b717508f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9977f617b717508f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9977f617b717508f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9977f617b717508f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9977f617b717508f)]
    fn reference_9977f617b717508f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9977f617b717508f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_99780317b71766a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_99780317B71766A6, GROUP_NAME, "count_rust_24_99780317b71766a6")]
    #[bench::empty(args = (0usize), setup = setup_rust_99780317b71766a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_99780317b71766a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_99780317b71766a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_99780317b71766a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_99780317b71766a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_99780317b71766a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_99780317b71766a6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_99780317b71766a6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_99780317b71766a6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_99780317b71766a6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_99780317b71766a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_99780317b71766a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_99780317b71766a6)]
    fn rust_99780317b71766a6(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_99780317b71766a6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_99780317b71766a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_99780317B71766A6,
        GROUP_NAME,
        "count_rust_24_99780317b71766a6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_99780317b71766a6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_99780317b71766a6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_99780317b71766a6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_99780317b71766a6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_99780317b71766a6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_99780317b71766a6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_99780317b71766a6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_99780317b71766a6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_99780317b71766a6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_99780317b71766a6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_99780317b71766a6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_99780317b71766a6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_99780317b71766a6)]
    fn reference_99780317b71766a6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_99780317b71766a6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_99780717b7176d72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_99780717B7176D72, GROUP_NAME, "count_rust_20_99780717b7176d72")]
    #[bench::empty(args = (0usize), setup = setup_rust_99780717b7176d72)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_99780717b7176d72)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_99780717b7176d72)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_99780717b7176d72)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_99780717b7176d72)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_99780717b7176d72)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_99780717b7176d72)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_99780717b7176d72)]
    #[bench::space_run(args = (8usize), setup = setup_rust_99780717b7176d72)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_99780717b7176d72)]
    #[bench::alternating(args = (10usize), setup = setup_rust_99780717b7176d72)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_99780717b7176d72)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_99780717b7176d72)]
    fn rust_99780717b7176d72(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_99780717b7176d72"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_99780717b7176d72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_99780717B7176D72,
        GROUP_NAME,
        "count_rust_20_99780717b7176d72"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_99780717b7176d72)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_99780717b7176d72)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_99780717b7176d72)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_99780717b7176d72)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_99780717b7176d72)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_99780717b7176d72)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_99780717b7176d72)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_99780717b7176d72)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_99780717b7176d72)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_99780717b7176d72)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_99780717b7176d72)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_99780717b7176d72)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_99780717b7176d72)]
    fn reference_99780717b7176d72(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_99780717b7176d72"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_997bdc17b71b0d38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_997BDC17B71B0D38, GROUP_NAME, "count_rust_3a_997bdc17b71b0d38")]
    #[bench::empty(args = (0usize), setup = setup_rust_997bdc17b71b0d38)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_997bdc17b71b0d38)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_997bdc17b71b0d38)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_997bdc17b71b0d38)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_997bdc17b71b0d38)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_997bdc17b71b0d38)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_997bdc17b71b0d38)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_997bdc17b71b0d38)]
    #[bench::space_run(args = (8usize), setup = setup_rust_997bdc17b71b0d38)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_997bdc17b71b0d38)]
    #[bench::alternating(args = (10usize), setup = setup_rust_997bdc17b71b0d38)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_997bdc17b71b0d38)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_997bdc17b71b0d38)]
    fn rust_997bdc17b71b0d38(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_997bdc17b71b0d38"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_997bdc17b71b0d38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_997BDC17B71B0D38,
        GROUP_NAME,
        "count_rust_3a_997bdc17b71b0d38"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_997bdc17b71b0d38)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_997bdc17b71b0d38)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_997bdc17b71b0d38)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_997bdc17b71b0d38)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_997bdc17b71b0d38)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_997bdc17b71b0d38)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_997bdc17b71b0d38)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_997bdc17b71b0d38)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_997bdc17b71b0d38)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_997bdc17b71b0d38)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_997bdc17b71b0d38)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_997bdc17b71b0d38)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_997bdc17b71b0d38)]
    fn reference_997bdc17b71b0d38(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_997bdc17b71b0d38"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9982a417b720ccbe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9982A417B720CCBE, GROUP_NAME, "count_rust_5e_9982a417b720ccbe")]
    #[bench::empty(args = (0usize), setup = setup_rust_9982a417b720ccbe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9982a417b720ccbe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9982a417b720ccbe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9982a417b720ccbe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9982a417b720ccbe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9982a417b720ccbe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9982a417b720ccbe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9982a417b720ccbe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9982a417b720ccbe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9982a417b720ccbe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9982a417b720ccbe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9982a417b720ccbe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9982a417b720ccbe)]
    fn rust_9982a417b720ccbe(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9982a417b720ccbe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9982a417b720ccbe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9982A417B720CCBE,
        GROUP_NAME,
        "count_rust_5e_9982a417b720ccbe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9982a417b720ccbe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9982a417b720ccbe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9982a417b720ccbe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9982a417b720ccbe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9982a417b720ccbe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9982a417b720ccbe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9982a417b720ccbe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9982a417b720ccbe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9982a417b720ccbe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9982a417b720ccbe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9982a417b720ccbe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9982a417b720ccbe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9982a417b720ccbe)]
    fn reference_9982a417b720ccbe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9982a417b720ccbe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9982a517b720ce71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9982A517B720CE71, GROUP_NAME, "count_rust_5d_9982a517b720ce71")]
    #[bench::empty(args = (0usize), setup = setup_rust_9982a517b720ce71)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9982a517b720ce71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9982a517b720ce71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9982a517b720ce71)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9982a517b720ce71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9982a517b720ce71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9982a517b720ce71)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9982a517b720ce71)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9982a517b720ce71)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9982a517b720ce71)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9982a517b720ce71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9982a517b720ce71)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9982a517b720ce71)]
    fn rust_9982a517b720ce71(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9982a517b720ce71"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9982a517b720ce71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9982A517B720CE71,
        GROUP_NAME,
        "count_rust_5d_9982a517b720ce71"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9982a517b720ce71)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9982a517b720ce71)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9982a517b720ce71)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9982a517b720ce71)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9982a517b720ce71)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9982a517b720ce71)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9982a517b720ce71)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9982a517b720ce71)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9982a517b720ce71)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9982a517b720ce71)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9982a517b720ce71)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9982a517b720ce71)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9982a517b720ce71)]
    fn reference_9982a517b720ce71(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9982a517b720ce71"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9982a617b720d024(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9982A617B720D024, GROUP_NAME, "count_rust_5c_9982a617b720d024")]
    #[bench::empty(args = (0usize), setup = setup_rust_9982a617b720d024)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9982a617b720d024)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9982a617b720d024)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9982a617b720d024)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9982a617b720d024)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9982a617b720d024)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9982a617b720d024)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9982a617b720d024)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9982a617b720d024)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9982a617b720d024)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9982a617b720d024)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9982a617b720d024)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9982a617b720d024)]
    fn rust_9982a617b720d024(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9982a617b720d024"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9982a617b720d024(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9982A617B720D024,
        GROUP_NAME,
        "count_rust_5c_9982a617b720d024"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9982a617b720d024)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9982a617b720d024)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9982a617b720d024)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9982a617b720d024)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9982a617b720d024)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9982a617b720d024)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9982a617b720d024)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9982a617b720d024)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9982a617b720d024)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9982a617b720d024)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9982a617b720d024)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9982a617b720d024)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9982a617b720d024)]
    fn reference_9982a617b720d024(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9982a617b720d024"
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
                criterion::BenchmarkId::new(RUST_6F82E2EA6F04DA53.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6f82e2ea6f04da53(regime);
                    bencher.iter(|| rust_6f82e2ea6f04da53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6F82E2EA6F04DA53.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6f82e2ea6f04da53(regime);
                    bencher.iter(|| reference_6f82e2ea6f04da53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_70410A18303F4472.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_70410a18303f4472(regime);
                    bencher.iter(|| rust_70410a18303f4472(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_70410A18303F4472.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_70410a18303f4472(regime);
                    bencher.iter(|| reference_70410a18303f4472(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_72CE31D6E93DA323.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_72ce31d6e93da323(regime);
                    bencher.iter(|| rust_72ce31d6e93da323(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_72CE31D6E93DA323.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_72ce31d6e93da323(regime);
                    bencher.iter(|| reference_72ce31d6e93da323(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_74DCD319E65636C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_74dcd319e65636c0(regime);
                    bencher.iter(|| rust_74dcd319e65636c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_74DCD319E65636C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_74dcd319e65636c0(regime);
                    bencher.iter(|| reference_74dcd319e65636c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_74E260F2AFD520F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_74e260f2afd520f0(regime);
                    bencher.iter(|| rust_74e260f2afd520f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_74E260F2AFD520F0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_74e260f2afd520f0(regime);
                    bencher.iter(|| reference_74e260f2afd520f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_784F2C7A4126B683.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_784f2c7a4126b683(regime);
                    bencher.iter(|| rust_784f2c7a4126b683(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_784F2C7A4126B683.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_784f2c7a4126b683(regime);
                    bencher.iter(|| reference_784f2c7a4126b683(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_78D33FD8BB7911A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_78d33fd8bb7911a9(regime);
                    bencher.iter(|| rust_78d33fd8bb7911a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_78D33FD8BB7911A9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_78d33fd8bb7911a9(regime);
                    bencher.iter(|| reference_78d33fd8bb7911a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_791B23124F119B8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_791b23124f119b8d(regime);
                    bencher.iter(|| rust_791b23124f119b8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_791B23124F119B8D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_791b23124f119b8d(regime);
                    bencher.iter(|| reference_791b23124f119b8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7F2B6C605332DD30.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7f2b6c605332dd30(regime);
                    bencher.iter(|| rust_7f2b6c605332dd30(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7F2B6C605332DD30.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7f2b6c605332dd30(regime);
                    bencher.iter(|| reference_7f2b6c605332dd30(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7FB43557B54149CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7fb43557b54149ce(regime);
                    bencher.iter(|| rust_7fb43557b54149ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7FB43557B54149CE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7fb43557b54149ce(regime);
                    bencher.iter(|| reference_7fb43557b54149ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_80EB75B1F909DF9F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_80eb75b1f909df9f(regime);
                    bencher.iter(|| rust_80eb75b1f909df9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_80EB75B1F909DF9F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_80eb75b1f909df9f(regime);
                    bencher.iter(|| reference_80eb75b1f909df9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_84F28978769E6400.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_84f28978769e6400(regime);
                    bencher.iter(|| rust_84f28978769e6400(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_84F28978769E6400.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_84f28978769e6400(regime);
                    bencher.iter(|| reference_84f28978769e6400(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_866E2CC172D0FE4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_866e2cc172d0fe4c(regime);
                    bencher.iter(|| rust_866e2cc172d0fe4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_866E2CC172D0FE4C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_866e2cc172d0fe4c(regime);
                    bencher.iter(|| reference_866e2cc172d0fe4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_87B2C6D860EF9777.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_87b2c6d860ef9777(regime);
                    bencher.iter(|| rust_87b2c6d860ef9777(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_87B2C6D860EF9777.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_87b2c6d860ef9777(regime);
                    bencher.iter(|| reference_87b2c6d860ef9777(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_897BF83C52F79B66.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_897bf83c52f79b66(regime);
                    bencher.iter(|| rust_897bf83c52f79b66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_897BF83C52F79B66.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_897bf83c52f79b66(regime);
                    bencher.iter(|| reference_897bf83c52f79b66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_897F8B53F57914B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_897f8b53f57914b5(regime);
                    bencher.iter(|| rust_897f8b53f57914b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_897F8B53F57914B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_897f8b53f57914b5(regime);
                    bencher.iter(|| reference_897f8b53f57914b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8A554BB90FBD5733.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8a554bb90fbd5733(regime);
                    bencher.iter(|| rust_8a554bb90fbd5733(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8A554BB90FBD5733.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8a554bb90fbd5733(regime);
                    bencher.iter(|| reference_8a554bb90fbd5733(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8EE04FCA833554C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8ee04fca833554c2(regime);
                    bencher.iter(|| rust_8ee04fca833554c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8EE04FCA833554C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8ee04fca833554c2(regime);
                    bencher.iter(|| reference_8ee04fca833554c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9404E085E6028666.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9404e085e6028666(regime);
                    bencher.iter(|| rust_9404e085e6028666(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9404E085E6028666.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9404e085e6028666(regime);
                    bencher.iter(|| reference_9404e085e6028666(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_943C163CBEFDA5CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_943c163cbefda5cf(regime);
                    bencher.iter(|| rust_943c163cbefda5cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_943C163CBEFDA5CF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_943c163cbefda5cf(regime);
                    bencher.iter(|| reference_943c163cbefda5cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9622CEB14FE6DD20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9622ceb14fe6dd20(regime);
                    bencher.iter(|| rust_9622ceb14fe6dd20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9622CEB14FE6DD20.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9622ceb14fe6dd20(regime);
                    bencher.iter(|| reference_9622ceb14fe6dd20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9707249F055FC6A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9707249f055fc6a4(regime);
                    bencher.iter(|| rust_9707249f055fc6a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9707249F055FC6A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9707249f055fc6a4(regime);
                    bencher.iter(|| reference_9707249f055fc6a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_98BE53638DAB1493.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_98be53638dab1493(regime);
                    bencher.iter(|| rust_98be53638dab1493(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_98BE53638DAB1493.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_98be53638dab1493(regime);
                    bencher.iter(|| reference_98be53638dab1493(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9977D117B71711B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9977d117b71711b0(regime);
                    bencher.iter(|| rust_9977d117b71711b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9977D117B71711B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9977d117b71711b0(regime);
                    bencher.iter(|| reference_9977d117b71711b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9977F117B7174810.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9977f117b7174810(regime);
                    bencher.iter(|| rust_9977f117b7174810(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9977F117B7174810.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9977f117b7174810(regime);
                    bencher.iter(|| reference_9977f117b7174810(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9977F617B717508F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9977f617b717508f(regime);
                    bencher.iter(|| rust_9977f617b717508f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9977F617B717508F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9977f617b717508f(regime);
                    bencher.iter(|| reference_9977f617b717508f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_99780317B71766A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_99780317b71766a6(regime);
                    bencher.iter(|| rust_99780317b71766a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_99780317B71766A6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_99780317b71766a6(regime);
                    bencher.iter(|| reference_99780317b71766a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_99780717B7176D72.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_99780717b7176d72(regime);
                    bencher.iter(|| rust_99780717b7176d72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_99780717B7176D72.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_99780717b7176d72(regime);
                    bencher.iter(|| reference_99780717b7176d72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_997BDC17B71B0D38.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_997bdc17b71b0d38(regime);
                    bencher.iter(|| rust_997bdc17b71b0d38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_997BDC17B71B0D38.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_997bdc17b71b0d38(regime);
                    bencher.iter(|| reference_997bdc17b71b0d38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9982A417B720CCBE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9982a417b720ccbe(regime);
                    bencher.iter(|| rust_9982a417b720ccbe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9982A417B720CCBE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9982a417b720ccbe(regime);
                    bencher.iter(|| reference_9982a417b720ccbe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9982A517B720CE71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9982a517b720ce71(regime);
                    bencher.iter(|| rust_9982a517b720ce71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9982A517B720CE71.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9982a517b720ce71(regime);
                    bencher.iter(|| reference_9982a517b720ce71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9982A617B720D024.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9982a617b720d024(regime);
                    bencher.iter(|| rust_9982a617b720d024(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9982A617B720D024.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9982a617b720d024(regime);
                    bencher.iter(|| reference_9982a617b720d024(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_6F82E2EA6F04DA53 , REFERENCE_6F82E2EA6F04DA53 , RUST_70410A18303F4472 , REFERENCE_70410A18303F4472 , RUST_72CE31D6E93DA323 , REFERENCE_72CE31D6E93DA323 , RUST_74DCD319E65636C0 , REFERENCE_74DCD319E65636C0 , RUST_74E260F2AFD520F0 , REFERENCE_74E260F2AFD520F0 , RUST_784F2C7A4126B683 , REFERENCE_784F2C7A4126B683 , RUST_78D33FD8BB7911A9 , REFERENCE_78D33FD8BB7911A9 , RUST_791B23124F119B8D , REFERENCE_791B23124F119B8D , RUST_7F2B6C605332DD30 , REFERENCE_7F2B6C605332DD30 , RUST_7FB43557B54149CE , REFERENCE_7FB43557B54149CE , RUST_80EB75B1F909DF9F , REFERENCE_80EB75B1F909DF9F , RUST_84F28978769E6400 , REFERENCE_84F28978769E6400 , RUST_866E2CC172D0FE4C , REFERENCE_866E2CC172D0FE4C , RUST_87B2C6D860EF9777 , REFERENCE_87B2C6D860EF9777 , RUST_897BF83C52F79B66 , REFERENCE_897BF83C52F79B66 , RUST_897F8B53F57914B5 , REFERENCE_897F8B53F57914B5 , RUST_8A554BB90FBD5733 , REFERENCE_8A554BB90FBD5733 , RUST_8EE04FCA833554C2 , REFERENCE_8EE04FCA833554C2 , RUST_9404E085E6028666 , REFERENCE_9404E085E6028666 , RUST_943C163CBEFDA5CF , REFERENCE_943C163CBEFDA5CF , RUST_9622CEB14FE6DD20 , REFERENCE_9622CEB14FE6DD20 , RUST_9707249F055FC6A4 , REFERENCE_9707249F055FC6A4 , RUST_98BE53638DAB1493 , REFERENCE_98BE53638DAB1493 , RUST_9977D117B71711B0 , REFERENCE_9977D117B71711B0 , RUST_9977F117B7174810 , REFERENCE_9977F117B7174810 , RUST_9977F617B717508F , REFERENCE_9977F617B717508F , RUST_99780317B71766A6 , REFERENCE_99780317B71766A6 , RUST_99780717B7176D72 , REFERENCE_99780717B7176D72 , RUST_997BDC17B71B0D38 , REFERENCE_997BDC17B71B0D38 , RUST_9982A417B720CCBE , REFERENCE_9982A417B720CCBE , RUST_9982A517B720CE71 , REFERENCE_9982A517B720CE71 , RUST_9982A617B720D024 , REFERENCE_9982A617B720D024] , } , } ,);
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
