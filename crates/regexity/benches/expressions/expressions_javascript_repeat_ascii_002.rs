//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_repeat_ascii_002";
regexity::regex!(Native0, "[ \\t\\n\\r\\f]+", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "[ \\t\\n\\r\\f]+", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "[\\t\\n\\f\\r ]+", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "[\\t\\n\\f\\r ]+", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "[ \\n]+", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "[ \\n]+", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "[ \\t\\r\\n]+", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "[ \\t\\r\\n]+", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "[\\n\\r]+", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "[\\n\\r]+", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "[a-zA-Z]+", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "[a-zA-Z]+", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "[\\t\\n]+", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "[\\t\\n]+", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "[, \\t\\n\\r\\u000C]+", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "[, \\t\\n\\r\\u000C]+", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "[\\u0000-\\u0008\\u000a-\\u001f\\u007f]+",
    dialect = JavaScript
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "[\\u0000-\\u0008\\u000a-\\u001f\\u007f]+",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "[\\x00-\\x2C\\x2E-\\x2F\\x3A-\\x40\\x5B-\\x60\\x7B-\\x7F]+",
    dialect = JavaScript
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "[\\x00-\\x2C\\x2E-\\x2F\\x3A-\\x40\\x5B-\\x60\\x7B-\\x7F]+",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "[-_]+", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "[-_]+", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "[/\\\\]+", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "[/\\\\]+", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "[\\r\\n]+", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "[\\r\\n]+", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "[ \\t\\n\\r\\u000C]+", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "[ \\t\\n\\r\\u000C]+", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "!+", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "!+", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, " +", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, " +", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "\\/{2,}", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\/{2,}", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "_+", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "_+", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "X+", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "X+", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\n{2,}", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\n{2,}", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\n{3,}", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\n{3,}", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "!{2,}", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "!{2,}", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\/+", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\/+", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\\\+", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\\\+", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\t+", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\t+", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "\\n+", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\n+", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "-{2,}", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "-{2,}", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "\\*{2,}", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\*{2,}", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, " {2}", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, " {2}", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "\\/{2,9}", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\/{2,9}", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\.*", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\.*", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
static ENTRIES: [support::Entry; 31usize] = [
    support::Entry {
        local: 0usize,
        index: 5301usize,
        id: "5edcddf1991b64f0",
        pattern: "[ \\t\\n\\r\\f]+",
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
        index: 5752usize,
        id: "7e6f2d0b48c571cc",
        pattern: "[\\t\\n\\f\\r ]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/html/syntax.js",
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
        index: 5297usize,
        id: "99c94334e08d5cec",
        pattern: "[ \\n]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/config/lib/definitions/definition.js",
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
        index: 5303usize,
        id: "9d018b6f78b950f2",
        pattern: "[ \\t\\r\\n]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
        index: 5687usize,
        id: "a792a456964002f6",
        pattern: "[\\n\\r]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/lockfile/fs/src/gitMergeFile.ts",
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
        index: 6172usize,
        id: "a9ea1217ef223b4a",
        pattern: "[a-zA-Z]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/1-parse/read/style.js",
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
        index: 5761usize,
        id: "abba22f170b71a58",
        pattern: "[\\t\\n]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-markdown/print/mdast.js",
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
        index: 5417usize,
        id: "d3c2c3d324906e88",
        pattern: "[, \\t\\n\\r\\u000C]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/html/syntax.js",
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
        index: 5766usize,
        id: "dfe1468b1f6fd408",
        pattern: "[\\u0000-\\u0008\\u000a-\\u001f\\u007f]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/helpers/sanitizeHeaderValue.js",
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
        index: 5818usize,
        id: "e1964b3e24401034",
        pattern: "[\\x00-\\x2C\\x2E-\\x2F\\x3A-\\x40\\x5B-\\x60\\x7B-\\x7F]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/tools/backend/tab.ts",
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
        index: 5446usize,
        id: "e212948f08e010f6",
        pattern: "[-_]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/language-tools/language-server/src/core/utils.ts",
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
        index: 5475usize,
        id: "eeb697627480f987",
        pattern: "[/\\\\]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-node/src/normalize-path.ts",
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
        index: 5715usize,
        id: "f2fa08febde3b5c6",
        pattern: "[\\r\\n]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/puppeteer/puppeteer/blob/18d58ff50af8075115c1c15916c97c16fac45796/tools/docgen/src/custom_markdown_documenter.ts",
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
        index: 5302usize,
        id: "fea1f1ba569c0e60",
        pattern: "[ \\t\\n\\r\\u000C]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/html/syntax.js",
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
        index: 252usize,
        id: "07c27d07b48c5585",
        pattern: "!+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/NormalModuleFactory.js",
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
        index: 135usize,
        id: "07c59d07b48ec1bc",
        pattern: " +",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright/src/agents/agentParser.ts",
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
        index: 6903usize,
        id: "0826d81d9591f3b2",
        pattern: "\\/{2,}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/internal-helpers/src/path.ts",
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
        index: 12984usize,
        id: "09537d07b5e1039f",
        pattern: "_+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/utils.ts",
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
        index: 5262usize,
        id: "095d7d07b5e95824",
        pattern: "X+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/TemplatedPathPlugin.js",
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
        index: 8104usize,
        id: "6ab980bf8b1a4d7d",
        pattern: "\\n{2,}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/rolldown.dts.config.ts",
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
        index: 8105usize,
        id: "7421a9bf90a49cda",
        pattern: "\\n{3,}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/create-astro/src/actions/template.ts",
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
        index: 258usize,
        id: "93cd93af0985fbc2",
        pattern: "!{2,}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/ContextModuleFactory.js",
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
        index: 6808usize,
        id: "b13e7f1a08771cb5",
        pattern: "\\/+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro-rss/src/util.ts",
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
        index: 7498usize,
        id: "b17edf1a08ada3ca",
        pattern: "\\\\+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/arborist/lib/query-selector-all.js",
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
        index: 8373usize,
        id: "b206ff1a092173c2",
        pattern: "\\t+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-tabs.js",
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
        index: 8067usize,
        id: "b21b5f1a0932bfec",
        pattern: "\\n+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/commands/help-search.js",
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
        index: 3411usize,
        id: "c4a4db795301828e",
        pattern: "-{2,}",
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
        index: 6571usize,
        id: "f6a571fb08470e61",
        pattern: "\\*{2,}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/util/globUtils.js",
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
        index: 250usize,
        id: "250c15727c300685",
        pattern: " {2}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-regex-spaces.js",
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
        index: 6902usize,
        id: "6cc1094527aeaf21",
        pattern: "\\/{2,9}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/socketio/socket.io/blob/ae7fb46e08c5ed964b4a1ea8b1703e816511598e/packages/engine.io-client/lib/contrib/parseuri.ts",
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
        index: 6663usize,
        id: "b141e01a0879f75f",
        pattern: "\\.*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/mock-registry/lib/index.js",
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
];
mod measurements {
    use super::*;
    fn setup_rust_5edcddf1991b64f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5EDCDDF1991B64F0,
        GROUP_NAME,
        "count_rust_t_n_r_f_5edcddf1991b64f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5edcddf1991b64f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5edcddf1991b64f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5edcddf1991b64f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5edcddf1991b64f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5edcddf1991b64f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5edcddf1991b64f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5edcddf1991b64f0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5edcddf1991b64f0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5edcddf1991b64f0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5edcddf1991b64f0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5edcddf1991b64f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5edcddf1991b64f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5edcddf1991b64f0)]
    fn rust_5edcddf1991b64f0(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5edcddf1991b64f0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5edcddf1991b64f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5EDCDDF1991B64F0,
        GROUP_NAME,
        "count_rust_t_n_r_f_5edcddf1991b64f0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5edcddf1991b64f0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5edcddf1991b64f0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5edcddf1991b64f0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5edcddf1991b64f0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5edcddf1991b64f0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5edcddf1991b64f0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5edcddf1991b64f0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5edcddf1991b64f0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5edcddf1991b64f0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5edcddf1991b64f0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5edcddf1991b64f0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5edcddf1991b64f0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5edcddf1991b64f0)]
    fn reference_5edcddf1991b64f0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5edcddf1991b64f0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7e6f2d0b48c571cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7E6F2D0B48C571CC,
        GROUP_NAME,
        "count_rust_t_n_f_r_7e6f2d0b48c571cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7e6f2d0b48c571cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7e6f2d0b48c571cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7e6f2d0b48c571cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7e6f2d0b48c571cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7e6f2d0b48c571cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7e6f2d0b48c571cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7e6f2d0b48c571cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7e6f2d0b48c571cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7e6f2d0b48c571cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7e6f2d0b48c571cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7e6f2d0b48c571cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7e6f2d0b48c571cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7e6f2d0b48c571cc)]
    fn rust_7e6f2d0b48c571cc(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7e6f2d0b48c571cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7e6f2d0b48c571cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7E6F2D0B48C571CC,
        GROUP_NAME,
        "count_rust_t_n_f_r_7e6f2d0b48c571cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7e6f2d0b48c571cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7e6f2d0b48c571cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7e6f2d0b48c571cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7e6f2d0b48c571cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7e6f2d0b48c571cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7e6f2d0b48c571cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7e6f2d0b48c571cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7e6f2d0b48c571cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7e6f2d0b48c571cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7e6f2d0b48c571cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7e6f2d0b48c571cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7e6f2d0b48c571cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7e6f2d0b48c571cc)]
    fn reference_7e6f2d0b48c571cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7e6f2d0b48c571cc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_99c94334e08d5cec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_99C94334E08D5CEC, GROUP_NAME, "count_rust_n_99c94334e08d5cec")]
    #[bench::empty(args = (0usize), setup = setup_rust_99c94334e08d5cec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_99c94334e08d5cec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_99c94334e08d5cec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_99c94334e08d5cec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_99c94334e08d5cec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_99c94334e08d5cec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_99c94334e08d5cec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_99c94334e08d5cec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_99c94334e08d5cec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_99c94334e08d5cec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_99c94334e08d5cec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_99c94334e08d5cec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_99c94334e08d5cec)]
    fn rust_99c94334e08d5cec(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_99c94334e08d5cec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_99c94334e08d5cec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_99C94334E08D5CEC,
        GROUP_NAME,
        "count_rust_n_99c94334e08d5cec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_99c94334e08d5cec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_99c94334e08d5cec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_99c94334e08d5cec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_99c94334e08d5cec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_99c94334e08d5cec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_99c94334e08d5cec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_99c94334e08d5cec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_99c94334e08d5cec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_99c94334e08d5cec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_99c94334e08d5cec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_99c94334e08d5cec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_99c94334e08d5cec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_99c94334e08d5cec)]
    fn reference_99c94334e08d5cec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_99c94334e08d5cec"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9d018b6f78b950f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9D018B6F78B950F2, GROUP_NAME, "count_rust_t_r_n_9d018b6f78b950f2")]
    #[bench::empty(args = (0usize), setup = setup_rust_9d018b6f78b950f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9d018b6f78b950f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9d018b6f78b950f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9d018b6f78b950f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9d018b6f78b950f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9d018b6f78b950f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9d018b6f78b950f2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9d018b6f78b950f2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9d018b6f78b950f2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9d018b6f78b950f2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9d018b6f78b950f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9d018b6f78b950f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9d018b6f78b950f2)]
    fn rust_9d018b6f78b950f2(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9d018b6f78b950f2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9d018b6f78b950f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9D018B6F78B950F2,
        GROUP_NAME,
        "count_rust_t_r_n_9d018b6f78b950f2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9d018b6f78b950f2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9d018b6f78b950f2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9d018b6f78b950f2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9d018b6f78b950f2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9d018b6f78b950f2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9d018b6f78b950f2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9d018b6f78b950f2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9d018b6f78b950f2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9d018b6f78b950f2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9d018b6f78b950f2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9d018b6f78b950f2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9d018b6f78b950f2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9d018b6f78b950f2)]
    fn reference_9d018b6f78b950f2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9d018b6f78b950f2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a792a456964002f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A792A456964002F6, GROUP_NAME, "count_rust_n_r_a792a456964002f6")]
    #[bench::empty(args = (0usize), setup = setup_rust_a792a456964002f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a792a456964002f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a792a456964002f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a792a456964002f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a792a456964002f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a792a456964002f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a792a456964002f6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a792a456964002f6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a792a456964002f6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a792a456964002f6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a792a456964002f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a792a456964002f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a792a456964002f6)]
    fn rust_a792a456964002f6(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a792a456964002f6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a792a456964002f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A792A456964002F6,
        GROUP_NAME,
        "count_rust_n_r_a792a456964002f6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a792a456964002f6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a792a456964002f6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a792a456964002f6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a792a456964002f6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a792a456964002f6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a792a456964002f6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a792a456964002f6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a792a456964002f6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a792a456964002f6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a792a456964002f6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a792a456964002f6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a792a456964002f6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a792a456964002f6)]
    fn reference_a792a456964002f6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a792a456964002f6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a9ea1217ef223b4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A9EA1217EF223B4A,
        GROUP_NAME,
        "count_rust_a_za_z_a9ea1217ef223b4a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a9ea1217ef223b4a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a9ea1217ef223b4a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a9ea1217ef223b4a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a9ea1217ef223b4a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a9ea1217ef223b4a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a9ea1217ef223b4a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a9ea1217ef223b4a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a9ea1217ef223b4a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a9ea1217ef223b4a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a9ea1217ef223b4a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a9ea1217ef223b4a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a9ea1217ef223b4a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a9ea1217ef223b4a)]
    fn rust_a9ea1217ef223b4a(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a9ea1217ef223b4a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a9ea1217ef223b4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A9EA1217EF223B4A,
        GROUP_NAME,
        "count_rust_a_za_z_a9ea1217ef223b4a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a9ea1217ef223b4a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a9ea1217ef223b4a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a9ea1217ef223b4a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a9ea1217ef223b4a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a9ea1217ef223b4a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a9ea1217ef223b4a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a9ea1217ef223b4a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a9ea1217ef223b4a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a9ea1217ef223b4a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a9ea1217ef223b4a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a9ea1217ef223b4a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a9ea1217ef223b4a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a9ea1217ef223b4a)]
    fn reference_a9ea1217ef223b4a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a9ea1217ef223b4a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_abba22f170b71a58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_ABBA22F170B71A58, GROUP_NAME, "count_rust_t_n_abba22f170b71a58")]
    #[bench::empty(args = (0usize), setup = setup_rust_abba22f170b71a58)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_abba22f170b71a58)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_abba22f170b71a58)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_abba22f170b71a58)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_abba22f170b71a58)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_abba22f170b71a58)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_abba22f170b71a58)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_abba22f170b71a58)]
    #[bench::space_run(args = (8usize), setup = setup_rust_abba22f170b71a58)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_abba22f170b71a58)]
    #[bench::alternating(args = (10usize), setup = setup_rust_abba22f170b71a58)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_abba22f170b71a58)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_abba22f170b71a58)]
    fn rust_abba22f170b71a58(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_abba22f170b71a58"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_abba22f170b71a58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ABBA22F170B71A58,
        GROUP_NAME,
        "count_rust_t_n_abba22f170b71a58"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_abba22f170b71a58)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_abba22f170b71a58)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_abba22f170b71a58)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_abba22f170b71a58)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_abba22f170b71a58)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_abba22f170b71a58)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_abba22f170b71a58)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_abba22f170b71a58)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_abba22f170b71a58)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_abba22f170b71a58)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_abba22f170b71a58)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_abba22f170b71a58)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_abba22f170b71a58)]
    fn reference_abba22f170b71a58(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_abba22f170b71a58"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d3c2c3d324906e88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D3C2C3D324906E88,
        GROUP_NAME,
        "count_rust_t_n_r_u000c_d3c2c3d324906e88"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d3c2c3d324906e88)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d3c2c3d324906e88)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d3c2c3d324906e88)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d3c2c3d324906e88)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d3c2c3d324906e88)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d3c2c3d324906e88)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d3c2c3d324906e88)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d3c2c3d324906e88)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d3c2c3d324906e88)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d3c2c3d324906e88)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d3c2c3d324906e88)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d3c2c3d324906e88)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d3c2c3d324906e88)]
    fn rust_d3c2c3d324906e88(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d3c2c3d324906e88"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d3c2c3d324906e88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D3C2C3D324906E88,
        GROUP_NAME,
        "count_rust_t_n_r_u000c_d3c2c3d324906e88"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d3c2c3d324906e88)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d3c2c3d324906e88)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d3c2c3d324906e88)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d3c2c3d324906e88)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d3c2c3d324906e88)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d3c2c3d324906e88)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d3c2c3d324906e88)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d3c2c3d324906e88)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d3c2c3d324906e88)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d3c2c3d324906e88)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d3c2c3d324906e88)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d3c2c3d324906e88)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d3c2c3d324906e88)]
    fn reference_d3c2c3d324906e88(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d3c2c3d324906e88"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dfe1468b1f6fd408(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DFE1468B1F6FD408,
        GROUP_NAME,
        "count_rust_u0000_u0008_u000a_u001f_dfe1468b1f6fd408"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dfe1468b1f6fd408)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dfe1468b1f6fd408)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dfe1468b1f6fd408)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dfe1468b1f6fd408)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dfe1468b1f6fd408)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dfe1468b1f6fd408)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dfe1468b1f6fd408)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dfe1468b1f6fd408)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dfe1468b1f6fd408)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dfe1468b1f6fd408)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dfe1468b1f6fd408)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dfe1468b1f6fd408)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dfe1468b1f6fd408)]
    fn rust_dfe1468b1f6fd408(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dfe1468b1f6fd408"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dfe1468b1f6fd408(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DFE1468B1F6FD408,
        GROUP_NAME,
        "count_rust_u0000_u0008_u000a_u001f_dfe1468b1f6fd408"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dfe1468b1f6fd408)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dfe1468b1f6fd408)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dfe1468b1f6fd408)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dfe1468b1f6fd408)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dfe1468b1f6fd408)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dfe1468b1f6fd408)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dfe1468b1f6fd408)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dfe1468b1f6fd408)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dfe1468b1f6fd408)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dfe1468b1f6fd408)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dfe1468b1f6fd408)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dfe1468b1f6fd408)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dfe1468b1f6fd408)]
    fn reference_dfe1468b1f6fd408(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dfe1468b1f6fd408"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e1964b3e24401034(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E1964B3E24401034,
        GROUP_NAME,
        "count_rust_x00_x2c_x2e_x2f_e1964b3e24401034"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e1964b3e24401034)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e1964b3e24401034)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e1964b3e24401034)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e1964b3e24401034)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e1964b3e24401034)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e1964b3e24401034)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e1964b3e24401034)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e1964b3e24401034)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e1964b3e24401034)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e1964b3e24401034)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e1964b3e24401034)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e1964b3e24401034)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e1964b3e24401034)]
    fn rust_e1964b3e24401034(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e1964b3e24401034"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e1964b3e24401034(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E1964B3E24401034,
        GROUP_NAME,
        "count_rust_x00_x2c_x2e_x2f_e1964b3e24401034"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e1964b3e24401034)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e1964b3e24401034)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e1964b3e24401034)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e1964b3e24401034)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e1964b3e24401034)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e1964b3e24401034)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e1964b3e24401034)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e1964b3e24401034)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e1964b3e24401034)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e1964b3e24401034)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e1964b3e24401034)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e1964b3e24401034)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e1964b3e24401034)]
    fn reference_e1964b3e24401034(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e1964b3e24401034"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e212948f08e010f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E212948F08E010F6,
        GROUP_NAME,
        "count_rust_pattern_e212948f08e010f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e212948f08e010f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e212948f08e010f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e212948f08e010f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e212948f08e010f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e212948f08e010f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e212948f08e010f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e212948f08e010f6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e212948f08e010f6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e212948f08e010f6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e212948f08e010f6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e212948f08e010f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e212948f08e010f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e212948f08e010f6)]
    fn rust_e212948f08e010f6(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e212948f08e010f6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e212948f08e010f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E212948F08E010F6,
        GROUP_NAME,
        "count_rust_pattern_e212948f08e010f6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e212948f08e010f6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e212948f08e010f6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e212948f08e010f6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e212948f08e010f6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e212948f08e010f6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e212948f08e010f6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e212948f08e010f6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e212948f08e010f6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e212948f08e010f6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e212948f08e010f6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e212948f08e010f6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e212948f08e010f6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e212948f08e010f6)]
    fn reference_e212948f08e010f6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e212948f08e010f6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eeb697627480f987(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EEB697627480F987,
        GROUP_NAME,
        "count_rust_pattern_eeb697627480f987"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eeb697627480f987)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eeb697627480f987)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eeb697627480f987)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eeb697627480f987)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eeb697627480f987)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eeb697627480f987)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eeb697627480f987)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eeb697627480f987)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eeb697627480f987)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eeb697627480f987)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eeb697627480f987)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eeb697627480f987)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eeb697627480f987)]
    fn rust_eeb697627480f987(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eeb697627480f987"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eeb697627480f987(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EEB697627480F987,
        GROUP_NAME,
        "count_rust_pattern_eeb697627480f987"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eeb697627480f987)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eeb697627480f987)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eeb697627480f987)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eeb697627480f987)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eeb697627480f987)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eeb697627480f987)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eeb697627480f987)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eeb697627480f987)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eeb697627480f987)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eeb697627480f987)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eeb697627480f987)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eeb697627480f987)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eeb697627480f987)]
    fn reference_eeb697627480f987(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eeb697627480f987"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f2fa08febde3b5c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F2FA08FEBDE3B5C6, GROUP_NAME, "count_rust_r_n_f2fa08febde3b5c6")]
    #[bench::empty(args = (0usize), setup = setup_rust_f2fa08febde3b5c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f2fa08febde3b5c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f2fa08febde3b5c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f2fa08febde3b5c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f2fa08febde3b5c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f2fa08febde3b5c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f2fa08febde3b5c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f2fa08febde3b5c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f2fa08febde3b5c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f2fa08febde3b5c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f2fa08febde3b5c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f2fa08febde3b5c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f2fa08febde3b5c6)]
    fn rust_f2fa08febde3b5c6(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f2fa08febde3b5c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f2fa08febde3b5c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F2FA08FEBDE3B5C6,
        GROUP_NAME,
        "count_rust_r_n_f2fa08febde3b5c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f2fa08febde3b5c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f2fa08febde3b5c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f2fa08febde3b5c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f2fa08febde3b5c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f2fa08febde3b5c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f2fa08febde3b5c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f2fa08febde3b5c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f2fa08febde3b5c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f2fa08febde3b5c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f2fa08febde3b5c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f2fa08febde3b5c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f2fa08febde3b5c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f2fa08febde3b5c6)]
    fn reference_f2fa08febde3b5c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f2fa08febde3b5c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fea1f1ba569c0e60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FEA1F1BA569C0E60,
        GROUP_NAME,
        "count_rust_t_n_r_u000c_fea1f1ba569c0e60"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fea1f1ba569c0e60)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fea1f1ba569c0e60)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fea1f1ba569c0e60)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fea1f1ba569c0e60)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fea1f1ba569c0e60)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fea1f1ba569c0e60)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fea1f1ba569c0e60)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fea1f1ba569c0e60)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fea1f1ba569c0e60)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fea1f1ba569c0e60)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fea1f1ba569c0e60)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fea1f1ba569c0e60)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fea1f1ba569c0e60)]
    fn rust_fea1f1ba569c0e60(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fea1f1ba569c0e60"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fea1f1ba569c0e60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FEA1F1BA569C0E60,
        GROUP_NAME,
        "count_rust_t_n_r_u000c_fea1f1ba569c0e60"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fea1f1ba569c0e60)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fea1f1ba569c0e60)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fea1f1ba569c0e60)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fea1f1ba569c0e60)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fea1f1ba569c0e60)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fea1f1ba569c0e60)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fea1f1ba569c0e60)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fea1f1ba569c0e60)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fea1f1ba569c0e60)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fea1f1ba569c0e60)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fea1f1ba569c0e60)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fea1f1ba569c0e60)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fea1f1ba569c0e60)]
    fn reference_fea1f1ba569c0e60(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fea1f1ba569c0e60"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_07c27d07b48c5585(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_07C27D07B48C5585,
        GROUP_NAME,
        "count_rust_pattern_07c27d07b48c5585"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_07c27d07b48c5585)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_07c27d07b48c5585)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_07c27d07b48c5585)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_07c27d07b48c5585)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_07c27d07b48c5585)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_07c27d07b48c5585)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_07c27d07b48c5585)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_07c27d07b48c5585)]
    #[bench::space_run(args = (8usize), setup = setup_rust_07c27d07b48c5585)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_07c27d07b48c5585)]
    #[bench::alternating(args = (10usize), setup = setup_rust_07c27d07b48c5585)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_07c27d07b48c5585)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_07c27d07b48c5585)]
    fn rust_07c27d07b48c5585(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_07c27d07b48c5585"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_07c27d07b48c5585(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_07C27D07B48C5585,
        GROUP_NAME,
        "count_rust_pattern_07c27d07b48c5585"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_07c27d07b48c5585)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_07c27d07b48c5585)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_07c27d07b48c5585)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_07c27d07b48c5585)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_07c27d07b48c5585)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_07c27d07b48c5585)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_07c27d07b48c5585)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_07c27d07b48c5585)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_07c27d07b48c5585)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_07c27d07b48c5585)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_07c27d07b48c5585)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_07c27d07b48c5585)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_07c27d07b48c5585)]
    fn reference_07c27d07b48c5585(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_07c27d07b48c5585"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_07c59d07b48ec1bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_07C59D07B48EC1BC,
        GROUP_NAME,
        "count_rust_pattern_07c59d07b48ec1bc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_07c59d07b48ec1bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_07c59d07b48ec1bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_07c59d07b48ec1bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_07c59d07b48ec1bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_07c59d07b48ec1bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_07c59d07b48ec1bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_07c59d07b48ec1bc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_07c59d07b48ec1bc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_07c59d07b48ec1bc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_07c59d07b48ec1bc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_07c59d07b48ec1bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_07c59d07b48ec1bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_07c59d07b48ec1bc)]
    fn rust_07c59d07b48ec1bc(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_07c59d07b48ec1bc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_07c59d07b48ec1bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_07C59D07B48EC1BC,
        GROUP_NAME,
        "count_rust_pattern_07c59d07b48ec1bc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_07c59d07b48ec1bc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_07c59d07b48ec1bc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_07c59d07b48ec1bc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_07c59d07b48ec1bc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_07c59d07b48ec1bc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_07c59d07b48ec1bc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_07c59d07b48ec1bc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_07c59d07b48ec1bc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_07c59d07b48ec1bc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_07c59d07b48ec1bc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_07c59d07b48ec1bc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_07c59d07b48ec1bc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_07c59d07b48ec1bc)]
    fn reference_07c59d07b48ec1bc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_07c59d07b48ec1bc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0826d81d9591f3b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0826D81D9591F3B2, GROUP_NAME, "count_rust_2_0826d81d9591f3b2")]
    #[bench::empty(args = (0usize), setup = setup_rust_0826d81d9591f3b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0826d81d9591f3b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0826d81d9591f3b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0826d81d9591f3b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0826d81d9591f3b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0826d81d9591f3b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0826d81d9591f3b2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0826d81d9591f3b2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0826d81d9591f3b2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0826d81d9591f3b2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0826d81d9591f3b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0826d81d9591f3b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0826d81d9591f3b2)]
    fn rust_0826d81d9591f3b2(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0826d81d9591f3b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0826d81d9591f3b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0826D81D9591F3B2,
        GROUP_NAME,
        "count_rust_2_0826d81d9591f3b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0826d81d9591f3b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0826d81d9591f3b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0826d81d9591f3b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0826d81d9591f3b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0826d81d9591f3b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0826d81d9591f3b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0826d81d9591f3b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0826d81d9591f3b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0826d81d9591f3b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0826d81d9591f3b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0826d81d9591f3b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0826d81d9591f3b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0826d81d9591f3b2)]
    fn reference_0826d81d9591f3b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0826d81d9591f3b2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09537d07b5e1039f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_09537D07B5E1039F,
        GROUP_NAME,
        "count_rust_pattern_09537d07b5e1039f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_09537d07b5e1039f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09537d07b5e1039f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09537d07b5e1039f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09537d07b5e1039f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09537d07b5e1039f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09537d07b5e1039f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09537d07b5e1039f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09537d07b5e1039f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09537d07b5e1039f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09537d07b5e1039f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09537d07b5e1039f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09537d07b5e1039f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09537d07b5e1039f)]
    fn rust_09537d07b5e1039f(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09537d07b5e1039f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09537d07b5e1039f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09537D07B5E1039F,
        GROUP_NAME,
        "count_rust_pattern_09537d07b5e1039f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09537d07b5e1039f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09537d07b5e1039f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09537d07b5e1039f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09537d07b5e1039f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09537d07b5e1039f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09537d07b5e1039f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09537d07b5e1039f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09537d07b5e1039f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09537d07b5e1039f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09537d07b5e1039f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09537d07b5e1039f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09537d07b5e1039f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09537d07b5e1039f)]
    fn reference_09537d07b5e1039f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09537d07b5e1039f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_095d7d07b5e95824(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_095D7D07B5E95824, GROUP_NAME, "count_rust_x_095d7d07b5e95824")]
    #[bench::empty(args = (0usize), setup = setup_rust_095d7d07b5e95824)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_095d7d07b5e95824)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_095d7d07b5e95824)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_095d7d07b5e95824)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_095d7d07b5e95824)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_095d7d07b5e95824)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_095d7d07b5e95824)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_095d7d07b5e95824)]
    #[bench::space_run(args = (8usize), setup = setup_rust_095d7d07b5e95824)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_095d7d07b5e95824)]
    #[bench::alternating(args = (10usize), setup = setup_rust_095d7d07b5e95824)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_095d7d07b5e95824)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_095d7d07b5e95824)]
    fn rust_095d7d07b5e95824(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_095d7d07b5e95824"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_095d7d07b5e95824(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_095D7D07B5E95824,
        GROUP_NAME,
        "count_rust_x_095d7d07b5e95824"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_095d7d07b5e95824)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_095d7d07b5e95824)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_095d7d07b5e95824)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_095d7d07b5e95824)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_095d7d07b5e95824)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_095d7d07b5e95824)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_095d7d07b5e95824)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_095d7d07b5e95824)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_095d7d07b5e95824)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_095d7d07b5e95824)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_095d7d07b5e95824)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_095d7d07b5e95824)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_095d7d07b5e95824)]
    fn reference_095d7d07b5e95824(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_095d7d07b5e95824"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6ab980bf8b1a4d7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6AB980BF8B1A4D7D, GROUP_NAME, "count_rust_n_2_6ab980bf8b1a4d7d")]
    #[bench::empty(args = (0usize), setup = setup_rust_6ab980bf8b1a4d7d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6ab980bf8b1a4d7d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6ab980bf8b1a4d7d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6ab980bf8b1a4d7d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6ab980bf8b1a4d7d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6ab980bf8b1a4d7d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6ab980bf8b1a4d7d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6ab980bf8b1a4d7d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6ab980bf8b1a4d7d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6ab980bf8b1a4d7d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6ab980bf8b1a4d7d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6ab980bf8b1a4d7d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6ab980bf8b1a4d7d)]
    fn rust_6ab980bf8b1a4d7d(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6ab980bf8b1a4d7d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6ab980bf8b1a4d7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6AB980BF8B1A4D7D,
        GROUP_NAME,
        "count_rust_n_2_6ab980bf8b1a4d7d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6ab980bf8b1a4d7d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6ab980bf8b1a4d7d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6ab980bf8b1a4d7d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6ab980bf8b1a4d7d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6ab980bf8b1a4d7d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6ab980bf8b1a4d7d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6ab980bf8b1a4d7d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6ab980bf8b1a4d7d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6ab980bf8b1a4d7d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6ab980bf8b1a4d7d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6ab980bf8b1a4d7d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6ab980bf8b1a4d7d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6ab980bf8b1a4d7d)]
    fn reference_6ab980bf8b1a4d7d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6ab980bf8b1a4d7d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7421a9bf90a49cda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7421A9BF90A49CDA, GROUP_NAME, "count_rust_n_3_7421a9bf90a49cda")]
    #[bench::empty(args = (0usize), setup = setup_rust_7421a9bf90a49cda)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7421a9bf90a49cda)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7421a9bf90a49cda)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7421a9bf90a49cda)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7421a9bf90a49cda)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7421a9bf90a49cda)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7421a9bf90a49cda)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7421a9bf90a49cda)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7421a9bf90a49cda)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7421a9bf90a49cda)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7421a9bf90a49cda)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7421a9bf90a49cda)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7421a9bf90a49cda)]
    fn rust_7421a9bf90a49cda(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7421a9bf90a49cda"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7421a9bf90a49cda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7421A9BF90A49CDA,
        GROUP_NAME,
        "count_rust_n_3_7421a9bf90a49cda"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7421a9bf90a49cda)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7421a9bf90a49cda)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7421a9bf90a49cda)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7421a9bf90a49cda)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7421a9bf90a49cda)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7421a9bf90a49cda)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7421a9bf90a49cda)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7421a9bf90a49cda)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7421a9bf90a49cda)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7421a9bf90a49cda)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7421a9bf90a49cda)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7421a9bf90a49cda)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7421a9bf90a49cda)]
    fn reference_7421a9bf90a49cda(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7421a9bf90a49cda"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_93cd93af0985fbc2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_93CD93AF0985FBC2, GROUP_NAME, "count_rust_2_93cd93af0985fbc2")]
    #[bench::empty(args = (0usize), setup = setup_rust_93cd93af0985fbc2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_93cd93af0985fbc2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_93cd93af0985fbc2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_93cd93af0985fbc2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_93cd93af0985fbc2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_93cd93af0985fbc2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_93cd93af0985fbc2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_93cd93af0985fbc2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_93cd93af0985fbc2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_93cd93af0985fbc2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_93cd93af0985fbc2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_93cd93af0985fbc2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_93cd93af0985fbc2)]
    fn rust_93cd93af0985fbc2(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_93cd93af0985fbc2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_93cd93af0985fbc2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_93CD93AF0985FBC2,
        GROUP_NAME,
        "count_rust_2_93cd93af0985fbc2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_93cd93af0985fbc2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_93cd93af0985fbc2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_93cd93af0985fbc2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_93cd93af0985fbc2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_93cd93af0985fbc2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_93cd93af0985fbc2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_93cd93af0985fbc2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_93cd93af0985fbc2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_93cd93af0985fbc2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_93cd93af0985fbc2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_93cd93af0985fbc2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_93cd93af0985fbc2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_93cd93af0985fbc2)]
    fn reference_93cd93af0985fbc2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_93cd93af0985fbc2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b13e7f1a08771cb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B13E7F1A08771CB5,
        GROUP_NAME,
        "count_rust_pattern_b13e7f1a08771cb5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b13e7f1a08771cb5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b13e7f1a08771cb5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b13e7f1a08771cb5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b13e7f1a08771cb5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b13e7f1a08771cb5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b13e7f1a08771cb5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b13e7f1a08771cb5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b13e7f1a08771cb5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b13e7f1a08771cb5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b13e7f1a08771cb5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b13e7f1a08771cb5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b13e7f1a08771cb5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b13e7f1a08771cb5)]
    fn rust_b13e7f1a08771cb5(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b13e7f1a08771cb5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b13e7f1a08771cb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B13E7F1A08771CB5,
        GROUP_NAME,
        "count_rust_pattern_b13e7f1a08771cb5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b13e7f1a08771cb5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b13e7f1a08771cb5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b13e7f1a08771cb5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b13e7f1a08771cb5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b13e7f1a08771cb5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b13e7f1a08771cb5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b13e7f1a08771cb5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b13e7f1a08771cb5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b13e7f1a08771cb5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b13e7f1a08771cb5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b13e7f1a08771cb5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b13e7f1a08771cb5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b13e7f1a08771cb5)]
    fn reference_b13e7f1a08771cb5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b13e7f1a08771cb5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b17edf1a08ada3ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B17EDF1A08ADA3CA,
        GROUP_NAME,
        "count_rust_pattern_b17edf1a08ada3ca"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b17edf1a08ada3ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b17edf1a08ada3ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b17edf1a08ada3ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b17edf1a08ada3ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b17edf1a08ada3ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b17edf1a08ada3ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b17edf1a08ada3ca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b17edf1a08ada3ca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b17edf1a08ada3ca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b17edf1a08ada3ca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b17edf1a08ada3ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b17edf1a08ada3ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b17edf1a08ada3ca)]
    fn rust_b17edf1a08ada3ca(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b17edf1a08ada3ca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b17edf1a08ada3ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B17EDF1A08ADA3CA,
        GROUP_NAME,
        "count_rust_pattern_b17edf1a08ada3ca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b17edf1a08ada3ca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b17edf1a08ada3ca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b17edf1a08ada3ca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b17edf1a08ada3ca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b17edf1a08ada3ca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b17edf1a08ada3ca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b17edf1a08ada3ca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b17edf1a08ada3ca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b17edf1a08ada3ca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b17edf1a08ada3ca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b17edf1a08ada3ca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b17edf1a08ada3ca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b17edf1a08ada3ca)]
    fn reference_b17edf1a08ada3ca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b17edf1a08ada3ca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b206ff1a092173c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B206FF1A092173C2, GROUP_NAME, "count_rust_t_b206ff1a092173c2")]
    #[bench::empty(args = (0usize), setup = setup_rust_b206ff1a092173c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b206ff1a092173c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b206ff1a092173c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b206ff1a092173c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b206ff1a092173c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b206ff1a092173c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b206ff1a092173c2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b206ff1a092173c2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b206ff1a092173c2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b206ff1a092173c2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b206ff1a092173c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b206ff1a092173c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b206ff1a092173c2)]
    fn rust_b206ff1a092173c2(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b206ff1a092173c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b206ff1a092173c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B206FF1A092173C2,
        GROUP_NAME,
        "count_rust_t_b206ff1a092173c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b206ff1a092173c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b206ff1a092173c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b206ff1a092173c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b206ff1a092173c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b206ff1a092173c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b206ff1a092173c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b206ff1a092173c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b206ff1a092173c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b206ff1a092173c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b206ff1a092173c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b206ff1a092173c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b206ff1a092173c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b206ff1a092173c2)]
    fn reference_b206ff1a092173c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b206ff1a092173c2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b21b5f1a0932bfec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B21B5F1A0932BFEC, GROUP_NAME, "count_rust_n_b21b5f1a0932bfec")]
    #[bench::empty(args = (0usize), setup = setup_rust_b21b5f1a0932bfec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b21b5f1a0932bfec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b21b5f1a0932bfec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b21b5f1a0932bfec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b21b5f1a0932bfec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b21b5f1a0932bfec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b21b5f1a0932bfec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b21b5f1a0932bfec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b21b5f1a0932bfec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b21b5f1a0932bfec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b21b5f1a0932bfec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b21b5f1a0932bfec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b21b5f1a0932bfec)]
    fn rust_b21b5f1a0932bfec(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b21b5f1a0932bfec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b21b5f1a0932bfec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B21B5F1A0932BFEC,
        GROUP_NAME,
        "count_rust_n_b21b5f1a0932bfec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b21b5f1a0932bfec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b21b5f1a0932bfec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b21b5f1a0932bfec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b21b5f1a0932bfec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b21b5f1a0932bfec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b21b5f1a0932bfec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b21b5f1a0932bfec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b21b5f1a0932bfec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b21b5f1a0932bfec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b21b5f1a0932bfec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b21b5f1a0932bfec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b21b5f1a0932bfec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b21b5f1a0932bfec)]
    fn reference_b21b5f1a0932bfec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b21b5f1a0932bfec"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c4a4db795301828e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C4A4DB795301828E, GROUP_NAME, "count_rust_2_c4a4db795301828e")]
    #[bench::empty(args = (0usize), setup = setup_rust_c4a4db795301828e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c4a4db795301828e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c4a4db795301828e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c4a4db795301828e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c4a4db795301828e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c4a4db795301828e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c4a4db795301828e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c4a4db795301828e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c4a4db795301828e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c4a4db795301828e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c4a4db795301828e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c4a4db795301828e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c4a4db795301828e)]
    fn rust_c4a4db795301828e(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c4a4db795301828e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c4a4db795301828e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C4A4DB795301828E,
        GROUP_NAME,
        "count_rust_2_c4a4db795301828e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c4a4db795301828e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c4a4db795301828e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c4a4db795301828e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c4a4db795301828e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c4a4db795301828e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c4a4db795301828e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c4a4db795301828e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c4a4db795301828e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c4a4db795301828e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c4a4db795301828e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c4a4db795301828e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c4a4db795301828e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c4a4db795301828e)]
    fn reference_c4a4db795301828e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c4a4db795301828e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f6a571fb08470e61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F6A571FB08470E61, GROUP_NAME, "count_rust_2_f6a571fb08470e61")]
    #[bench::empty(args = (0usize), setup = setup_rust_f6a571fb08470e61)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f6a571fb08470e61)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f6a571fb08470e61)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f6a571fb08470e61)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f6a571fb08470e61)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f6a571fb08470e61)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f6a571fb08470e61)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f6a571fb08470e61)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f6a571fb08470e61)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f6a571fb08470e61)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f6a571fb08470e61)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f6a571fb08470e61)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f6a571fb08470e61)]
    fn rust_f6a571fb08470e61(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f6a571fb08470e61"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f6a571fb08470e61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F6A571FB08470E61,
        GROUP_NAME,
        "count_rust_2_f6a571fb08470e61"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f6a571fb08470e61)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f6a571fb08470e61)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f6a571fb08470e61)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f6a571fb08470e61)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f6a571fb08470e61)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f6a571fb08470e61)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f6a571fb08470e61)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f6a571fb08470e61)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f6a571fb08470e61)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f6a571fb08470e61)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f6a571fb08470e61)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f6a571fb08470e61)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f6a571fb08470e61)]
    fn reference_f6a571fb08470e61(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f6a571fb08470e61"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_250c15727c300685(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_250C15727C300685, GROUP_NAME, "count_rust_2_250c15727c300685")]
    #[bench::empty(args = (0usize), setup = setup_rust_250c15727c300685)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_250c15727c300685)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_250c15727c300685)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_250c15727c300685)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_250c15727c300685)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_250c15727c300685)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_250c15727c300685)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_250c15727c300685)]
    #[bench::space_run(args = (8usize), setup = setup_rust_250c15727c300685)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_250c15727c300685)]
    #[bench::alternating(args = (10usize), setup = setup_rust_250c15727c300685)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_250c15727c300685)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_250c15727c300685)]
    fn rust_250c15727c300685(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_250c15727c300685"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_250c15727c300685(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_250C15727C300685,
        GROUP_NAME,
        "count_rust_2_250c15727c300685"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_250c15727c300685)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_250c15727c300685)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_250c15727c300685)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_250c15727c300685)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_250c15727c300685)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_250c15727c300685)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_250c15727c300685)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_250c15727c300685)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_250c15727c300685)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_250c15727c300685)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_250c15727c300685)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_250c15727c300685)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_250c15727c300685)]
    fn reference_250c15727c300685(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_250c15727c300685"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6cc1094527aeaf21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6CC1094527AEAF21, GROUP_NAME, "count_rust_2_9_6cc1094527aeaf21")]
    #[bench::empty(args = (0usize), setup = setup_rust_6cc1094527aeaf21)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6cc1094527aeaf21)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6cc1094527aeaf21)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6cc1094527aeaf21)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6cc1094527aeaf21)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6cc1094527aeaf21)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6cc1094527aeaf21)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6cc1094527aeaf21)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6cc1094527aeaf21)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6cc1094527aeaf21)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6cc1094527aeaf21)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6cc1094527aeaf21)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6cc1094527aeaf21)]
    fn rust_6cc1094527aeaf21(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6cc1094527aeaf21"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6cc1094527aeaf21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6CC1094527AEAF21,
        GROUP_NAME,
        "count_rust_2_9_6cc1094527aeaf21"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6cc1094527aeaf21)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6cc1094527aeaf21)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6cc1094527aeaf21)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6cc1094527aeaf21)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6cc1094527aeaf21)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6cc1094527aeaf21)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6cc1094527aeaf21)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6cc1094527aeaf21)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6cc1094527aeaf21)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6cc1094527aeaf21)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6cc1094527aeaf21)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6cc1094527aeaf21)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6cc1094527aeaf21)]
    fn reference_6cc1094527aeaf21(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6cc1094527aeaf21"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b141e01a0879f75f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B141E01A0879F75F,
        GROUP_NAME,
        "count_rust_pattern_b141e01a0879f75f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b141e01a0879f75f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b141e01a0879f75f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b141e01a0879f75f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b141e01a0879f75f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b141e01a0879f75f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b141e01a0879f75f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b141e01a0879f75f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b141e01a0879f75f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b141e01a0879f75f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b141e01a0879f75f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b141e01a0879f75f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b141e01a0879f75f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b141e01a0879f75f)]
    fn rust_b141e01a0879f75f(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b141e01a0879f75f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b141e01a0879f75f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B141E01A0879F75F,
        GROUP_NAME,
        "count_rust_pattern_b141e01a0879f75f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b141e01a0879f75f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b141e01a0879f75f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b141e01a0879f75f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b141e01a0879f75f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b141e01a0879f75f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b141e01a0879f75f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b141e01a0879f75f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b141e01a0879f75f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b141e01a0879f75f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b141e01a0879f75f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b141e01a0879f75f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b141e01a0879f75f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b141e01a0879f75f)]
    fn reference_b141e01a0879f75f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b141e01a0879f75f"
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
                criterion::BenchmarkId::new(RUST_5EDCDDF1991B64F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5edcddf1991b64f0(regime);
                    bencher.iter(|| rust_5edcddf1991b64f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5EDCDDF1991B64F0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5edcddf1991b64f0(regime);
                    bencher.iter(|| reference_5edcddf1991b64f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7E6F2D0B48C571CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7e6f2d0b48c571cc(regime);
                    bencher.iter(|| rust_7e6f2d0b48c571cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7E6F2D0B48C571CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7e6f2d0b48c571cc(regime);
                    bencher.iter(|| reference_7e6f2d0b48c571cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_99C94334E08D5CEC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_99c94334e08d5cec(regime);
                    bencher.iter(|| rust_99c94334e08d5cec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_99C94334E08D5CEC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_99c94334e08d5cec(regime);
                    bencher.iter(|| reference_99c94334e08d5cec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9D018B6F78B950F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9d018b6f78b950f2(regime);
                    bencher.iter(|| rust_9d018b6f78b950f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9D018B6F78B950F2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9d018b6f78b950f2(regime);
                    bencher.iter(|| reference_9d018b6f78b950f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A792A456964002F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a792a456964002f6(regime);
                    bencher.iter(|| rust_a792a456964002f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A792A456964002F6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a792a456964002f6(regime);
                    bencher.iter(|| reference_a792a456964002f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A9EA1217EF223B4A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a9ea1217ef223b4a(regime);
                    bencher.iter(|| rust_a9ea1217ef223b4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A9EA1217EF223B4A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a9ea1217ef223b4a(regime);
                    bencher.iter(|| reference_a9ea1217ef223b4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ABBA22F170B71A58.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_abba22f170b71a58(regime);
                    bencher.iter(|| rust_abba22f170b71a58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ABBA22F170B71A58.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_abba22f170b71a58(regime);
                    bencher.iter(|| reference_abba22f170b71a58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D3C2C3D324906E88.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d3c2c3d324906e88(regime);
                    bencher.iter(|| rust_d3c2c3d324906e88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D3C2C3D324906E88.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d3c2c3d324906e88(regime);
                    bencher.iter(|| reference_d3c2c3d324906e88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DFE1468B1F6FD408.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dfe1468b1f6fd408(regime);
                    bencher.iter(|| rust_dfe1468b1f6fd408(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DFE1468B1F6FD408.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dfe1468b1f6fd408(regime);
                    bencher.iter(|| reference_dfe1468b1f6fd408(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E1964B3E24401034.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e1964b3e24401034(regime);
                    bencher.iter(|| rust_e1964b3e24401034(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E1964B3E24401034.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e1964b3e24401034(regime);
                    bencher.iter(|| reference_e1964b3e24401034(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E212948F08E010F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e212948f08e010f6(regime);
                    bencher.iter(|| rust_e212948f08e010f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E212948F08E010F6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e212948f08e010f6(regime);
                    bencher.iter(|| reference_e212948f08e010f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EEB697627480F987.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eeb697627480f987(regime);
                    bencher.iter(|| rust_eeb697627480f987(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EEB697627480F987.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eeb697627480f987(regime);
                    bencher.iter(|| reference_eeb697627480f987(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F2FA08FEBDE3B5C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f2fa08febde3b5c6(regime);
                    bencher.iter(|| rust_f2fa08febde3b5c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F2FA08FEBDE3B5C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f2fa08febde3b5c6(regime);
                    bencher.iter(|| reference_f2fa08febde3b5c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FEA1F1BA569C0E60.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fea1f1ba569c0e60(regime);
                    bencher.iter(|| rust_fea1f1ba569c0e60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FEA1F1BA569C0E60.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fea1f1ba569c0e60(regime);
                    bencher.iter(|| reference_fea1f1ba569c0e60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_07C27D07B48C5585.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_07c27d07b48c5585(regime);
                    bencher.iter(|| rust_07c27d07b48c5585(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_07C27D07B48C5585.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_07c27d07b48c5585(regime);
                    bencher.iter(|| reference_07c27d07b48c5585(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_07C59D07B48EC1BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_07c59d07b48ec1bc(regime);
                    bencher.iter(|| rust_07c59d07b48ec1bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_07C59D07B48EC1BC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_07c59d07b48ec1bc(regime);
                    bencher.iter(|| reference_07c59d07b48ec1bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0826D81D9591F3B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0826d81d9591f3b2(regime);
                    bencher.iter(|| rust_0826d81d9591f3b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0826D81D9591F3B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0826d81d9591f3b2(regime);
                    bencher.iter(|| reference_0826d81d9591f3b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09537D07B5E1039F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09537d07b5e1039f(regime);
                    bencher.iter(|| rust_09537d07b5e1039f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09537D07B5E1039F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09537d07b5e1039f(regime);
                    bencher.iter(|| reference_09537d07b5e1039f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_095D7D07B5E95824.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_095d7d07b5e95824(regime);
                    bencher.iter(|| rust_095d7d07b5e95824(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_095D7D07B5E95824.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_095d7d07b5e95824(regime);
                    bencher.iter(|| reference_095d7d07b5e95824(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6AB980BF8B1A4D7D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6ab980bf8b1a4d7d(regime);
                    bencher.iter(|| rust_6ab980bf8b1a4d7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6AB980BF8B1A4D7D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6ab980bf8b1a4d7d(regime);
                    bencher.iter(|| reference_6ab980bf8b1a4d7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7421A9BF90A49CDA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7421a9bf90a49cda(regime);
                    bencher.iter(|| rust_7421a9bf90a49cda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7421A9BF90A49CDA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7421a9bf90a49cda(regime);
                    bencher.iter(|| reference_7421a9bf90a49cda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_93CD93AF0985FBC2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_93cd93af0985fbc2(regime);
                    bencher.iter(|| rust_93cd93af0985fbc2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_93CD93AF0985FBC2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_93cd93af0985fbc2(regime);
                    bencher.iter(|| reference_93cd93af0985fbc2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B13E7F1A08771CB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b13e7f1a08771cb5(regime);
                    bencher.iter(|| rust_b13e7f1a08771cb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B13E7F1A08771CB5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b13e7f1a08771cb5(regime);
                    bencher.iter(|| reference_b13e7f1a08771cb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B17EDF1A08ADA3CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b17edf1a08ada3ca(regime);
                    bencher.iter(|| rust_b17edf1a08ada3ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B17EDF1A08ADA3CA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b17edf1a08ada3ca(regime);
                    bencher.iter(|| reference_b17edf1a08ada3ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B206FF1A092173C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b206ff1a092173c2(regime);
                    bencher.iter(|| rust_b206ff1a092173c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B206FF1A092173C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b206ff1a092173c2(regime);
                    bencher.iter(|| reference_b206ff1a092173c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B21B5F1A0932BFEC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b21b5f1a0932bfec(regime);
                    bencher.iter(|| rust_b21b5f1a0932bfec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B21B5F1A0932BFEC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b21b5f1a0932bfec(regime);
                    bencher.iter(|| reference_b21b5f1a0932bfec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C4A4DB795301828E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c4a4db795301828e(regime);
                    bencher.iter(|| rust_c4a4db795301828e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C4A4DB795301828E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c4a4db795301828e(regime);
                    bencher.iter(|| reference_c4a4db795301828e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F6A571FB08470E61.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f6a571fb08470e61(regime);
                    bencher.iter(|| rust_f6a571fb08470e61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F6A571FB08470E61.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f6a571fb08470e61(regime);
                    bencher.iter(|| reference_f6a571fb08470e61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_250C15727C300685.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_250c15727c300685(regime);
                    bencher.iter(|| rust_250c15727c300685(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_250C15727C300685.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_250c15727c300685(regime);
                    bencher.iter(|| reference_250c15727c300685(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6CC1094527AEAF21.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6cc1094527aeaf21(regime);
                    bencher.iter(|| rust_6cc1094527aeaf21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6CC1094527AEAF21.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6cc1094527aeaf21(regime);
                    bencher.iter(|| reference_6cc1094527aeaf21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B141E01A0879F75F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b141e01a0879f75f(regime);
                    bencher.iter(|| rust_b141e01a0879f75f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B141E01A0879F75F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b141e01a0879f75f(regime);
                    bencher.iter(|| reference_b141e01a0879f75f(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_5EDCDDF1991B64F0 , REFERENCE_5EDCDDF1991B64F0 , RUST_7E6F2D0B48C571CC , REFERENCE_7E6F2D0B48C571CC , RUST_99C94334E08D5CEC , REFERENCE_99C94334E08D5CEC , RUST_9D018B6F78B950F2 , REFERENCE_9D018B6F78B950F2 , RUST_A792A456964002F6 , REFERENCE_A792A456964002F6 , RUST_A9EA1217EF223B4A , REFERENCE_A9EA1217EF223B4A , RUST_ABBA22F170B71A58 , REFERENCE_ABBA22F170B71A58 , RUST_D3C2C3D324906E88 , REFERENCE_D3C2C3D324906E88 , RUST_DFE1468B1F6FD408 , REFERENCE_DFE1468B1F6FD408 , RUST_E1964B3E24401034 , REFERENCE_E1964B3E24401034 , RUST_E212948F08E010F6 , REFERENCE_E212948F08E010F6 , RUST_EEB697627480F987 , REFERENCE_EEB697627480F987 , RUST_F2FA08FEBDE3B5C6 , REFERENCE_F2FA08FEBDE3B5C6 , RUST_FEA1F1BA569C0E60 , REFERENCE_FEA1F1BA569C0E60 , RUST_07C27D07B48C5585 , REFERENCE_07C27D07B48C5585 , RUST_07C59D07B48EC1BC , REFERENCE_07C59D07B48EC1BC , RUST_0826D81D9591F3B2 , REFERENCE_0826D81D9591F3B2 , RUST_09537D07B5E1039F , REFERENCE_09537D07B5E1039F , RUST_095D7D07B5E95824 , REFERENCE_095D7D07B5E95824 , RUST_6AB980BF8B1A4D7D , REFERENCE_6AB980BF8B1A4D7D , RUST_7421A9BF90A49CDA , REFERENCE_7421A9BF90A49CDA , RUST_93CD93AF0985FBC2 , REFERENCE_93CD93AF0985FBC2 , RUST_B13E7F1A08771CB5 , REFERENCE_B13E7F1A08771CB5 , RUST_B17EDF1A08ADA3CA , REFERENCE_B17EDF1A08ADA3CA , RUST_B206FF1A092173C2 , REFERENCE_B206FF1A092173C2 , RUST_B21B5F1A0932BFEC , REFERENCE_B21B5F1A0932BFEC , RUST_C4A4DB795301828E , REFERENCE_C4A4DB795301828E , RUST_F6A571FB08470E61 , REFERENCE_F6A571FB08470E61 , RUST_250C15727C300685 , REFERENCE_250C15727C300685 , RUST_6CC1094527AEAF21 , REFERENCE_6CC1094527AEAF21 , RUST_B141E01A0879F75F , REFERENCE_B141E01A0879F75F] , } , } ,);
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
