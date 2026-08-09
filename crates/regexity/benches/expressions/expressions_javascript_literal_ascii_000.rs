//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_literal_ascii_000";
regexity::regex!(Native0, ",exact=false", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, ",exact=false", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "has_not_text", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "has_not_text", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "\\/\\.vite\\/", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\/\\.vite\\/", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "@_@", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "@_@", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\$\\{", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\$\\{", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\$moduleCache\\$", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\$moduleCache\\$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\\\\\*\\\\\\*", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\\\\\*\\\\\\*", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, ",re\\.ignorecase", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, ",re\\.ignorecase", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "%s", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "%s", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, ",,", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, ",,", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "Function", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "Function", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "2g", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "2g", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "mat", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "mat", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, ">>", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, ">>", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "br", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "br", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "Audio", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "Audio", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "XR", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "XR", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "UNROLLED_LOOP_INDEX", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "UNROLLED_LOOP_INDEX", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\[\\]", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\[\\]", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\[request\\]", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\[request\\]", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "jest-each", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "jest-each", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\[hash\\]", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\[hash\\]", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "ITimeoutError", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "ITimeoutError", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "node_modules", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "node_modules", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "BSD", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "BSD", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "js-yaml", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "js-yaml", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "has_not", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "has_not", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "\\(at ", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\(at ", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "Invalid input:", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "Invalid input:", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "\\.mjs", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\.mjs", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "MIT", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "MIT", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "mat4", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "mat4", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 3281usize,
        id: "00883e24abe1a3a0",
        pattern: ",exact=false",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 13350usize,
        id: "024b52ce96316c0d",
        pattern: "has_not_text",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 6865usize,
        id: "037dc1436f724245",
        pattern: "\\/\\.vite\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-vite/src/index.ts",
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
        index: 4561usize,
        id: "041bb819a66db600",
        pattern: "@_@",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/vite-plugin-pages/page.ts",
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
        index: 6302usize,
        id: "0422823c98d47488",
        pattern: "\\$\\{",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/codegen/javascript.ts",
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
        index: 6340usize,
        id: "045898eada2f3fdd",
        pattern: "\\$moduleCache\\$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/hmr/HotModuleReplacementRuntimeModule.js",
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
        index: 7527usize,
        id: "049be621d6497ca5",
        pattern: "\\\\\\*\\\\\\*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/puppeteer/puppeteer/blob/18d58ff50af8075115c1c15916c97c16fac45796/tools/docgen/src/custom_markdown_documenter.ts",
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
        index: 3285usize,
        id: "077ac812a8665d5a",
        pattern: ",re\\.ignorecase",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 414usize,
        id: "07b53d07b4815e69",
        pattern: "%s",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/libnpmversion/lib/commit.js",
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
        index: 3272usize,
        id: "07d37c07b49ac705",
        pattern: ",,",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 4850usize,
        id: "07da69ddbc0d4c69",
        pattern: "Function",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/utils/ast-utils.js",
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
        index: 3701usize,
        id: "08035107b4c3a1b6",
        pattern: "2g",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/prefetch/index.ts",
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
        index: 13538usize,
        id: "080f5d19176d345d",
        pattern: "mat",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/nodes/accessors/UniformArrayNode.js",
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
        index: 4509usize,
        id: "08108a07b4ce8ced",
        pattern: ">>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/stringUtils.ts",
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
        index: 13121usize,
        id: "08a64607b54df055",
        pattern: "br",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/partytown/src/sirv.ts",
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
        index: 4644usize,
        id: "08e6bd98452e6bb9",
        pattern: "Audio",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/utils/llms/build.js",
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
        index: 5270usize,
        id: "095d6607b5e9310f",
        pattern: "XR",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/utils/llms/build.js",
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
        index: 5203usize,
        id: "0afb984c0826e154",
        pattern: "UNROLLED_LOOP_INDEX",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/renderers/webgl/WebGLProgram.js",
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
        index: 7422usize,
        id: "0b6a8d3c9c902a8b",
        pattern: "\\[\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-empty-character-class.js",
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
        index: 7456usize,
        id: "0d37d53ee30506ae",
        pattern: "\\[request\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/ContextModule.js",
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
        index: 13497usize,
        id: "0efe01ee788ed15b",
        pattern: "jest-each",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/e2e/transform/babel-jest-ignored/babel.config.js",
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
        index: 7441usize,
        id: "10bd2ddfb7f02bdb",
        pattern: "\\[hash\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/ModuleFilenameHelpers.js",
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
        index: 4907usize,
        id: "129a25ff4a81f0cf",
        pattern: "ITimeoutError",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/doclint/dotnetXmlDocumentation.js",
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
        index: 13586usize,
        id: "1502f2377f0e0ce3",
        pattern: "node_modules",
        engine: "ECMAScript RegExp",
        url: "https://github.com/chartjs/Chart.js/blob/cb02e1d207bd4c4c40b20c259017f85f26f1e30a/rollup.config.js",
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
        index: 4657usize,
        id: "16125219b0c92b52",
        pattern: "BSD",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/Makefile.js",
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
        index: 13503usize,
        id: "166bc6ab4891303e",
        pattern: "js-yaml",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/pnpm/dev/pd.js",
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
        index: 13349usize,
        id: "192c9a0b52ee1d85",
        pattern: "has_not",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 6542usize,
        id: "198f7792efdd816c",
        pattern: "\\(at ",
        engine: "ECMAScript RegExp",
        url: "https://github.com/parcel-bundler/parcel/blob/59484858a1a0bcbb71f74088956bb437a2db6505/packages/utils/error-overlay/src/utils/parser.js",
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
        index: 4918usize,
        id: "19eef2d61d9e6d4a",
        pattern: "Invalid input:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/tools/cli-daemon/command.ts",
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
        index: 6749usize,
        id: "1de24aa49d0ecfb5",
        pattern: "\\.mjs",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/bin/webpack.js",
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
        index: 4951usize,
        id: "1e6a4d19b56bf955",
        pattern: "MIT",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/Makefile.js",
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
        index: 13541usize,
        id: "1f4f9aa2ce900e6b",
        pattern: "mat4",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/nodes/core/NodeBuilder.js",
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
    fn setup_rust_00883e24abe1a3a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_00883E24ABE1A3A0,
        GROUP_NAME,
        "count_rust_exact_false_00883e24abe1a3a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_00883e24abe1a3a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_00883e24abe1a3a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_00883e24abe1a3a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_00883e24abe1a3a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_00883e24abe1a3a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_00883e24abe1a3a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_00883e24abe1a3a0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_00883e24abe1a3a0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_00883e24abe1a3a0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_00883e24abe1a3a0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_00883e24abe1a3a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_00883e24abe1a3a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_00883e24abe1a3a0)]
    fn rust_00883e24abe1a3a0(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_00883e24abe1a3a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_00883e24abe1a3a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_00883E24ABE1A3A0,
        GROUP_NAME,
        "count_rust_exact_false_00883e24abe1a3a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_00883e24abe1a3a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_00883e24abe1a3a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_00883e24abe1a3a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_00883e24abe1a3a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_00883e24abe1a3a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_00883e24abe1a3a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_00883e24abe1a3a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_00883e24abe1a3a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_00883e24abe1a3a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_00883e24abe1a3a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_00883e24abe1a3a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_00883e24abe1a3a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_00883e24abe1a3a0)]
    fn reference_00883e24abe1a3a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_00883e24abe1a3a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_024b52ce96316c0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_024B52CE96316C0D,
        GROUP_NAME,
        "count_rust_has_not_text_024b52ce96316c0d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_024b52ce96316c0d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_024b52ce96316c0d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_024b52ce96316c0d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_024b52ce96316c0d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_024b52ce96316c0d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_024b52ce96316c0d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_024b52ce96316c0d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_024b52ce96316c0d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_024b52ce96316c0d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_024b52ce96316c0d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_024b52ce96316c0d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_024b52ce96316c0d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_024b52ce96316c0d)]
    fn rust_024b52ce96316c0d(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_024b52ce96316c0d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_024b52ce96316c0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_024B52CE96316C0D,
        GROUP_NAME,
        "count_rust_has_not_text_024b52ce96316c0d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_024b52ce96316c0d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_024b52ce96316c0d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_024b52ce96316c0d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_024b52ce96316c0d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_024b52ce96316c0d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_024b52ce96316c0d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_024b52ce96316c0d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_024b52ce96316c0d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_024b52ce96316c0d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_024b52ce96316c0d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_024b52ce96316c0d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_024b52ce96316c0d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_024b52ce96316c0d)]
    fn reference_024b52ce96316c0d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_024b52ce96316c0d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_037dc1436f724245(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_037DC1436F724245, GROUP_NAME, "count_rust_vite_037dc1436f724245")]
    #[bench::empty(args = (0usize), setup = setup_rust_037dc1436f724245)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_037dc1436f724245)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_037dc1436f724245)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_037dc1436f724245)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_037dc1436f724245)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_037dc1436f724245)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_037dc1436f724245)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_037dc1436f724245)]
    #[bench::space_run(args = (8usize), setup = setup_rust_037dc1436f724245)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_037dc1436f724245)]
    #[bench::alternating(args = (10usize), setup = setup_rust_037dc1436f724245)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_037dc1436f724245)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_037dc1436f724245)]
    fn rust_037dc1436f724245(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_037dc1436f724245"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_037dc1436f724245(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_037DC1436F724245,
        GROUP_NAME,
        "count_rust_vite_037dc1436f724245"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_037dc1436f724245)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_037dc1436f724245)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_037dc1436f724245)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_037dc1436f724245)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_037dc1436f724245)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_037dc1436f724245)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_037dc1436f724245)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_037dc1436f724245)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_037dc1436f724245)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_037dc1436f724245)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_037dc1436f724245)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_037dc1436f724245)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_037dc1436f724245)]
    fn reference_037dc1436f724245(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_037dc1436f724245"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_041bb819a66db600(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_041BB819A66DB600,
        GROUP_NAME,
        "count_rust_pattern_041bb819a66db600"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_041bb819a66db600)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_041bb819a66db600)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_041bb819a66db600)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_041bb819a66db600)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_041bb819a66db600)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_041bb819a66db600)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_041bb819a66db600)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_041bb819a66db600)]
    #[bench::space_run(args = (8usize), setup = setup_rust_041bb819a66db600)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_041bb819a66db600)]
    #[bench::alternating(args = (10usize), setup = setup_rust_041bb819a66db600)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_041bb819a66db600)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_041bb819a66db600)]
    fn rust_041bb819a66db600(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_041bb819a66db600"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_041bb819a66db600(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_041BB819A66DB600,
        GROUP_NAME,
        "count_rust_pattern_041bb819a66db600"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_041bb819a66db600)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_041bb819a66db600)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_041bb819a66db600)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_041bb819a66db600)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_041bb819a66db600)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_041bb819a66db600)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_041bb819a66db600)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_041bb819a66db600)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_041bb819a66db600)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_041bb819a66db600)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_041bb819a66db600)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_041bb819a66db600)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_041bb819a66db600)]
    fn reference_041bb819a66db600(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_041bb819a66db600"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0422823c98d47488(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0422823C98D47488,
        GROUP_NAME,
        "count_rust_pattern_0422823c98d47488"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0422823c98d47488)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0422823c98d47488)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0422823c98d47488)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0422823c98d47488)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0422823c98d47488)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0422823c98d47488)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0422823c98d47488)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0422823c98d47488)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0422823c98d47488)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0422823c98d47488)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0422823c98d47488)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0422823c98d47488)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0422823c98d47488)]
    fn rust_0422823c98d47488(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0422823c98d47488"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0422823c98d47488(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0422823C98D47488,
        GROUP_NAME,
        "count_rust_pattern_0422823c98d47488"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0422823c98d47488)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0422823c98d47488)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0422823c98d47488)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0422823c98d47488)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0422823c98d47488)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0422823c98d47488)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0422823c98d47488)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0422823c98d47488)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0422823c98d47488)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0422823c98d47488)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0422823c98d47488)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0422823c98d47488)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0422823c98d47488)]
    fn reference_0422823c98d47488(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0422823c98d47488"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_045898eada2f3fdd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_045898EADA2F3FDD,
        GROUP_NAME,
        "count_rust_modulecache_045898eada2f3fdd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_045898eada2f3fdd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_045898eada2f3fdd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_045898eada2f3fdd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_045898eada2f3fdd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_045898eada2f3fdd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_045898eada2f3fdd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_045898eada2f3fdd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_045898eada2f3fdd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_045898eada2f3fdd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_045898eada2f3fdd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_045898eada2f3fdd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_045898eada2f3fdd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_045898eada2f3fdd)]
    fn rust_045898eada2f3fdd(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_045898eada2f3fdd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_045898eada2f3fdd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_045898EADA2F3FDD,
        GROUP_NAME,
        "count_rust_modulecache_045898eada2f3fdd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_045898eada2f3fdd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_045898eada2f3fdd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_045898eada2f3fdd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_045898eada2f3fdd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_045898eada2f3fdd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_045898eada2f3fdd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_045898eada2f3fdd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_045898eada2f3fdd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_045898eada2f3fdd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_045898eada2f3fdd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_045898eada2f3fdd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_045898eada2f3fdd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_045898eada2f3fdd)]
    fn reference_045898eada2f3fdd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_045898eada2f3fdd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_049be621d6497ca5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_049BE621D6497CA5,
        GROUP_NAME,
        "count_rust_pattern_049be621d6497ca5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_049be621d6497ca5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_049be621d6497ca5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_049be621d6497ca5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_049be621d6497ca5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_049be621d6497ca5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_049be621d6497ca5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_049be621d6497ca5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_049be621d6497ca5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_049be621d6497ca5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_049be621d6497ca5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_049be621d6497ca5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_049be621d6497ca5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_049be621d6497ca5)]
    fn rust_049be621d6497ca5(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_049be621d6497ca5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_049be621d6497ca5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_049BE621D6497CA5,
        GROUP_NAME,
        "count_rust_pattern_049be621d6497ca5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_049be621d6497ca5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_049be621d6497ca5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_049be621d6497ca5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_049be621d6497ca5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_049be621d6497ca5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_049be621d6497ca5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_049be621d6497ca5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_049be621d6497ca5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_049be621d6497ca5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_049be621d6497ca5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_049be621d6497ca5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_049be621d6497ca5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_049be621d6497ca5)]
    fn reference_049be621d6497ca5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_049be621d6497ca5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_077ac812a8665d5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_077AC812A8665D5A,
        GROUP_NAME,
        "count_rust_re_ignorecase_077ac812a8665d5a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_077ac812a8665d5a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_077ac812a8665d5a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_077ac812a8665d5a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_077ac812a8665d5a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_077ac812a8665d5a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_077ac812a8665d5a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_077ac812a8665d5a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_077ac812a8665d5a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_077ac812a8665d5a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_077ac812a8665d5a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_077ac812a8665d5a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_077ac812a8665d5a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_077ac812a8665d5a)]
    fn rust_077ac812a8665d5a(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_077ac812a8665d5a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_077ac812a8665d5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_077AC812A8665D5A,
        GROUP_NAME,
        "count_rust_re_ignorecase_077ac812a8665d5a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_077ac812a8665d5a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_077ac812a8665d5a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_077ac812a8665d5a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_077ac812a8665d5a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_077ac812a8665d5a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_077ac812a8665d5a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_077ac812a8665d5a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_077ac812a8665d5a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_077ac812a8665d5a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_077ac812a8665d5a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_077ac812a8665d5a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_077ac812a8665d5a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_077ac812a8665d5a)]
    fn reference_077ac812a8665d5a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_077ac812a8665d5a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_07b53d07b4815e69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_07B53D07B4815E69, GROUP_NAME, "count_rust_s_07b53d07b4815e69")]
    #[bench::empty(args = (0usize), setup = setup_rust_07b53d07b4815e69)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_07b53d07b4815e69)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_07b53d07b4815e69)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_07b53d07b4815e69)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_07b53d07b4815e69)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_07b53d07b4815e69)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_07b53d07b4815e69)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_07b53d07b4815e69)]
    #[bench::space_run(args = (8usize), setup = setup_rust_07b53d07b4815e69)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_07b53d07b4815e69)]
    #[bench::alternating(args = (10usize), setup = setup_rust_07b53d07b4815e69)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_07b53d07b4815e69)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_07b53d07b4815e69)]
    fn rust_07b53d07b4815e69(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_07b53d07b4815e69"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_07b53d07b4815e69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_07B53D07B4815E69,
        GROUP_NAME,
        "count_rust_s_07b53d07b4815e69"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_07b53d07b4815e69)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_07b53d07b4815e69)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_07b53d07b4815e69)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_07b53d07b4815e69)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_07b53d07b4815e69)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_07b53d07b4815e69)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_07b53d07b4815e69)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_07b53d07b4815e69)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_07b53d07b4815e69)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_07b53d07b4815e69)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_07b53d07b4815e69)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_07b53d07b4815e69)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_07b53d07b4815e69)]
    fn reference_07b53d07b4815e69(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_07b53d07b4815e69"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_07d37c07b49ac705(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_07D37C07B49AC705,
        GROUP_NAME,
        "count_rust_pattern_07d37c07b49ac705"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_07d37c07b49ac705)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_07d37c07b49ac705)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_07d37c07b49ac705)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_07d37c07b49ac705)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_07d37c07b49ac705)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_07d37c07b49ac705)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_07d37c07b49ac705)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_07d37c07b49ac705)]
    #[bench::space_run(args = (8usize), setup = setup_rust_07d37c07b49ac705)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_07d37c07b49ac705)]
    #[bench::alternating(args = (10usize), setup = setup_rust_07d37c07b49ac705)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_07d37c07b49ac705)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_07d37c07b49ac705)]
    fn rust_07d37c07b49ac705(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_07d37c07b49ac705"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_07d37c07b49ac705(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_07D37C07B49AC705,
        GROUP_NAME,
        "count_rust_pattern_07d37c07b49ac705"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_07d37c07b49ac705)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_07d37c07b49ac705)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_07d37c07b49ac705)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_07d37c07b49ac705)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_07d37c07b49ac705)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_07d37c07b49ac705)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_07d37c07b49ac705)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_07d37c07b49ac705)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_07d37c07b49ac705)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_07d37c07b49ac705)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_07d37c07b49ac705)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_07d37c07b49ac705)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_07d37c07b49ac705)]
    fn reference_07d37c07b49ac705(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_07d37c07b49ac705"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_07da69ddbc0d4c69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_07DA69DDBC0D4C69,
        GROUP_NAME,
        "count_rust_function_07da69ddbc0d4c69"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_07da69ddbc0d4c69)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_07da69ddbc0d4c69)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_07da69ddbc0d4c69)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_07da69ddbc0d4c69)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_07da69ddbc0d4c69)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_07da69ddbc0d4c69)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_07da69ddbc0d4c69)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_07da69ddbc0d4c69)]
    #[bench::space_run(args = (8usize), setup = setup_rust_07da69ddbc0d4c69)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_07da69ddbc0d4c69)]
    #[bench::alternating(args = (10usize), setup = setup_rust_07da69ddbc0d4c69)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_07da69ddbc0d4c69)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_07da69ddbc0d4c69)]
    fn rust_07da69ddbc0d4c69(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_07da69ddbc0d4c69"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_07da69ddbc0d4c69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_07DA69DDBC0D4C69,
        GROUP_NAME,
        "count_rust_function_07da69ddbc0d4c69"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_07da69ddbc0d4c69)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_07da69ddbc0d4c69)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_07da69ddbc0d4c69)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_07da69ddbc0d4c69)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_07da69ddbc0d4c69)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_07da69ddbc0d4c69)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_07da69ddbc0d4c69)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_07da69ddbc0d4c69)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_07da69ddbc0d4c69)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_07da69ddbc0d4c69)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_07da69ddbc0d4c69)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_07da69ddbc0d4c69)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_07da69ddbc0d4c69)]
    fn reference_07da69ddbc0d4c69(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_07da69ddbc0d4c69"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_08035107b4c3a1b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_08035107B4C3A1B6, GROUP_NAME, "count_rust_2g_08035107b4c3a1b6")]
    #[bench::empty(args = (0usize), setup = setup_rust_08035107b4c3a1b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_08035107b4c3a1b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_08035107b4c3a1b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_08035107b4c3a1b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_08035107b4c3a1b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_08035107b4c3a1b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_08035107b4c3a1b6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_08035107b4c3a1b6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_08035107b4c3a1b6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_08035107b4c3a1b6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_08035107b4c3a1b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_08035107b4c3a1b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_08035107b4c3a1b6)]
    fn rust_08035107b4c3a1b6(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_08035107b4c3a1b6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08035107b4c3a1b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08035107B4C3A1B6,
        GROUP_NAME,
        "count_rust_2g_08035107b4c3a1b6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08035107b4c3a1b6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08035107b4c3a1b6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08035107b4c3a1b6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08035107b4c3a1b6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08035107b4c3a1b6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08035107b4c3a1b6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08035107b4c3a1b6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08035107b4c3a1b6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08035107b4c3a1b6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08035107b4c3a1b6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08035107b4c3a1b6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08035107b4c3a1b6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08035107b4c3a1b6)]
    fn reference_08035107b4c3a1b6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08035107b4c3a1b6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_080f5d19176d345d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_080F5D19176D345D, GROUP_NAME, "count_rust_mat_080f5d19176d345d")]
    #[bench::empty(args = (0usize), setup = setup_rust_080f5d19176d345d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_080f5d19176d345d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_080f5d19176d345d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_080f5d19176d345d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_080f5d19176d345d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_080f5d19176d345d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_080f5d19176d345d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_080f5d19176d345d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_080f5d19176d345d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_080f5d19176d345d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_080f5d19176d345d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_080f5d19176d345d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_080f5d19176d345d)]
    fn rust_080f5d19176d345d(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_080f5d19176d345d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_080f5d19176d345d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_080F5D19176D345D,
        GROUP_NAME,
        "count_rust_mat_080f5d19176d345d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_080f5d19176d345d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_080f5d19176d345d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_080f5d19176d345d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_080f5d19176d345d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_080f5d19176d345d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_080f5d19176d345d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_080f5d19176d345d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_080f5d19176d345d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_080f5d19176d345d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_080f5d19176d345d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_080f5d19176d345d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_080f5d19176d345d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_080f5d19176d345d)]
    fn reference_080f5d19176d345d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_080f5d19176d345d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_08108a07b4ce8ced(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_08108A07B4CE8CED,
        GROUP_NAME,
        "count_rust_pattern_08108a07b4ce8ced"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_08108a07b4ce8ced)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_08108a07b4ce8ced)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_08108a07b4ce8ced)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_08108a07b4ce8ced)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_08108a07b4ce8ced)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_08108a07b4ce8ced)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_08108a07b4ce8ced)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_08108a07b4ce8ced)]
    #[bench::space_run(args = (8usize), setup = setup_rust_08108a07b4ce8ced)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_08108a07b4ce8ced)]
    #[bench::alternating(args = (10usize), setup = setup_rust_08108a07b4ce8ced)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_08108a07b4ce8ced)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_08108a07b4ce8ced)]
    fn rust_08108a07b4ce8ced(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_08108a07b4ce8ced"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08108a07b4ce8ced(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08108A07B4CE8CED,
        GROUP_NAME,
        "count_rust_pattern_08108a07b4ce8ced"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08108a07b4ce8ced)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08108a07b4ce8ced)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08108a07b4ce8ced)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08108a07b4ce8ced)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08108a07b4ce8ced)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08108a07b4ce8ced)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08108a07b4ce8ced)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08108a07b4ce8ced)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08108a07b4ce8ced)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08108a07b4ce8ced)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08108a07b4ce8ced)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08108a07b4ce8ced)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08108a07b4ce8ced)]
    fn reference_08108a07b4ce8ced(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08108a07b4ce8ced"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_08a64607b54df055(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_08A64607B54DF055, GROUP_NAME, "count_rust_br_08a64607b54df055")]
    #[bench::empty(args = (0usize), setup = setup_rust_08a64607b54df055)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_08a64607b54df055)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_08a64607b54df055)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_08a64607b54df055)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_08a64607b54df055)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_08a64607b54df055)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_08a64607b54df055)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_08a64607b54df055)]
    #[bench::space_run(args = (8usize), setup = setup_rust_08a64607b54df055)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_08a64607b54df055)]
    #[bench::alternating(args = (10usize), setup = setup_rust_08a64607b54df055)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_08a64607b54df055)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_08a64607b54df055)]
    fn rust_08a64607b54df055(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_08a64607b54df055"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08a64607b54df055(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08A64607B54DF055,
        GROUP_NAME,
        "count_rust_br_08a64607b54df055"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08a64607b54df055)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08a64607b54df055)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08a64607b54df055)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08a64607b54df055)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08a64607b54df055)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08a64607b54df055)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08a64607b54df055)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08a64607b54df055)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08a64607b54df055)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08a64607b54df055)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08a64607b54df055)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08a64607b54df055)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08a64607b54df055)]
    fn reference_08a64607b54df055(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08a64607b54df055"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_08e6bd98452e6bb9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_08E6BD98452E6BB9, GROUP_NAME, "count_rust_audio_08e6bd98452e6bb9")]
    #[bench::empty(args = (0usize), setup = setup_rust_08e6bd98452e6bb9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_08e6bd98452e6bb9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_08e6bd98452e6bb9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_08e6bd98452e6bb9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_08e6bd98452e6bb9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_08e6bd98452e6bb9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_08e6bd98452e6bb9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_08e6bd98452e6bb9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_08e6bd98452e6bb9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_08e6bd98452e6bb9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_08e6bd98452e6bb9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_08e6bd98452e6bb9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_08e6bd98452e6bb9)]
    fn rust_08e6bd98452e6bb9(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_08e6bd98452e6bb9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08e6bd98452e6bb9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08E6BD98452E6BB9,
        GROUP_NAME,
        "count_rust_audio_08e6bd98452e6bb9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08e6bd98452e6bb9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08e6bd98452e6bb9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08e6bd98452e6bb9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08e6bd98452e6bb9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08e6bd98452e6bb9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08e6bd98452e6bb9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08e6bd98452e6bb9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08e6bd98452e6bb9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08e6bd98452e6bb9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08e6bd98452e6bb9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08e6bd98452e6bb9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08e6bd98452e6bb9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08e6bd98452e6bb9)]
    fn reference_08e6bd98452e6bb9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08e6bd98452e6bb9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_095d6607b5e9310f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_095D6607B5E9310F, GROUP_NAME, "count_rust_xr_095d6607b5e9310f")]
    #[bench::empty(args = (0usize), setup = setup_rust_095d6607b5e9310f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_095d6607b5e9310f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_095d6607b5e9310f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_095d6607b5e9310f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_095d6607b5e9310f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_095d6607b5e9310f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_095d6607b5e9310f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_095d6607b5e9310f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_095d6607b5e9310f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_095d6607b5e9310f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_095d6607b5e9310f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_095d6607b5e9310f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_095d6607b5e9310f)]
    fn rust_095d6607b5e9310f(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_095d6607b5e9310f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_095d6607b5e9310f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_095D6607B5E9310F,
        GROUP_NAME,
        "count_rust_xr_095d6607b5e9310f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_095d6607b5e9310f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_095d6607b5e9310f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_095d6607b5e9310f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_095d6607b5e9310f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_095d6607b5e9310f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_095d6607b5e9310f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_095d6607b5e9310f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_095d6607b5e9310f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_095d6607b5e9310f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_095d6607b5e9310f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_095d6607b5e9310f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_095d6607b5e9310f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_095d6607b5e9310f)]
    fn reference_095d6607b5e9310f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_095d6607b5e9310f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0afb984c0826e154(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0AFB984C0826E154,
        GROUP_NAME,
        "count_rust_unrolled_loop_index_0afb984c0826e154"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0afb984c0826e154)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0afb984c0826e154)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0afb984c0826e154)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0afb984c0826e154)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0afb984c0826e154)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0afb984c0826e154)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0afb984c0826e154)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0afb984c0826e154)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0afb984c0826e154)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0afb984c0826e154)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0afb984c0826e154)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0afb984c0826e154)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0afb984c0826e154)]
    fn rust_0afb984c0826e154(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0afb984c0826e154"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0afb984c0826e154(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0AFB984C0826E154,
        GROUP_NAME,
        "count_rust_unrolled_loop_index_0afb984c0826e154"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0afb984c0826e154)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0afb984c0826e154)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0afb984c0826e154)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0afb984c0826e154)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0afb984c0826e154)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0afb984c0826e154)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0afb984c0826e154)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0afb984c0826e154)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0afb984c0826e154)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0afb984c0826e154)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0afb984c0826e154)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0afb984c0826e154)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0afb984c0826e154)]
    fn reference_0afb984c0826e154(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0afb984c0826e154"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0b6a8d3c9c902a8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0B6A8D3C9C902A8B,
        GROUP_NAME,
        "count_rust_pattern_0b6a8d3c9c902a8b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0b6a8d3c9c902a8b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0b6a8d3c9c902a8b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0b6a8d3c9c902a8b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0b6a8d3c9c902a8b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0b6a8d3c9c902a8b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0b6a8d3c9c902a8b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0b6a8d3c9c902a8b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0b6a8d3c9c902a8b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0b6a8d3c9c902a8b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0b6a8d3c9c902a8b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0b6a8d3c9c902a8b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0b6a8d3c9c902a8b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0b6a8d3c9c902a8b)]
    fn rust_0b6a8d3c9c902a8b(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0b6a8d3c9c902a8b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0b6a8d3c9c902a8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0B6A8D3C9C902A8B,
        GROUP_NAME,
        "count_rust_pattern_0b6a8d3c9c902a8b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0b6a8d3c9c902a8b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0b6a8d3c9c902a8b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0b6a8d3c9c902a8b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0b6a8d3c9c902a8b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0b6a8d3c9c902a8b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0b6a8d3c9c902a8b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0b6a8d3c9c902a8b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0b6a8d3c9c902a8b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0b6a8d3c9c902a8b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0b6a8d3c9c902a8b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0b6a8d3c9c902a8b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0b6a8d3c9c902a8b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0b6a8d3c9c902a8b)]
    fn reference_0b6a8d3c9c902a8b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0b6a8d3c9c902a8b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0d37d53ee30506ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0D37D53EE30506AE,
        GROUP_NAME,
        "count_rust_request_0d37d53ee30506ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0d37d53ee30506ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0d37d53ee30506ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0d37d53ee30506ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0d37d53ee30506ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0d37d53ee30506ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0d37d53ee30506ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0d37d53ee30506ae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0d37d53ee30506ae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0d37d53ee30506ae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0d37d53ee30506ae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0d37d53ee30506ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0d37d53ee30506ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0d37d53ee30506ae)]
    fn rust_0d37d53ee30506ae(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0d37d53ee30506ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0d37d53ee30506ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0D37D53EE30506AE,
        GROUP_NAME,
        "count_rust_request_0d37d53ee30506ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0d37d53ee30506ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0d37d53ee30506ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0d37d53ee30506ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0d37d53ee30506ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0d37d53ee30506ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0d37d53ee30506ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0d37d53ee30506ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0d37d53ee30506ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0d37d53ee30506ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0d37d53ee30506ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0d37d53ee30506ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0d37d53ee30506ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0d37d53ee30506ae)]
    fn reference_0d37d53ee30506ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0d37d53ee30506ae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0efe01ee788ed15b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0EFE01EE788ED15B,
        GROUP_NAME,
        "count_rust_jest_each_0efe01ee788ed15b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0efe01ee788ed15b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0efe01ee788ed15b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0efe01ee788ed15b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0efe01ee788ed15b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0efe01ee788ed15b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0efe01ee788ed15b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0efe01ee788ed15b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0efe01ee788ed15b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0efe01ee788ed15b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0efe01ee788ed15b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0efe01ee788ed15b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0efe01ee788ed15b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0efe01ee788ed15b)]
    fn rust_0efe01ee788ed15b(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0efe01ee788ed15b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0efe01ee788ed15b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0EFE01EE788ED15B,
        GROUP_NAME,
        "count_rust_jest_each_0efe01ee788ed15b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0efe01ee788ed15b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0efe01ee788ed15b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0efe01ee788ed15b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0efe01ee788ed15b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0efe01ee788ed15b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0efe01ee788ed15b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0efe01ee788ed15b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0efe01ee788ed15b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0efe01ee788ed15b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0efe01ee788ed15b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0efe01ee788ed15b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0efe01ee788ed15b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0efe01ee788ed15b)]
    fn reference_0efe01ee788ed15b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0efe01ee788ed15b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_10bd2ddfb7f02bdb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_10BD2DDFB7F02BDB, GROUP_NAME, "count_rust_hash_10bd2ddfb7f02bdb")]
    #[bench::empty(args = (0usize), setup = setup_rust_10bd2ddfb7f02bdb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_10bd2ddfb7f02bdb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_10bd2ddfb7f02bdb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_10bd2ddfb7f02bdb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_10bd2ddfb7f02bdb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_10bd2ddfb7f02bdb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_10bd2ddfb7f02bdb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_10bd2ddfb7f02bdb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_10bd2ddfb7f02bdb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_10bd2ddfb7f02bdb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_10bd2ddfb7f02bdb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_10bd2ddfb7f02bdb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_10bd2ddfb7f02bdb)]
    fn rust_10bd2ddfb7f02bdb(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_10bd2ddfb7f02bdb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_10bd2ddfb7f02bdb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_10BD2DDFB7F02BDB,
        GROUP_NAME,
        "count_rust_hash_10bd2ddfb7f02bdb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_10bd2ddfb7f02bdb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_10bd2ddfb7f02bdb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_10bd2ddfb7f02bdb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_10bd2ddfb7f02bdb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_10bd2ddfb7f02bdb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_10bd2ddfb7f02bdb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_10bd2ddfb7f02bdb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_10bd2ddfb7f02bdb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_10bd2ddfb7f02bdb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_10bd2ddfb7f02bdb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_10bd2ddfb7f02bdb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_10bd2ddfb7f02bdb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_10bd2ddfb7f02bdb)]
    fn reference_10bd2ddfb7f02bdb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_10bd2ddfb7f02bdb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_129a25ff4a81f0cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_129A25FF4A81F0CF,
        GROUP_NAME,
        "count_rust_itimeouterror_129a25ff4a81f0cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_129a25ff4a81f0cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_129a25ff4a81f0cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_129a25ff4a81f0cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_129a25ff4a81f0cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_129a25ff4a81f0cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_129a25ff4a81f0cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_129a25ff4a81f0cf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_129a25ff4a81f0cf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_129a25ff4a81f0cf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_129a25ff4a81f0cf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_129a25ff4a81f0cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_129a25ff4a81f0cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_129a25ff4a81f0cf)]
    fn rust_129a25ff4a81f0cf(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_129a25ff4a81f0cf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_129a25ff4a81f0cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_129A25FF4A81F0CF,
        GROUP_NAME,
        "count_rust_itimeouterror_129a25ff4a81f0cf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_129a25ff4a81f0cf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_129a25ff4a81f0cf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_129a25ff4a81f0cf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_129a25ff4a81f0cf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_129a25ff4a81f0cf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_129a25ff4a81f0cf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_129a25ff4a81f0cf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_129a25ff4a81f0cf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_129a25ff4a81f0cf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_129a25ff4a81f0cf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_129a25ff4a81f0cf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_129a25ff4a81f0cf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_129a25ff4a81f0cf)]
    fn reference_129a25ff4a81f0cf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_129a25ff4a81f0cf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1502f2377f0e0ce3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1502F2377F0E0CE3,
        GROUP_NAME,
        "count_rust_node_modules_1502f2377f0e0ce3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1502f2377f0e0ce3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1502f2377f0e0ce3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1502f2377f0e0ce3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1502f2377f0e0ce3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1502f2377f0e0ce3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1502f2377f0e0ce3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1502f2377f0e0ce3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1502f2377f0e0ce3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1502f2377f0e0ce3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1502f2377f0e0ce3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1502f2377f0e0ce3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1502f2377f0e0ce3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1502f2377f0e0ce3)]
    fn rust_1502f2377f0e0ce3(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1502f2377f0e0ce3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1502f2377f0e0ce3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1502F2377F0E0CE3,
        GROUP_NAME,
        "count_rust_node_modules_1502f2377f0e0ce3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1502f2377f0e0ce3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1502f2377f0e0ce3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1502f2377f0e0ce3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1502f2377f0e0ce3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1502f2377f0e0ce3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1502f2377f0e0ce3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1502f2377f0e0ce3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1502f2377f0e0ce3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1502f2377f0e0ce3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1502f2377f0e0ce3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1502f2377f0e0ce3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1502f2377f0e0ce3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1502f2377f0e0ce3)]
    fn reference_1502f2377f0e0ce3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1502f2377f0e0ce3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_16125219b0c92b52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_16125219B0C92B52, GROUP_NAME, "count_rust_bsd_16125219b0c92b52")]
    #[bench::empty(args = (0usize), setup = setup_rust_16125219b0c92b52)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_16125219b0c92b52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_16125219b0c92b52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_16125219b0c92b52)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_16125219b0c92b52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_16125219b0c92b52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_16125219b0c92b52)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_16125219b0c92b52)]
    #[bench::space_run(args = (8usize), setup = setup_rust_16125219b0c92b52)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_16125219b0c92b52)]
    #[bench::alternating(args = (10usize), setup = setup_rust_16125219b0c92b52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_16125219b0c92b52)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_16125219b0c92b52)]
    fn rust_16125219b0c92b52(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_16125219b0c92b52"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_16125219b0c92b52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_16125219B0C92B52,
        GROUP_NAME,
        "count_rust_bsd_16125219b0c92b52"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_16125219b0c92b52)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_16125219b0c92b52)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_16125219b0c92b52)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_16125219b0c92b52)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_16125219b0c92b52)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_16125219b0c92b52)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_16125219b0c92b52)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_16125219b0c92b52)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_16125219b0c92b52)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_16125219b0c92b52)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_16125219b0c92b52)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_16125219b0c92b52)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_16125219b0c92b52)]
    fn reference_16125219b0c92b52(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_16125219b0c92b52"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_166bc6ab4891303e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_166BC6AB4891303E,
        GROUP_NAME,
        "count_rust_js_yaml_166bc6ab4891303e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_166bc6ab4891303e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_166bc6ab4891303e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_166bc6ab4891303e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_166bc6ab4891303e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_166bc6ab4891303e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_166bc6ab4891303e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_166bc6ab4891303e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_166bc6ab4891303e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_166bc6ab4891303e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_166bc6ab4891303e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_166bc6ab4891303e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_166bc6ab4891303e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_166bc6ab4891303e)]
    fn rust_166bc6ab4891303e(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_166bc6ab4891303e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_166bc6ab4891303e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_166BC6AB4891303E,
        GROUP_NAME,
        "count_rust_js_yaml_166bc6ab4891303e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_166bc6ab4891303e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_166bc6ab4891303e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_166bc6ab4891303e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_166bc6ab4891303e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_166bc6ab4891303e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_166bc6ab4891303e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_166bc6ab4891303e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_166bc6ab4891303e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_166bc6ab4891303e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_166bc6ab4891303e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_166bc6ab4891303e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_166bc6ab4891303e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_166bc6ab4891303e)]
    fn reference_166bc6ab4891303e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_166bc6ab4891303e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_192c9a0b52ee1d85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_192C9A0B52EE1D85,
        GROUP_NAME,
        "count_rust_has_not_192c9a0b52ee1d85"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_192c9a0b52ee1d85)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_192c9a0b52ee1d85)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_192c9a0b52ee1d85)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_192c9a0b52ee1d85)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_192c9a0b52ee1d85)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_192c9a0b52ee1d85)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_192c9a0b52ee1d85)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_192c9a0b52ee1d85)]
    #[bench::space_run(args = (8usize), setup = setup_rust_192c9a0b52ee1d85)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_192c9a0b52ee1d85)]
    #[bench::alternating(args = (10usize), setup = setup_rust_192c9a0b52ee1d85)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_192c9a0b52ee1d85)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_192c9a0b52ee1d85)]
    fn rust_192c9a0b52ee1d85(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_192c9a0b52ee1d85"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_192c9a0b52ee1d85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_192C9A0B52EE1D85,
        GROUP_NAME,
        "count_rust_has_not_192c9a0b52ee1d85"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_192c9a0b52ee1d85)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_192c9a0b52ee1d85)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_192c9a0b52ee1d85)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_192c9a0b52ee1d85)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_192c9a0b52ee1d85)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_192c9a0b52ee1d85)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_192c9a0b52ee1d85)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_192c9a0b52ee1d85)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_192c9a0b52ee1d85)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_192c9a0b52ee1d85)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_192c9a0b52ee1d85)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_192c9a0b52ee1d85)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_192c9a0b52ee1d85)]
    fn reference_192c9a0b52ee1d85(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_192c9a0b52ee1d85"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_198f7792efdd816c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_198F7792EFDD816C, GROUP_NAME, "count_rust_at_198f7792efdd816c")]
    #[bench::empty(args = (0usize), setup = setup_rust_198f7792efdd816c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_198f7792efdd816c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_198f7792efdd816c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_198f7792efdd816c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_198f7792efdd816c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_198f7792efdd816c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_198f7792efdd816c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_198f7792efdd816c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_198f7792efdd816c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_198f7792efdd816c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_198f7792efdd816c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_198f7792efdd816c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_198f7792efdd816c)]
    fn rust_198f7792efdd816c(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_198f7792efdd816c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_198f7792efdd816c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_198F7792EFDD816C,
        GROUP_NAME,
        "count_rust_at_198f7792efdd816c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_198f7792efdd816c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_198f7792efdd816c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_198f7792efdd816c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_198f7792efdd816c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_198f7792efdd816c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_198f7792efdd816c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_198f7792efdd816c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_198f7792efdd816c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_198f7792efdd816c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_198f7792efdd816c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_198f7792efdd816c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_198f7792efdd816c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_198f7792efdd816c)]
    fn reference_198f7792efdd816c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_198f7792efdd816c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_19eef2d61d9e6d4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_19EEF2D61D9E6D4A,
        GROUP_NAME,
        "count_rust_invalid_input_19eef2d61d9e6d4a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_19eef2d61d9e6d4a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_19eef2d61d9e6d4a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_19eef2d61d9e6d4a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_19eef2d61d9e6d4a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_19eef2d61d9e6d4a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_19eef2d61d9e6d4a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_19eef2d61d9e6d4a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_19eef2d61d9e6d4a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_19eef2d61d9e6d4a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_19eef2d61d9e6d4a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_19eef2d61d9e6d4a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_19eef2d61d9e6d4a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_19eef2d61d9e6d4a)]
    fn rust_19eef2d61d9e6d4a(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_19eef2d61d9e6d4a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_19eef2d61d9e6d4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_19EEF2D61D9E6D4A,
        GROUP_NAME,
        "count_rust_invalid_input_19eef2d61d9e6d4a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_19eef2d61d9e6d4a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_19eef2d61d9e6d4a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_19eef2d61d9e6d4a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_19eef2d61d9e6d4a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_19eef2d61d9e6d4a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_19eef2d61d9e6d4a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_19eef2d61d9e6d4a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_19eef2d61d9e6d4a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_19eef2d61d9e6d4a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_19eef2d61d9e6d4a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_19eef2d61d9e6d4a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_19eef2d61d9e6d4a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_19eef2d61d9e6d4a)]
    fn reference_19eef2d61d9e6d4a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_19eef2d61d9e6d4a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1de24aa49d0ecfb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1DE24AA49D0ECFB5, GROUP_NAME, "count_rust_mjs_1de24aa49d0ecfb5")]
    #[bench::empty(args = (0usize), setup = setup_rust_1de24aa49d0ecfb5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1de24aa49d0ecfb5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1de24aa49d0ecfb5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1de24aa49d0ecfb5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1de24aa49d0ecfb5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1de24aa49d0ecfb5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1de24aa49d0ecfb5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1de24aa49d0ecfb5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1de24aa49d0ecfb5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1de24aa49d0ecfb5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1de24aa49d0ecfb5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1de24aa49d0ecfb5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1de24aa49d0ecfb5)]
    fn rust_1de24aa49d0ecfb5(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1de24aa49d0ecfb5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1de24aa49d0ecfb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1DE24AA49D0ECFB5,
        GROUP_NAME,
        "count_rust_mjs_1de24aa49d0ecfb5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1de24aa49d0ecfb5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1de24aa49d0ecfb5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1de24aa49d0ecfb5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1de24aa49d0ecfb5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1de24aa49d0ecfb5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1de24aa49d0ecfb5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1de24aa49d0ecfb5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1de24aa49d0ecfb5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1de24aa49d0ecfb5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1de24aa49d0ecfb5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1de24aa49d0ecfb5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1de24aa49d0ecfb5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1de24aa49d0ecfb5)]
    fn reference_1de24aa49d0ecfb5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1de24aa49d0ecfb5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1e6a4d19b56bf955(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1E6A4D19B56BF955, GROUP_NAME, "count_rust_mit_1e6a4d19b56bf955")]
    #[bench::empty(args = (0usize), setup = setup_rust_1e6a4d19b56bf955)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1e6a4d19b56bf955)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1e6a4d19b56bf955)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1e6a4d19b56bf955)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1e6a4d19b56bf955)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1e6a4d19b56bf955)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1e6a4d19b56bf955)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1e6a4d19b56bf955)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1e6a4d19b56bf955)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1e6a4d19b56bf955)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1e6a4d19b56bf955)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1e6a4d19b56bf955)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1e6a4d19b56bf955)]
    fn rust_1e6a4d19b56bf955(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1e6a4d19b56bf955"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1e6a4d19b56bf955(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1E6A4D19B56BF955,
        GROUP_NAME,
        "count_rust_mit_1e6a4d19b56bf955"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1e6a4d19b56bf955)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1e6a4d19b56bf955)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1e6a4d19b56bf955)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1e6a4d19b56bf955)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1e6a4d19b56bf955)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1e6a4d19b56bf955)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1e6a4d19b56bf955)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1e6a4d19b56bf955)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1e6a4d19b56bf955)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1e6a4d19b56bf955)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1e6a4d19b56bf955)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1e6a4d19b56bf955)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1e6a4d19b56bf955)]
    fn reference_1e6a4d19b56bf955(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1e6a4d19b56bf955"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1f4f9aa2ce900e6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1F4F9AA2CE900E6B, GROUP_NAME, "count_rust_mat4_1f4f9aa2ce900e6b")]
    #[bench::empty(args = (0usize), setup = setup_rust_1f4f9aa2ce900e6b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1f4f9aa2ce900e6b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1f4f9aa2ce900e6b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1f4f9aa2ce900e6b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1f4f9aa2ce900e6b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1f4f9aa2ce900e6b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1f4f9aa2ce900e6b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1f4f9aa2ce900e6b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1f4f9aa2ce900e6b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1f4f9aa2ce900e6b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1f4f9aa2ce900e6b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1f4f9aa2ce900e6b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1f4f9aa2ce900e6b)]
    fn rust_1f4f9aa2ce900e6b(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1f4f9aa2ce900e6b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1f4f9aa2ce900e6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1F4F9AA2CE900E6B,
        GROUP_NAME,
        "count_rust_mat4_1f4f9aa2ce900e6b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1f4f9aa2ce900e6b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1f4f9aa2ce900e6b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1f4f9aa2ce900e6b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1f4f9aa2ce900e6b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1f4f9aa2ce900e6b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1f4f9aa2ce900e6b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1f4f9aa2ce900e6b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1f4f9aa2ce900e6b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1f4f9aa2ce900e6b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1f4f9aa2ce900e6b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1f4f9aa2ce900e6b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1f4f9aa2ce900e6b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1f4f9aa2ce900e6b)]
    fn reference_1f4f9aa2ce900e6b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1f4f9aa2ce900e6b"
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
                criterion::BenchmarkId::new(RUST_00883E24ABE1A3A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_00883e24abe1a3a0(regime);
                    bencher.iter(|| rust_00883e24abe1a3a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_00883E24ABE1A3A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_00883e24abe1a3a0(regime);
                    bencher.iter(|| reference_00883e24abe1a3a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_024B52CE96316C0D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_024b52ce96316c0d(regime);
                    bencher.iter(|| rust_024b52ce96316c0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_024B52CE96316C0D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_024b52ce96316c0d(regime);
                    bencher.iter(|| reference_024b52ce96316c0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_037DC1436F724245.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_037dc1436f724245(regime);
                    bencher.iter(|| rust_037dc1436f724245(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_037DC1436F724245.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_037dc1436f724245(regime);
                    bencher.iter(|| reference_037dc1436f724245(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_041BB819A66DB600.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_041bb819a66db600(regime);
                    bencher.iter(|| rust_041bb819a66db600(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_041BB819A66DB600.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_041bb819a66db600(regime);
                    bencher.iter(|| reference_041bb819a66db600(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0422823C98D47488.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0422823c98d47488(regime);
                    bencher.iter(|| rust_0422823c98d47488(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0422823C98D47488.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0422823c98d47488(regime);
                    bencher.iter(|| reference_0422823c98d47488(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_045898EADA2F3FDD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_045898eada2f3fdd(regime);
                    bencher.iter(|| rust_045898eada2f3fdd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_045898EADA2F3FDD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_045898eada2f3fdd(regime);
                    bencher.iter(|| reference_045898eada2f3fdd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_049BE621D6497CA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_049be621d6497ca5(regime);
                    bencher.iter(|| rust_049be621d6497ca5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_049BE621D6497CA5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_049be621d6497ca5(regime);
                    bencher.iter(|| reference_049be621d6497ca5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_077AC812A8665D5A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_077ac812a8665d5a(regime);
                    bencher.iter(|| rust_077ac812a8665d5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_077AC812A8665D5A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_077ac812a8665d5a(regime);
                    bencher.iter(|| reference_077ac812a8665d5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_07B53D07B4815E69.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_07b53d07b4815e69(regime);
                    bencher.iter(|| rust_07b53d07b4815e69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_07B53D07B4815E69.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_07b53d07b4815e69(regime);
                    bencher.iter(|| reference_07b53d07b4815e69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_07D37C07B49AC705.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_07d37c07b49ac705(regime);
                    bencher.iter(|| rust_07d37c07b49ac705(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_07D37C07B49AC705.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_07d37c07b49ac705(regime);
                    bencher.iter(|| reference_07d37c07b49ac705(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_07DA69DDBC0D4C69.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_07da69ddbc0d4c69(regime);
                    bencher.iter(|| rust_07da69ddbc0d4c69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_07DA69DDBC0D4C69.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_07da69ddbc0d4c69(regime);
                    bencher.iter(|| reference_07da69ddbc0d4c69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_08035107B4C3A1B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_08035107b4c3a1b6(regime);
                    bencher.iter(|| rust_08035107b4c3a1b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08035107B4C3A1B6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08035107b4c3a1b6(regime);
                    bencher.iter(|| reference_08035107b4c3a1b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_080F5D19176D345D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_080f5d19176d345d(regime);
                    bencher.iter(|| rust_080f5d19176d345d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_080F5D19176D345D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_080f5d19176d345d(regime);
                    bencher.iter(|| reference_080f5d19176d345d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_08108A07B4CE8CED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_08108a07b4ce8ced(regime);
                    bencher.iter(|| rust_08108a07b4ce8ced(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08108A07B4CE8CED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08108a07b4ce8ced(regime);
                    bencher.iter(|| reference_08108a07b4ce8ced(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_08A64607B54DF055.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_08a64607b54df055(regime);
                    bencher.iter(|| rust_08a64607b54df055(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08A64607B54DF055.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08a64607b54df055(regime);
                    bencher.iter(|| reference_08a64607b54df055(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_08E6BD98452E6BB9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_08e6bd98452e6bb9(regime);
                    bencher.iter(|| rust_08e6bd98452e6bb9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08E6BD98452E6BB9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08e6bd98452e6bb9(regime);
                    bencher.iter(|| reference_08e6bd98452e6bb9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_095D6607B5E9310F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_095d6607b5e9310f(regime);
                    bencher.iter(|| rust_095d6607b5e9310f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_095D6607B5E9310F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_095d6607b5e9310f(regime);
                    bencher.iter(|| reference_095d6607b5e9310f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0AFB984C0826E154.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0afb984c0826e154(regime);
                    bencher.iter(|| rust_0afb984c0826e154(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0AFB984C0826E154.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0afb984c0826e154(regime);
                    bencher.iter(|| reference_0afb984c0826e154(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0B6A8D3C9C902A8B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0b6a8d3c9c902a8b(regime);
                    bencher.iter(|| rust_0b6a8d3c9c902a8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0B6A8D3C9C902A8B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0b6a8d3c9c902a8b(regime);
                    bencher.iter(|| reference_0b6a8d3c9c902a8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0D37D53EE30506AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0d37d53ee30506ae(regime);
                    bencher.iter(|| rust_0d37d53ee30506ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0D37D53EE30506AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0d37d53ee30506ae(regime);
                    bencher.iter(|| reference_0d37d53ee30506ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0EFE01EE788ED15B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0efe01ee788ed15b(regime);
                    bencher.iter(|| rust_0efe01ee788ed15b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0EFE01EE788ED15B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0efe01ee788ed15b(regime);
                    bencher.iter(|| reference_0efe01ee788ed15b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_10BD2DDFB7F02BDB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_10bd2ddfb7f02bdb(regime);
                    bencher.iter(|| rust_10bd2ddfb7f02bdb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_10BD2DDFB7F02BDB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_10bd2ddfb7f02bdb(regime);
                    bencher.iter(|| reference_10bd2ddfb7f02bdb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_129A25FF4A81F0CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_129a25ff4a81f0cf(regime);
                    bencher.iter(|| rust_129a25ff4a81f0cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_129A25FF4A81F0CF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_129a25ff4a81f0cf(regime);
                    bencher.iter(|| reference_129a25ff4a81f0cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1502F2377F0E0CE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1502f2377f0e0ce3(regime);
                    bencher.iter(|| rust_1502f2377f0e0ce3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1502F2377F0E0CE3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1502f2377f0e0ce3(regime);
                    bencher.iter(|| reference_1502f2377f0e0ce3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_16125219B0C92B52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_16125219b0c92b52(regime);
                    bencher.iter(|| rust_16125219b0c92b52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_16125219B0C92B52.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_16125219b0c92b52(regime);
                    bencher.iter(|| reference_16125219b0c92b52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_166BC6AB4891303E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_166bc6ab4891303e(regime);
                    bencher.iter(|| rust_166bc6ab4891303e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_166BC6AB4891303E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_166bc6ab4891303e(regime);
                    bencher.iter(|| reference_166bc6ab4891303e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_192C9A0B52EE1D85.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_192c9a0b52ee1d85(regime);
                    bencher.iter(|| rust_192c9a0b52ee1d85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_192C9A0B52EE1D85.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_192c9a0b52ee1d85(regime);
                    bencher.iter(|| reference_192c9a0b52ee1d85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_198F7792EFDD816C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_198f7792efdd816c(regime);
                    bencher.iter(|| rust_198f7792efdd816c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_198F7792EFDD816C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_198f7792efdd816c(regime);
                    bencher.iter(|| reference_198f7792efdd816c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_19EEF2D61D9E6D4A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_19eef2d61d9e6d4a(regime);
                    bencher.iter(|| rust_19eef2d61d9e6d4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_19EEF2D61D9E6D4A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_19eef2d61d9e6d4a(regime);
                    bencher.iter(|| reference_19eef2d61d9e6d4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1DE24AA49D0ECFB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1de24aa49d0ecfb5(regime);
                    bencher.iter(|| rust_1de24aa49d0ecfb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1DE24AA49D0ECFB5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1de24aa49d0ecfb5(regime);
                    bencher.iter(|| reference_1de24aa49d0ecfb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1E6A4D19B56BF955.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1e6a4d19b56bf955(regime);
                    bencher.iter(|| rust_1e6a4d19b56bf955(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1E6A4D19B56BF955.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1e6a4d19b56bf955(regime);
                    bencher.iter(|| reference_1e6a4d19b56bf955(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1F4F9AA2CE900E6B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1f4f9aa2ce900e6b(regime);
                    bencher.iter(|| rust_1f4f9aa2ce900e6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1F4F9AA2CE900E6B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1f4f9aa2ce900e6b(regime);
                    bencher.iter(|| reference_1f4f9aa2ce900e6b(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_00883E24ABE1A3A0 , REFERENCE_00883E24ABE1A3A0 , RUST_024B52CE96316C0D , REFERENCE_024B52CE96316C0D , RUST_037DC1436F724245 , REFERENCE_037DC1436F724245 , RUST_041BB819A66DB600 , REFERENCE_041BB819A66DB600 , RUST_0422823C98D47488 , REFERENCE_0422823C98D47488 , RUST_045898EADA2F3FDD , REFERENCE_045898EADA2F3FDD , RUST_049BE621D6497CA5 , REFERENCE_049BE621D6497CA5 , RUST_077AC812A8665D5A , REFERENCE_077AC812A8665D5A , RUST_07B53D07B4815E69 , REFERENCE_07B53D07B4815E69 , RUST_07D37C07B49AC705 , REFERENCE_07D37C07B49AC705 , RUST_07DA69DDBC0D4C69 , REFERENCE_07DA69DDBC0D4C69 , RUST_08035107B4C3A1B6 , REFERENCE_08035107B4C3A1B6 , RUST_080F5D19176D345D , REFERENCE_080F5D19176D345D , RUST_08108A07B4CE8CED , REFERENCE_08108A07B4CE8CED , RUST_08A64607B54DF055 , REFERENCE_08A64607B54DF055 , RUST_08E6BD98452E6BB9 , REFERENCE_08E6BD98452E6BB9 , RUST_095D6607B5E9310F , REFERENCE_095D6607B5E9310F , RUST_0AFB984C0826E154 , REFERENCE_0AFB984C0826E154 , RUST_0B6A8D3C9C902A8B , REFERENCE_0B6A8D3C9C902A8B , RUST_0D37D53EE30506AE , REFERENCE_0D37D53EE30506AE , RUST_0EFE01EE788ED15B , REFERENCE_0EFE01EE788ED15B , RUST_10BD2DDFB7F02BDB , REFERENCE_10BD2DDFB7F02BDB , RUST_129A25FF4A81F0CF , REFERENCE_129A25FF4A81F0CF , RUST_1502F2377F0E0CE3 , REFERENCE_1502F2377F0E0CE3 , RUST_16125219B0C92B52 , REFERENCE_16125219B0C92B52 , RUST_166BC6AB4891303E , REFERENCE_166BC6AB4891303E , RUST_192C9A0B52EE1D85 , REFERENCE_192C9A0B52EE1D85 , RUST_198F7792EFDD816C , REFERENCE_198F7792EFDD816C , RUST_19EEF2D61D9E6D4A , REFERENCE_19EEF2D61D9E6D4A , RUST_1DE24AA49D0ECFB5 , REFERENCE_1DE24AA49D0ECFB5 , RUST_1E6A4D19B56BF955 , REFERENCE_1E6A4D19B56BF955 , RUST_1F4F9AA2CE900E6B , REFERENCE_1F4F9AA2CE900E6B] , } , } ,);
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
