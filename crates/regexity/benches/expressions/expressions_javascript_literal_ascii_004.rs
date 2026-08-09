//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_literal_ascii_004";
regexity::regex!(Native0, "%5B", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "%5B", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "%N%", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "%N%", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "UNION_CLIPPING_PLANES", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "UNION_CLIPPING_PLANES", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\{platform\\}", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\{platform\\}", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\?commonjs-proxy", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\?commonjs-proxy", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "INSERTID", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "INSERTID", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "BlueOak", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "BlueOak", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "float", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "float", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, ";base64", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, ";base64", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\[resource\\]", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\[resource\\]", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\/\\/", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\/\\/", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "jest-jasmine2", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "jest-jasmine2", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\t\\n", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\t\\n", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "Animation", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "Animation", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "]]>", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "]]>", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "NUM_SPOT_LIGHT_SHADOWS_WITH_MAPS",
    dialect = JavaScript
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "NUM_SPOT_LIGHT_SHADOWS_WITH_MAPS", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "LGPL", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "LGPL", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "pierce_frames", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "pierce_frames", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\{indent\\}", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\{indent\\}", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\{1,4\\}", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\{1,4\\}", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "get_by_alt_text", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "get_by_alt_text", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\.js", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\.js", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "<!--", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "<!--", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\$Partial", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\$Partial", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\\\ ", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\\\ ", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "\\\\\"", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\\\\"", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\\\`", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\\\`", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "\\\\n", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\\\n", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "\\\\r", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "\\\\r", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "\\[loaders\\]\\[resource\\]",
    dialect = JavaScript
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\[loaders\\]\\[resource\\]", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "new\\(\\)", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "new\\(\\)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "NUM_POINT_LIGHT_SHADOWS", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "NUM_POINT_LIGHT_SHADOWS", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 379usize,
        id: "9982a717b720d1d7",
        pattern: "%5B",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/routing/generator.ts",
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
        index: 385usize,
        id: "99d78417b768d65d",
        pattern: "%N%",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/compare-html-minifiers.js",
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
        index: 5201usize,
        id: "9d29cf81d8fa265f",
        pattern: "UNION_CLIPPING_PLANES",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/renderers/webgl/WebGLProgram.js",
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
        index: 8538usize,
        id: "9da0e0a2b9619e58",
        pattern: "\\{platform\\}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/config/lib/definitions/definitions.js",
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
        index: 6937usize,
        id: "9db921408bf3d253",
        pattern: "\\?commonjs-proxy",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-vite/src/index.ts",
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
        index: 4902usize,
        id: "9e2d1b29a040af95",
        pattern: "INSERTID",
        engine: "ECMAScript RegExp",
        url: "https://github.com/puppeteer/puppeteer/blob/18d58ff50af8075115c1c15916c97c16fac45796/tools/mocha-runner/src/mocha-runner.ts",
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
        index: 4667usize,
        id: "9f3922e570b8ac6a",
        pattern: "BlueOak",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/Makefile.js",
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
        index: 13292usize,
        id: "a00a62a942b20165",
        pattern: "float",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/nodes/core/NodeUtils.js",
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
        index: 4195usize,
        id: "a0bff0214cee4c65",
        pattern: ";base64",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/helpers/estimateDataURLDecodedBytes.js",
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
        index: 7458usize,
        id: "a12932658617095f",
        pattern: "\\[resource\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/ModuleFilenameHelpers.js",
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
        index: 6867usize,
        id: "a2ba733c610e7f5d",
        pattern: "\\/\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-css/utilities/index.js",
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
        index: 13499usize,
        id: "a2ff72452469efef",
        pattern: "jest-jasmine2",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/e2e/transform/babel-jest-ignored/babel.config.js",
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
        index: 8374usize,
        id: "a37c473d83f6e347",
        pattern: "\\t\\n",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/libnpmdiff/lib/format-diff.js",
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
        index: 4621usize,
        id: "a602e3fd3f2d98fd",
        pattern: "Animation",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/utils/llms/build.js",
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
        index: 8565usize,
        id: "a792c31a02b3b9c3",
        pattern: "]]>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright/src/reporters/junit.ts",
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
        index: 5015usize,
        id: "a8a0eee283e75ce0",
        pattern: "NUM_SPOT_LIGHT_SHADOWS_WITH_MAPS",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/renderers/webgl/WebGLProgram.js",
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
        index: 4929usize,
        id: "a96277b54e716590",
        pattern: "LGPL",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/Makefile.js",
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
        index: 13638usize,
        id: "a9ae4bebdf5611d4",
        pattern: "pierce_frames",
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
        index: 8535usize,
        id: "a9cb2f8674a16c59",
        pattern: "\\{indent\\}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright/src/runner/rebase.ts",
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
        index: 8477usize,
        id: "aa32840c9ea3beb8",
        pattern: "\\{1,4\\}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-css-data.js",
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
        index: 13314usize,
        id: "aabad16e7bf0cc2d",
        pattern: "get_by_alt_text",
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
        index: 6735usize,
        id: "adc0f83c67f8a384",
        pattern: "\\.js",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/cli/add/index.ts",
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
        index: 4197usize,
        id: "aefa841af0e56f1c",
        pattern: "<!--",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/html/HtmlGenerator.js",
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
        index: 6268usize,
        id: "b168148c4585ad52",
        pattern: "\\$Partial",
        engine: "ECMAScript RegExp",
        url: "https://github.com/parcel-bundler/parcel/blob/59484858a1a0bcbb71f74088956bb437a2db6505/packages/core/types-internal/scripts/build-ts.js",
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
        index: 7463usize,
        id: "b17ed61a08ad947f",
        pattern: "\\\\ ",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/commands/completion.js",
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
        index: 7464usize,
        id: "b17ed81a08ad97e5",
        pattern: "\\\\\"",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/stringUtils.ts",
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
        index: 7537usize,
        id: "b17f161a08ae013f",
        pattern: "\\\\`",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/events/error.ts",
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
        index: 7539usize,
        id: "b17f1c1a08ae0b71",
        pattern: "\\\\n",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/config/reader/src/getNetworkConfigs.ts",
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
        index: 7540usize,
        id: "b17f281a08ae1fd5",
        pattern: "\\\\r",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/DotenvPlugin.js",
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
        index: 7448usize,
        id: "b51bc807f68eff1d",
        pattern: "\\[loaders\\]\\[resource\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/ModuleFilenameHelpers.js",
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
        index: 13579usize,
        id: "b5b8cd4edab2a9de",
        pattern: "new\\(\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 5009usize,
        id: "b5f851e10a67115b",
        pattern: "NUM_POINT_LIGHT_SHADOWS",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/renderers/webgl/WebGLProgram.js",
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
    fn setup_rust_9982a717b720d1d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9982A717B720D1D7, GROUP_NAME, "count_rust_5b_9982a717b720d1d7")]
    #[bench::empty(args = (0usize), setup = setup_rust_9982a717b720d1d7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9982a717b720d1d7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9982a717b720d1d7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9982a717b720d1d7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9982a717b720d1d7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9982a717b720d1d7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9982a717b720d1d7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9982a717b720d1d7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9982a717b720d1d7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9982a717b720d1d7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9982a717b720d1d7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9982a717b720d1d7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9982a717b720d1d7)]
    fn rust_9982a717b720d1d7(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9982a717b720d1d7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9982a717b720d1d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9982A717B720D1D7,
        GROUP_NAME,
        "count_rust_5b_9982a717b720d1d7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9982a717b720d1d7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9982a717b720d1d7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9982a717b720d1d7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9982a717b720d1d7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9982a717b720d1d7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9982a717b720d1d7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9982a717b720d1d7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9982a717b720d1d7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9982a717b720d1d7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9982a717b720d1d7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9982a717b720d1d7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9982a717b720d1d7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9982a717b720d1d7)]
    fn reference_9982a717b720d1d7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9982a717b720d1d7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_99d78417b768d65d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_99D78417B768D65D, GROUP_NAME, "count_rust_n_99d78417b768d65d")]
    #[bench::empty(args = (0usize), setup = setup_rust_99d78417b768d65d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_99d78417b768d65d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_99d78417b768d65d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_99d78417b768d65d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_99d78417b768d65d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_99d78417b768d65d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_99d78417b768d65d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_99d78417b768d65d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_99d78417b768d65d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_99d78417b768d65d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_99d78417b768d65d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_99d78417b768d65d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_99d78417b768d65d)]
    fn rust_99d78417b768d65d(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_99d78417b768d65d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_99d78417b768d65d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_99D78417B768D65D,
        GROUP_NAME,
        "count_rust_n_99d78417b768d65d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_99d78417b768d65d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_99d78417b768d65d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_99d78417b768d65d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_99d78417b768d65d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_99d78417b768d65d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_99d78417b768d65d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_99d78417b768d65d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_99d78417b768d65d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_99d78417b768d65d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_99d78417b768d65d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_99d78417b768d65d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_99d78417b768d65d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_99d78417b768d65d)]
    fn reference_99d78417b768d65d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_99d78417b768d65d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9d29cf81d8fa265f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9D29CF81D8FA265F,
        GROUP_NAME,
        "count_rust_union_clipping_planes_9d29cf81d8fa265f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9d29cf81d8fa265f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9d29cf81d8fa265f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9d29cf81d8fa265f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9d29cf81d8fa265f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9d29cf81d8fa265f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9d29cf81d8fa265f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9d29cf81d8fa265f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9d29cf81d8fa265f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9d29cf81d8fa265f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9d29cf81d8fa265f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9d29cf81d8fa265f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9d29cf81d8fa265f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9d29cf81d8fa265f)]
    fn rust_9d29cf81d8fa265f(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9d29cf81d8fa265f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9d29cf81d8fa265f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9D29CF81D8FA265F,
        GROUP_NAME,
        "count_rust_union_clipping_planes_9d29cf81d8fa265f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9d29cf81d8fa265f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9d29cf81d8fa265f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9d29cf81d8fa265f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9d29cf81d8fa265f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9d29cf81d8fa265f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9d29cf81d8fa265f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9d29cf81d8fa265f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9d29cf81d8fa265f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9d29cf81d8fa265f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9d29cf81d8fa265f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9d29cf81d8fa265f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9d29cf81d8fa265f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9d29cf81d8fa265f)]
    fn reference_9d29cf81d8fa265f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9d29cf81d8fa265f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9da0e0a2b9619e58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9DA0E0A2B9619E58,
        GROUP_NAME,
        "count_rust_platform_9da0e0a2b9619e58"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9da0e0a2b9619e58)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9da0e0a2b9619e58)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9da0e0a2b9619e58)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9da0e0a2b9619e58)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9da0e0a2b9619e58)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9da0e0a2b9619e58)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9da0e0a2b9619e58)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9da0e0a2b9619e58)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9da0e0a2b9619e58)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9da0e0a2b9619e58)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9da0e0a2b9619e58)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9da0e0a2b9619e58)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9da0e0a2b9619e58)]
    fn rust_9da0e0a2b9619e58(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9da0e0a2b9619e58"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9da0e0a2b9619e58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9DA0E0A2B9619E58,
        GROUP_NAME,
        "count_rust_platform_9da0e0a2b9619e58"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9da0e0a2b9619e58)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9da0e0a2b9619e58)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9da0e0a2b9619e58)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9da0e0a2b9619e58)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9da0e0a2b9619e58)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9da0e0a2b9619e58)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9da0e0a2b9619e58)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9da0e0a2b9619e58)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9da0e0a2b9619e58)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9da0e0a2b9619e58)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9da0e0a2b9619e58)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9da0e0a2b9619e58)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9da0e0a2b9619e58)]
    fn reference_9da0e0a2b9619e58(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9da0e0a2b9619e58"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9db921408bf3d253(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9DB921408BF3D253,
        GROUP_NAME,
        "count_rust_commonjs_proxy_9db921408bf3d253"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9db921408bf3d253)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9db921408bf3d253)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9db921408bf3d253)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9db921408bf3d253)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9db921408bf3d253)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9db921408bf3d253)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9db921408bf3d253)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9db921408bf3d253)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9db921408bf3d253)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9db921408bf3d253)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9db921408bf3d253)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9db921408bf3d253)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9db921408bf3d253)]
    fn rust_9db921408bf3d253(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9db921408bf3d253"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9db921408bf3d253(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9DB921408BF3D253,
        GROUP_NAME,
        "count_rust_commonjs_proxy_9db921408bf3d253"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9db921408bf3d253)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9db921408bf3d253)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9db921408bf3d253)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9db921408bf3d253)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9db921408bf3d253)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9db921408bf3d253)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9db921408bf3d253)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9db921408bf3d253)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9db921408bf3d253)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9db921408bf3d253)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9db921408bf3d253)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9db921408bf3d253)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9db921408bf3d253)]
    fn reference_9db921408bf3d253(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9db921408bf3d253"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9e2d1b29a040af95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9E2D1B29A040AF95,
        GROUP_NAME,
        "count_rust_insertid_9e2d1b29a040af95"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9e2d1b29a040af95)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9e2d1b29a040af95)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9e2d1b29a040af95)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9e2d1b29a040af95)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9e2d1b29a040af95)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9e2d1b29a040af95)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9e2d1b29a040af95)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9e2d1b29a040af95)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9e2d1b29a040af95)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9e2d1b29a040af95)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9e2d1b29a040af95)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9e2d1b29a040af95)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9e2d1b29a040af95)]
    fn rust_9e2d1b29a040af95(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9e2d1b29a040af95"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9e2d1b29a040af95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9E2D1B29A040AF95,
        GROUP_NAME,
        "count_rust_insertid_9e2d1b29a040af95"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9e2d1b29a040af95)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9e2d1b29a040af95)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9e2d1b29a040af95)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9e2d1b29a040af95)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9e2d1b29a040af95)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9e2d1b29a040af95)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9e2d1b29a040af95)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9e2d1b29a040af95)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9e2d1b29a040af95)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9e2d1b29a040af95)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9e2d1b29a040af95)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9e2d1b29a040af95)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9e2d1b29a040af95)]
    fn reference_9e2d1b29a040af95(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9e2d1b29a040af95"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9f3922e570b8ac6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9F3922E570B8AC6A,
        GROUP_NAME,
        "count_rust_blueoak_9f3922e570b8ac6a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9f3922e570b8ac6a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9f3922e570b8ac6a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9f3922e570b8ac6a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9f3922e570b8ac6a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9f3922e570b8ac6a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9f3922e570b8ac6a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9f3922e570b8ac6a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9f3922e570b8ac6a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9f3922e570b8ac6a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9f3922e570b8ac6a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9f3922e570b8ac6a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9f3922e570b8ac6a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9f3922e570b8ac6a)]
    fn rust_9f3922e570b8ac6a(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9f3922e570b8ac6a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9f3922e570b8ac6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9F3922E570B8AC6A,
        GROUP_NAME,
        "count_rust_blueoak_9f3922e570b8ac6a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9f3922e570b8ac6a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9f3922e570b8ac6a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9f3922e570b8ac6a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9f3922e570b8ac6a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9f3922e570b8ac6a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9f3922e570b8ac6a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9f3922e570b8ac6a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9f3922e570b8ac6a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9f3922e570b8ac6a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9f3922e570b8ac6a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9f3922e570b8ac6a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9f3922e570b8ac6a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9f3922e570b8ac6a)]
    fn reference_9f3922e570b8ac6a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9f3922e570b8ac6a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a00a62a942b20165(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A00A62A942B20165, GROUP_NAME, "count_rust_float_a00a62a942b20165")]
    #[bench::empty(args = (0usize), setup = setup_rust_a00a62a942b20165)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a00a62a942b20165)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a00a62a942b20165)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a00a62a942b20165)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a00a62a942b20165)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a00a62a942b20165)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a00a62a942b20165)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a00a62a942b20165)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a00a62a942b20165)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a00a62a942b20165)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a00a62a942b20165)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a00a62a942b20165)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a00a62a942b20165)]
    fn rust_a00a62a942b20165(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a00a62a942b20165"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a00a62a942b20165(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A00A62A942B20165,
        GROUP_NAME,
        "count_rust_float_a00a62a942b20165"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a00a62a942b20165)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a00a62a942b20165)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a00a62a942b20165)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a00a62a942b20165)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a00a62a942b20165)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a00a62a942b20165)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a00a62a942b20165)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a00a62a942b20165)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a00a62a942b20165)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a00a62a942b20165)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a00a62a942b20165)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a00a62a942b20165)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a00a62a942b20165)]
    fn reference_a00a62a942b20165(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a00a62a942b20165"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a0bff0214cee4c65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A0BFF0214CEE4C65,
        GROUP_NAME,
        "count_rust_base64_a0bff0214cee4c65"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a0bff0214cee4c65)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a0bff0214cee4c65)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a0bff0214cee4c65)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a0bff0214cee4c65)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a0bff0214cee4c65)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a0bff0214cee4c65)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a0bff0214cee4c65)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a0bff0214cee4c65)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a0bff0214cee4c65)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a0bff0214cee4c65)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a0bff0214cee4c65)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a0bff0214cee4c65)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a0bff0214cee4c65)]
    fn rust_a0bff0214cee4c65(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a0bff0214cee4c65"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a0bff0214cee4c65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A0BFF0214CEE4C65,
        GROUP_NAME,
        "count_rust_base64_a0bff0214cee4c65"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a0bff0214cee4c65)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a0bff0214cee4c65)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a0bff0214cee4c65)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a0bff0214cee4c65)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a0bff0214cee4c65)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a0bff0214cee4c65)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a0bff0214cee4c65)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a0bff0214cee4c65)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a0bff0214cee4c65)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a0bff0214cee4c65)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a0bff0214cee4c65)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a0bff0214cee4c65)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a0bff0214cee4c65)]
    fn reference_a0bff0214cee4c65(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a0bff0214cee4c65"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a12932658617095f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A12932658617095F,
        GROUP_NAME,
        "count_rust_resource_a12932658617095f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a12932658617095f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a12932658617095f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a12932658617095f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a12932658617095f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a12932658617095f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a12932658617095f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a12932658617095f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a12932658617095f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a12932658617095f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a12932658617095f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a12932658617095f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a12932658617095f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a12932658617095f)]
    fn rust_a12932658617095f(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a12932658617095f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a12932658617095f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A12932658617095F,
        GROUP_NAME,
        "count_rust_resource_a12932658617095f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a12932658617095f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a12932658617095f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a12932658617095f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a12932658617095f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a12932658617095f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a12932658617095f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a12932658617095f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a12932658617095f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a12932658617095f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a12932658617095f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a12932658617095f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a12932658617095f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a12932658617095f)]
    fn reference_a12932658617095f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a12932658617095f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a2ba733c610e7f5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A2BA733C610E7F5D,
        GROUP_NAME,
        "count_rust_pattern_a2ba733c610e7f5d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a2ba733c610e7f5d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a2ba733c610e7f5d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a2ba733c610e7f5d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a2ba733c610e7f5d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a2ba733c610e7f5d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a2ba733c610e7f5d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a2ba733c610e7f5d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a2ba733c610e7f5d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a2ba733c610e7f5d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a2ba733c610e7f5d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a2ba733c610e7f5d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a2ba733c610e7f5d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a2ba733c610e7f5d)]
    fn rust_a2ba733c610e7f5d(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a2ba733c610e7f5d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a2ba733c610e7f5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A2BA733C610E7F5D,
        GROUP_NAME,
        "count_rust_pattern_a2ba733c610e7f5d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a2ba733c610e7f5d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a2ba733c610e7f5d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a2ba733c610e7f5d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a2ba733c610e7f5d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a2ba733c610e7f5d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a2ba733c610e7f5d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a2ba733c610e7f5d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a2ba733c610e7f5d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a2ba733c610e7f5d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a2ba733c610e7f5d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a2ba733c610e7f5d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a2ba733c610e7f5d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a2ba733c610e7f5d)]
    fn reference_a2ba733c610e7f5d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a2ba733c610e7f5d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a2ff72452469efef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A2FF72452469EFEF,
        GROUP_NAME,
        "count_rust_jest_jasmine2_a2ff72452469efef"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a2ff72452469efef)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a2ff72452469efef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a2ff72452469efef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a2ff72452469efef)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a2ff72452469efef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a2ff72452469efef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a2ff72452469efef)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a2ff72452469efef)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a2ff72452469efef)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a2ff72452469efef)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a2ff72452469efef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a2ff72452469efef)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a2ff72452469efef)]
    fn rust_a2ff72452469efef(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a2ff72452469efef"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a2ff72452469efef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A2FF72452469EFEF,
        GROUP_NAME,
        "count_rust_jest_jasmine2_a2ff72452469efef"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a2ff72452469efef)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a2ff72452469efef)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a2ff72452469efef)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a2ff72452469efef)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a2ff72452469efef)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a2ff72452469efef)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a2ff72452469efef)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a2ff72452469efef)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a2ff72452469efef)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a2ff72452469efef)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a2ff72452469efef)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a2ff72452469efef)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a2ff72452469efef)]
    fn reference_a2ff72452469efef(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a2ff72452469efef"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a37c473d83f6e347(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A37C473D83F6E347, GROUP_NAME, "count_rust_t_n_a37c473d83f6e347")]
    #[bench::empty(args = (0usize), setup = setup_rust_a37c473d83f6e347)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a37c473d83f6e347)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a37c473d83f6e347)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a37c473d83f6e347)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a37c473d83f6e347)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a37c473d83f6e347)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a37c473d83f6e347)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a37c473d83f6e347)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a37c473d83f6e347)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a37c473d83f6e347)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a37c473d83f6e347)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a37c473d83f6e347)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a37c473d83f6e347)]
    fn rust_a37c473d83f6e347(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a37c473d83f6e347"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a37c473d83f6e347(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A37C473D83F6E347,
        GROUP_NAME,
        "count_rust_t_n_a37c473d83f6e347"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a37c473d83f6e347)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a37c473d83f6e347)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a37c473d83f6e347)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a37c473d83f6e347)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a37c473d83f6e347)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a37c473d83f6e347)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a37c473d83f6e347)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a37c473d83f6e347)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a37c473d83f6e347)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a37c473d83f6e347)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a37c473d83f6e347)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a37c473d83f6e347)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a37c473d83f6e347)]
    fn reference_a37c473d83f6e347(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a37c473d83f6e347"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a602e3fd3f2d98fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A602E3FD3F2D98FD,
        GROUP_NAME,
        "count_rust_animation_a602e3fd3f2d98fd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a602e3fd3f2d98fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a602e3fd3f2d98fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a602e3fd3f2d98fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a602e3fd3f2d98fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a602e3fd3f2d98fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a602e3fd3f2d98fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a602e3fd3f2d98fd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a602e3fd3f2d98fd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a602e3fd3f2d98fd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a602e3fd3f2d98fd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a602e3fd3f2d98fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a602e3fd3f2d98fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a602e3fd3f2d98fd)]
    fn rust_a602e3fd3f2d98fd(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a602e3fd3f2d98fd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a602e3fd3f2d98fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A602E3FD3F2D98FD,
        GROUP_NAME,
        "count_rust_animation_a602e3fd3f2d98fd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a602e3fd3f2d98fd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a602e3fd3f2d98fd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a602e3fd3f2d98fd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a602e3fd3f2d98fd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a602e3fd3f2d98fd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a602e3fd3f2d98fd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a602e3fd3f2d98fd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a602e3fd3f2d98fd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a602e3fd3f2d98fd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a602e3fd3f2d98fd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a602e3fd3f2d98fd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a602e3fd3f2d98fd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a602e3fd3f2d98fd)]
    fn reference_a602e3fd3f2d98fd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a602e3fd3f2d98fd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a792c31a02b3b9c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A792C31A02B3B9C3,
        GROUP_NAME,
        "count_rust_pattern_a792c31a02b3b9c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a792c31a02b3b9c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a792c31a02b3b9c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a792c31a02b3b9c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a792c31a02b3b9c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a792c31a02b3b9c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a792c31a02b3b9c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a792c31a02b3b9c3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a792c31a02b3b9c3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a792c31a02b3b9c3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a792c31a02b3b9c3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a792c31a02b3b9c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a792c31a02b3b9c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a792c31a02b3b9c3)]
    fn rust_a792c31a02b3b9c3(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a792c31a02b3b9c3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a792c31a02b3b9c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A792C31A02B3B9C3,
        GROUP_NAME,
        "count_rust_pattern_a792c31a02b3b9c3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a792c31a02b3b9c3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a792c31a02b3b9c3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a792c31a02b3b9c3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a792c31a02b3b9c3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a792c31a02b3b9c3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a792c31a02b3b9c3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a792c31a02b3b9c3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a792c31a02b3b9c3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a792c31a02b3b9c3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a792c31a02b3b9c3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a792c31a02b3b9c3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a792c31a02b3b9c3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a792c31a02b3b9c3)]
    fn reference_a792c31a02b3b9c3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a792c31a02b3b9c3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a8a0eee283e75ce0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A8A0EEE283E75CE0,
        GROUP_NAME,
        "count_rust_num_spot_light_shadows_a8a0eee283e75ce0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a8a0eee283e75ce0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a8a0eee283e75ce0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a8a0eee283e75ce0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a8a0eee283e75ce0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a8a0eee283e75ce0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a8a0eee283e75ce0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a8a0eee283e75ce0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a8a0eee283e75ce0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a8a0eee283e75ce0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a8a0eee283e75ce0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a8a0eee283e75ce0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a8a0eee283e75ce0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a8a0eee283e75ce0)]
    fn rust_a8a0eee283e75ce0(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a8a0eee283e75ce0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a8a0eee283e75ce0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A8A0EEE283E75CE0,
        GROUP_NAME,
        "count_rust_num_spot_light_shadows_a8a0eee283e75ce0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a8a0eee283e75ce0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a8a0eee283e75ce0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a8a0eee283e75ce0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a8a0eee283e75ce0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a8a0eee283e75ce0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a8a0eee283e75ce0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a8a0eee283e75ce0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a8a0eee283e75ce0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a8a0eee283e75ce0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a8a0eee283e75ce0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a8a0eee283e75ce0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a8a0eee283e75ce0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a8a0eee283e75ce0)]
    fn reference_a8a0eee283e75ce0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a8a0eee283e75ce0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a96277b54e716590(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A96277B54E716590, GROUP_NAME, "count_rust_lgpl_a96277b54e716590")]
    #[bench::empty(args = (0usize), setup = setup_rust_a96277b54e716590)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a96277b54e716590)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a96277b54e716590)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a96277b54e716590)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a96277b54e716590)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a96277b54e716590)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a96277b54e716590)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a96277b54e716590)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a96277b54e716590)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a96277b54e716590)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a96277b54e716590)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a96277b54e716590)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a96277b54e716590)]
    fn rust_a96277b54e716590(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a96277b54e716590"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a96277b54e716590(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A96277B54E716590,
        GROUP_NAME,
        "count_rust_lgpl_a96277b54e716590"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a96277b54e716590)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a96277b54e716590)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a96277b54e716590)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a96277b54e716590)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a96277b54e716590)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a96277b54e716590)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a96277b54e716590)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a96277b54e716590)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a96277b54e716590)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a96277b54e716590)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a96277b54e716590)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a96277b54e716590)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a96277b54e716590)]
    fn reference_a96277b54e716590(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a96277b54e716590"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a9ae4bebdf5611d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A9AE4BEBDF5611D4,
        GROUP_NAME,
        "count_rust_pierce_frames_a9ae4bebdf5611d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a9ae4bebdf5611d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a9ae4bebdf5611d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a9ae4bebdf5611d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a9ae4bebdf5611d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a9ae4bebdf5611d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a9ae4bebdf5611d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a9ae4bebdf5611d4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a9ae4bebdf5611d4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a9ae4bebdf5611d4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a9ae4bebdf5611d4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a9ae4bebdf5611d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a9ae4bebdf5611d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a9ae4bebdf5611d4)]
    fn rust_a9ae4bebdf5611d4(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a9ae4bebdf5611d4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a9ae4bebdf5611d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A9AE4BEBDF5611D4,
        GROUP_NAME,
        "count_rust_pierce_frames_a9ae4bebdf5611d4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a9ae4bebdf5611d4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a9ae4bebdf5611d4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a9ae4bebdf5611d4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a9ae4bebdf5611d4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a9ae4bebdf5611d4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a9ae4bebdf5611d4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a9ae4bebdf5611d4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a9ae4bebdf5611d4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a9ae4bebdf5611d4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a9ae4bebdf5611d4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a9ae4bebdf5611d4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a9ae4bebdf5611d4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a9ae4bebdf5611d4)]
    fn reference_a9ae4bebdf5611d4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a9ae4bebdf5611d4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a9cb2f8674a16c59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A9CB2F8674A16C59,
        GROUP_NAME,
        "count_rust_indent_a9cb2f8674a16c59"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a9cb2f8674a16c59)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a9cb2f8674a16c59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a9cb2f8674a16c59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a9cb2f8674a16c59)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a9cb2f8674a16c59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a9cb2f8674a16c59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a9cb2f8674a16c59)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a9cb2f8674a16c59)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a9cb2f8674a16c59)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a9cb2f8674a16c59)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a9cb2f8674a16c59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a9cb2f8674a16c59)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a9cb2f8674a16c59)]
    fn rust_a9cb2f8674a16c59(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a9cb2f8674a16c59"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a9cb2f8674a16c59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A9CB2F8674A16C59,
        GROUP_NAME,
        "count_rust_indent_a9cb2f8674a16c59"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a9cb2f8674a16c59)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a9cb2f8674a16c59)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a9cb2f8674a16c59)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a9cb2f8674a16c59)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a9cb2f8674a16c59)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a9cb2f8674a16c59)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a9cb2f8674a16c59)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a9cb2f8674a16c59)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a9cb2f8674a16c59)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a9cb2f8674a16c59)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a9cb2f8674a16c59)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a9cb2f8674a16c59)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a9cb2f8674a16c59)]
    fn reference_a9cb2f8674a16c59(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a9cb2f8674a16c59"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aa32840c9ea3beb8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AA32840C9EA3BEB8, GROUP_NAME, "count_rust_1_4_aa32840c9ea3beb8")]
    #[bench::empty(args = (0usize), setup = setup_rust_aa32840c9ea3beb8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aa32840c9ea3beb8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aa32840c9ea3beb8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aa32840c9ea3beb8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aa32840c9ea3beb8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aa32840c9ea3beb8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aa32840c9ea3beb8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aa32840c9ea3beb8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aa32840c9ea3beb8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aa32840c9ea3beb8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aa32840c9ea3beb8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aa32840c9ea3beb8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aa32840c9ea3beb8)]
    fn rust_aa32840c9ea3beb8(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aa32840c9ea3beb8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aa32840c9ea3beb8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AA32840C9EA3BEB8,
        GROUP_NAME,
        "count_rust_1_4_aa32840c9ea3beb8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aa32840c9ea3beb8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aa32840c9ea3beb8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aa32840c9ea3beb8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aa32840c9ea3beb8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aa32840c9ea3beb8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aa32840c9ea3beb8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aa32840c9ea3beb8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aa32840c9ea3beb8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aa32840c9ea3beb8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aa32840c9ea3beb8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aa32840c9ea3beb8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aa32840c9ea3beb8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aa32840c9ea3beb8)]
    fn reference_aa32840c9ea3beb8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aa32840c9ea3beb8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aabad16e7bf0cc2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AABAD16E7BF0CC2D,
        GROUP_NAME,
        "count_rust_get_by_alt_text_aabad16e7bf0cc2d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aabad16e7bf0cc2d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aabad16e7bf0cc2d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aabad16e7bf0cc2d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aabad16e7bf0cc2d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aabad16e7bf0cc2d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aabad16e7bf0cc2d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aabad16e7bf0cc2d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aabad16e7bf0cc2d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aabad16e7bf0cc2d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aabad16e7bf0cc2d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aabad16e7bf0cc2d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aabad16e7bf0cc2d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aabad16e7bf0cc2d)]
    fn rust_aabad16e7bf0cc2d(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aabad16e7bf0cc2d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aabad16e7bf0cc2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AABAD16E7BF0CC2D,
        GROUP_NAME,
        "count_rust_get_by_alt_text_aabad16e7bf0cc2d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aabad16e7bf0cc2d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aabad16e7bf0cc2d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aabad16e7bf0cc2d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aabad16e7bf0cc2d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aabad16e7bf0cc2d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aabad16e7bf0cc2d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aabad16e7bf0cc2d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aabad16e7bf0cc2d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aabad16e7bf0cc2d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aabad16e7bf0cc2d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aabad16e7bf0cc2d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aabad16e7bf0cc2d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aabad16e7bf0cc2d)]
    fn reference_aabad16e7bf0cc2d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aabad16e7bf0cc2d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_adc0f83c67f8a384(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_ADC0F83C67F8A384, GROUP_NAME, "count_rust_js_adc0f83c67f8a384")]
    #[bench::empty(args = (0usize), setup = setup_rust_adc0f83c67f8a384)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_adc0f83c67f8a384)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_adc0f83c67f8a384)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_adc0f83c67f8a384)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_adc0f83c67f8a384)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_adc0f83c67f8a384)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_adc0f83c67f8a384)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_adc0f83c67f8a384)]
    #[bench::space_run(args = (8usize), setup = setup_rust_adc0f83c67f8a384)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_adc0f83c67f8a384)]
    #[bench::alternating(args = (10usize), setup = setup_rust_adc0f83c67f8a384)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_adc0f83c67f8a384)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_adc0f83c67f8a384)]
    fn rust_adc0f83c67f8a384(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_adc0f83c67f8a384"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_adc0f83c67f8a384(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ADC0F83C67F8A384,
        GROUP_NAME,
        "count_rust_js_adc0f83c67f8a384"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_adc0f83c67f8a384)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_adc0f83c67f8a384)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_adc0f83c67f8a384)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_adc0f83c67f8a384)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_adc0f83c67f8a384)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_adc0f83c67f8a384)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_adc0f83c67f8a384)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_adc0f83c67f8a384)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_adc0f83c67f8a384)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_adc0f83c67f8a384)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_adc0f83c67f8a384)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_adc0f83c67f8a384)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_adc0f83c67f8a384)]
    fn reference_adc0f83c67f8a384(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_adc0f83c67f8a384"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aefa841af0e56f1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AEFA841AF0E56F1C,
        GROUP_NAME,
        "count_rust_pattern_aefa841af0e56f1c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aefa841af0e56f1c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aefa841af0e56f1c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aefa841af0e56f1c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aefa841af0e56f1c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aefa841af0e56f1c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aefa841af0e56f1c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aefa841af0e56f1c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aefa841af0e56f1c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aefa841af0e56f1c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aefa841af0e56f1c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aefa841af0e56f1c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aefa841af0e56f1c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aefa841af0e56f1c)]
    fn rust_aefa841af0e56f1c(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aefa841af0e56f1c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aefa841af0e56f1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AEFA841AF0E56F1C,
        GROUP_NAME,
        "count_rust_pattern_aefa841af0e56f1c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aefa841af0e56f1c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aefa841af0e56f1c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aefa841af0e56f1c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aefa841af0e56f1c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aefa841af0e56f1c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aefa841af0e56f1c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aefa841af0e56f1c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aefa841af0e56f1c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aefa841af0e56f1c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aefa841af0e56f1c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aefa841af0e56f1c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aefa841af0e56f1c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aefa841af0e56f1c)]
    fn reference_aefa841af0e56f1c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aefa841af0e56f1c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b168148c4585ad52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B168148C4585AD52,
        GROUP_NAME,
        "count_rust_partial_b168148c4585ad52"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b168148c4585ad52)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b168148c4585ad52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b168148c4585ad52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b168148c4585ad52)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b168148c4585ad52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b168148c4585ad52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b168148c4585ad52)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b168148c4585ad52)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b168148c4585ad52)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b168148c4585ad52)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b168148c4585ad52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b168148c4585ad52)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b168148c4585ad52)]
    fn rust_b168148c4585ad52(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b168148c4585ad52"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b168148c4585ad52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B168148C4585AD52,
        GROUP_NAME,
        "count_rust_partial_b168148c4585ad52"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b168148c4585ad52)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b168148c4585ad52)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b168148c4585ad52)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b168148c4585ad52)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b168148c4585ad52)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b168148c4585ad52)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b168148c4585ad52)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b168148c4585ad52)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b168148c4585ad52)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b168148c4585ad52)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b168148c4585ad52)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b168148c4585ad52)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b168148c4585ad52)]
    fn reference_b168148c4585ad52(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b168148c4585ad52"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b17ed61a08ad947f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B17ED61A08AD947F,
        GROUP_NAME,
        "count_rust_pattern_b17ed61a08ad947f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b17ed61a08ad947f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b17ed61a08ad947f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b17ed61a08ad947f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b17ed61a08ad947f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b17ed61a08ad947f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b17ed61a08ad947f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b17ed61a08ad947f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b17ed61a08ad947f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b17ed61a08ad947f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b17ed61a08ad947f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b17ed61a08ad947f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b17ed61a08ad947f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b17ed61a08ad947f)]
    fn rust_b17ed61a08ad947f(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b17ed61a08ad947f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b17ed61a08ad947f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B17ED61A08AD947F,
        GROUP_NAME,
        "count_rust_pattern_b17ed61a08ad947f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b17ed61a08ad947f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b17ed61a08ad947f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b17ed61a08ad947f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b17ed61a08ad947f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b17ed61a08ad947f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b17ed61a08ad947f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b17ed61a08ad947f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b17ed61a08ad947f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b17ed61a08ad947f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b17ed61a08ad947f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b17ed61a08ad947f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b17ed61a08ad947f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b17ed61a08ad947f)]
    fn reference_b17ed61a08ad947f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b17ed61a08ad947f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b17ed81a08ad97e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B17ED81A08AD97E5,
        GROUP_NAME,
        "count_rust_pattern_b17ed81a08ad97e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b17ed81a08ad97e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b17ed81a08ad97e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b17ed81a08ad97e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b17ed81a08ad97e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b17ed81a08ad97e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b17ed81a08ad97e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b17ed81a08ad97e5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b17ed81a08ad97e5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b17ed81a08ad97e5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b17ed81a08ad97e5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b17ed81a08ad97e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b17ed81a08ad97e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b17ed81a08ad97e5)]
    fn rust_b17ed81a08ad97e5(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b17ed81a08ad97e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b17ed81a08ad97e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B17ED81A08AD97E5,
        GROUP_NAME,
        "count_rust_pattern_b17ed81a08ad97e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b17ed81a08ad97e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b17ed81a08ad97e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b17ed81a08ad97e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b17ed81a08ad97e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b17ed81a08ad97e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b17ed81a08ad97e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b17ed81a08ad97e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b17ed81a08ad97e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b17ed81a08ad97e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b17ed81a08ad97e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b17ed81a08ad97e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b17ed81a08ad97e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b17ed81a08ad97e5)]
    fn reference_b17ed81a08ad97e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b17ed81a08ad97e5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b17f161a08ae013f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B17F161A08AE013F,
        GROUP_NAME,
        "count_rust_pattern_b17f161a08ae013f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b17f161a08ae013f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b17f161a08ae013f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b17f161a08ae013f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b17f161a08ae013f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b17f161a08ae013f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b17f161a08ae013f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b17f161a08ae013f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b17f161a08ae013f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b17f161a08ae013f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b17f161a08ae013f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b17f161a08ae013f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b17f161a08ae013f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b17f161a08ae013f)]
    fn rust_b17f161a08ae013f(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b17f161a08ae013f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b17f161a08ae013f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B17F161A08AE013F,
        GROUP_NAME,
        "count_rust_pattern_b17f161a08ae013f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b17f161a08ae013f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b17f161a08ae013f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b17f161a08ae013f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b17f161a08ae013f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b17f161a08ae013f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b17f161a08ae013f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b17f161a08ae013f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b17f161a08ae013f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b17f161a08ae013f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b17f161a08ae013f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b17f161a08ae013f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b17f161a08ae013f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b17f161a08ae013f)]
    fn reference_b17f161a08ae013f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b17f161a08ae013f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b17f1c1a08ae0b71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B17F1C1A08AE0B71, GROUP_NAME, "count_rust_n_b17f1c1a08ae0b71")]
    #[bench::empty(args = (0usize), setup = setup_rust_b17f1c1a08ae0b71)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b17f1c1a08ae0b71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b17f1c1a08ae0b71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b17f1c1a08ae0b71)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b17f1c1a08ae0b71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b17f1c1a08ae0b71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b17f1c1a08ae0b71)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b17f1c1a08ae0b71)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b17f1c1a08ae0b71)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b17f1c1a08ae0b71)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b17f1c1a08ae0b71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b17f1c1a08ae0b71)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b17f1c1a08ae0b71)]
    fn rust_b17f1c1a08ae0b71(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b17f1c1a08ae0b71"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b17f1c1a08ae0b71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B17F1C1A08AE0B71,
        GROUP_NAME,
        "count_rust_n_b17f1c1a08ae0b71"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b17f1c1a08ae0b71)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b17f1c1a08ae0b71)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b17f1c1a08ae0b71)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b17f1c1a08ae0b71)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b17f1c1a08ae0b71)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b17f1c1a08ae0b71)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b17f1c1a08ae0b71)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b17f1c1a08ae0b71)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b17f1c1a08ae0b71)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b17f1c1a08ae0b71)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b17f1c1a08ae0b71)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b17f1c1a08ae0b71)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b17f1c1a08ae0b71)]
    fn reference_b17f1c1a08ae0b71(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b17f1c1a08ae0b71"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b17f281a08ae1fd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B17F281A08AE1FD5, GROUP_NAME, "count_rust_r_b17f281a08ae1fd5")]
    #[bench::empty(args = (0usize), setup = setup_rust_b17f281a08ae1fd5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b17f281a08ae1fd5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b17f281a08ae1fd5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b17f281a08ae1fd5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b17f281a08ae1fd5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b17f281a08ae1fd5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b17f281a08ae1fd5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b17f281a08ae1fd5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b17f281a08ae1fd5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b17f281a08ae1fd5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b17f281a08ae1fd5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b17f281a08ae1fd5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b17f281a08ae1fd5)]
    fn rust_b17f281a08ae1fd5(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b17f281a08ae1fd5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b17f281a08ae1fd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B17F281A08AE1FD5,
        GROUP_NAME,
        "count_rust_r_b17f281a08ae1fd5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b17f281a08ae1fd5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b17f281a08ae1fd5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b17f281a08ae1fd5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b17f281a08ae1fd5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b17f281a08ae1fd5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b17f281a08ae1fd5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b17f281a08ae1fd5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b17f281a08ae1fd5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b17f281a08ae1fd5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b17f281a08ae1fd5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b17f281a08ae1fd5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b17f281a08ae1fd5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b17f281a08ae1fd5)]
    fn reference_b17f281a08ae1fd5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b17f281a08ae1fd5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b51bc807f68eff1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B51BC807F68EFF1D,
        GROUP_NAME,
        "count_rust_loaders_resource_b51bc807f68eff1d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b51bc807f68eff1d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b51bc807f68eff1d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b51bc807f68eff1d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b51bc807f68eff1d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b51bc807f68eff1d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b51bc807f68eff1d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b51bc807f68eff1d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b51bc807f68eff1d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b51bc807f68eff1d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b51bc807f68eff1d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b51bc807f68eff1d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b51bc807f68eff1d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b51bc807f68eff1d)]
    fn rust_b51bc807f68eff1d(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b51bc807f68eff1d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b51bc807f68eff1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B51BC807F68EFF1D,
        GROUP_NAME,
        "count_rust_loaders_resource_b51bc807f68eff1d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b51bc807f68eff1d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b51bc807f68eff1d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b51bc807f68eff1d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b51bc807f68eff1d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b51bc807f68eff1d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b51bc807f68eff1d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b51bc807f68eff1d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b51bc807f68eff1d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b51bc807f68eff1d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b51bc807f68eff1d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b51bc807f68eff1d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b51bc807f68eff1d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b51bc807f68eff1d)]
    fn reference_b51bc807f68eff1d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b51bc807f68eff1d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b5b8cd4edab2a9de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B5B8CD4EDAB2A9DE, GROUP_NAME, "count_rust_new_b5b8cd4edab2a9de")]
    #[bench::empty(args = (0usize), setup = setup_rust_b5b8cd4edab2a9de)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b5b8cd4edab2a9de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b5b8cd4edab2a9de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b5b8cd4edab2a9de)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b5b8cd4edab2a9de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b5b8cd4edab2a9de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b5b8cd4edab2a9de)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b5b8cd4edab2a9de)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b5b8cd4edab2a9de)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b5b8cd4edab2a9de)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b5b8cd4edab2a9de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b5b8cd4edab2a9de)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b5b8cd4edab2a9de)]
    fn rust_b5b8cd4edab2a9de(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b5b8cd4edab2a9de"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b5b8cd4edab2a9de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B5B8CD4EDAB2A9DE,
        GROUP_NAME,
        "count_rust_new_b5b8cd4edab2a9de"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b5b8cd4edab2a9de)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b5b8cd4edab2a9de)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b5b8cd4edab2a9de)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b5b8cd4edab2a9de)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b5b8cd4edab2a9de)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b5b8cd4edab2a9de)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b5b8cd4edab2a9de)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b5b8cd4edab2a9de)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b5b8cd4edab2a9de)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b5b8cd4edab2a9de)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b5b8cd4edab2a9de)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b5b8cd4edab2a9de)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b5b8cd4edab2a9de)]
    fn reference_b5b8cd4edab2a9de(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b5b8cd4edab2a9de"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b5f851e10a67115b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B5F851E10A67115B,
        GROUP_NAME,
        "count_rust_num_point_light_shadows_b5f851e10a67115b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b5f851e10a67115b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b5f851e10a67115b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b5f851e10a67115b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b5f851e10a67115b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b5f851e10a67115b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b5f851e10a67115b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b5f851e10a67115b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b5f851e10a67115b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b5f851e10a67115b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b5f851e10a67115b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b5f851e10a67115b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b5f851e10a67115b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b5f851e10a67115b)]
    fn rust_b5f851e10a67115b(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b5f851e10a67115b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b5f851e10a67115b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B5F851E10A67115B,
        GROUP_NAME,
        "count_rust_num_point_light_shadows_b5f851e10a67115b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b5f851e10a67115b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b5f851e10a67115b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b5f851e10a67115b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b5f851e10a67115b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b5f851e10a67115b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b5f851e10a67115b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b5f851e10a67115b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b5f851e10a67115b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b5f851e10a67115b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b5f851e10a67115b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b5f851e10a67115b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b5f851e10a67115b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b5f851e10a67115b)]
    fn reference_b5f851e10a67115b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b5f851e10a67115b"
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
                criterion::BenchmarkId::new(RUST_9982A717B720D1D7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9982a717b720d1d7(regime);
                    bencher.iter(|| rust_9982a717b720d1d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9982A717B720D1D7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9982a717b720d1d7(regime);
                    bencher.iter(|| reference_9982a717b720d1d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_99D78417B768D65D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_99d78417b768d65d(regime);
                    bencher.iter(|| rust_99d78417b768d65d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_99D78417B768D65D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_99d78417b768d65d(regime);
                    bencher.iter(|| reference_99d78417b768d65d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9D29CF81D8FA265F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9d29cf81d8fa265f(regime);
                    bencher.iter(|| rust_9d29cf81d8fa265f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9D29CF81D8FA265F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9d29cf81d8fa265f(regime);
                    bencher.iter(|| reference_9d29cf81d8fa265f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9DA0E0A2B9619E58.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9da0e0a2b9619e58(regime);
                    bencher.iter(|| rust_9da0e0a2b9619e58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9DA0E0A2B9619E58.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9da0e0a2b9619e58(regime);
                    bencher.iter(|| reference_9da0e0a2b9619e58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9DB921408BF3D253.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9db921408bf3d253(regime);
                    bencher.iter(|| rust_9db921408bf3d253(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9DB921408BF3D253.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9db921408bf3d253(regime);
                    bencher.iter(|| reference_9db921408bf3d253(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9E2D1B29A040AF95.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9e2d1b29a040af95(regime);
                    bencher.iter(|| rust_9e2d1b29a040af95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9E2D1B29A040AF95.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9e2d1b29a040af95(regime);
                    bencher.iter(|| reference_9e2d1b29a040af95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9F3922E570B8AC6A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9f3922e570b8ac6a(regime);
                    bencher.iter(|| rust_9f3922e570b8ac6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9F3922E570B8AC6A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9f3922e570b8ac6a(regime);
                    bencher.iter(|| reference_9f3922e570b8ac6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A00A62A942B20165.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a00a62a942b20165(regime);
                    bencher.iter(|| rust_a00a62a942b20165(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A00A62A942B20165.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a00a62a942b20165(regime);
                    bencher.iter(|| reference_a00a62a942b20165(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A0BFF0214CEE4C65.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a0bff0214cee4c65(regime);
                    bencher.iter(|| rust_a0bff0214cee4c65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A0BFF0214CEE4C65.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a0bff0214cee4c65(regime);
                    bencher.iter(|| reference_a0bff0214cee4c65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A12932658617095F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a12932658617095f(regime);
                    bencher.iter(|| rust_a12932658617095f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A12932658617095F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a12932658617095f(regime);
                    bencher.iter(|| reference_a12932658617095f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A2BA733C610E7F5D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a2ba733c610e7f5d(regime);
                    bencher.iter(|| rust_a2ba733c610e7f5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A2BA733C610E7F5D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a2ba733c610e7f5d(regime);
                    bencher.iter(|| reference_a2ba733c610e7f5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A2FF72452469EFEF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a2ff72452469efef(regime);
                    bencher.iter(|| rust_a2ff72452469efef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A2FF72452469EFEF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a2ff72452469efef(regime);
                    bencher.iter(|| reference_a2ff72452469efef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A37C473D83F6E347.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a37c473d83f6e347(regime);
                    bencher.iter(|| rust_a37c473d83f6e347(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A37C473D83F6E347.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a37c473d83f6e347(regime);
                    bencher.iter(|| reference_a37c473d83f6e347(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A602E3FD3F2D98FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a602e3fd3f2d98fd(regime);
                    bencher.iter(|| rust_a602e3fd3f2d98fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A602E3FD3F2D98FD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a602e3fd3f2d98fd(regime);
                    bencher.iter(|| reference_a602e3fd3f2d98fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A792C31A02B3B9C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a792c31a02b3b9c3(regime);
                    bencher.iter(|| rust_a792c31a02b3b9c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A792C31A02B3B9C3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a792c31a02b3b9c3(regime);
                    bencher.iter(|| reference_a792c31a02b3b9c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A8A0EEE283E75CE0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a8a0eee283e75ce0(regime);
                    bencher.iter(|| rust_a8a0eee283e75ce0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A8A0EEE283E75CE0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a8a0eee283e75ce0(regime);
                    bencher.iter(|| reference_a8a0eee283e75ce0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A96277B54E716590.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a96277b54e716590(regime);
                    bencher.iter(|| rust_a96277b54e716590(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A96277B54E716590.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a96277b54e716590(regime);
                    bencher.iter(|| reference_a96277b54e716590(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A9AE4BEBDF5611D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a9ae4bebdf5611d4(regime);
                    bencher.iter(|| rust_a9ae4bebdf5611d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A9AE4BEBDF5611D4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a9ae4bebdf5611d4(regime);
                    bencher.iter(|| reference_a9ae4bebdf5611d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A9CB2F8674A16C59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a9cb2f8674a16c59(regime);
                    bencher.iter(|| rust_a9cb2f8674a16c59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A9CB2F8674A16C59.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a9cb2f8674a16c59(regime);
                    bencher.iter(|| reference_a9cb2f8674a16c59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AA32840C9EA3BEB8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aa32840c9ea3beb8(regime);
                    bencher.iter(|| rust_aa32840c9ea3beb8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AA32840C9EA3BEB8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aa32840c9ea3beb8(regime);
                    bencher.iter(|| reference_aa32840c9ea3beb8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AABAD16E7BF0CC2D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aabad16e7bf0cc2d(regime);
                    bencher.iter(|| rust_aabad16e7bf0cc2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AABAD16E7BF0CC2D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aabad16e7bf0cc2d(regime);
                    bencher.iter(|| reference_aabad16e7bf0cc2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ADC0F83C67F8A384.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_adc0f83c67f8a384(regime);
                    bencher.iter(|| rust_adc0f83c67f8a384(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ADC0F83C67F8A384.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_adc0f83c67f8a384(regime);
                    bencher.iter(|| reference_adc0f83c67f8a384(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AEFA841AF0E56F1C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aefa841af0e56f1c(regime);
                    bencher.iter(|| rust_aefa841af0e56f1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AEFA841AF0E56F1C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aefa841af0e56f1c(regime);
                    bencher.iter(|| reference_aefa841af0e56f1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B168148C4585AD52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b168148c4585ad52(regime);
                    bencher.iter(|| rust_b168148c4585ad52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B168148C4585AD52.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b168148c4585ad52(regime);
                    bencher.iter(|| reference_b168148c4585ad52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B17ED61A08AD947F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b17ed61a08ad947f(regime);
                    bencher.iter(|| rust_b17ed61a08ad947f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B17ED61A08AD947F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b17ed61a08ad947f(regime);
                    bencher.iter(|| reference_b17ed61a08ad947f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B17ED81A08AD97E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b17ed81a08ad97e5(regime);
                    bencher.iter(|| rust_b17ed81a08ad97e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B17ED81A08AD97E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b17ed81a08ad97e5(regime);
                    bencher.iter(|| reference_b17ed81a08ad97e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B17F161A08AE013F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b17f161a08ae013f(regime);
                    bencher.iter(|| rust_b17f161a08ae013f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B17F161A08AE013F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b17f161a08ae013f(regime);
                    bencher.iter(|| reference_b17f161a08ae013f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B17F1C1A08AE0B71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b17f1c1a08ae0b71(regime);
                    bencher.iter(|| rust_b17f1c1a08ae0b71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B17F1C1A08AE0B71.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b17f1c1a08ae0b71(regime);
                    bencher.iter(|| reference_b17f1c1a08ae0b71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B17F281A08AE1FD5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b17f281a08ae1fd5(regime);
                    bencher.iter(|| rust_b17f281a08ae1fd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B17F281A08AE1FD5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b17f281a08ae1fd5(regime);
                    bencher.iter(|| reference_b17f281a08ae1fd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B51BC807F68EFF1D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b51bc807f68eff1d(regime);
                    bencher.iter(|| rust_b51bc807f68eff1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B51BC807F68EFF1D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b51bc807f68eff1d(regime);
                    bencher.iter(|| reference_b51bc807f68eff1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B5B8CD4EDAB2A9DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b5b8cd4edab2a9de(regime);
                    bencher.iter(|| rust_b5b8cd4edab2a9de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B5B8CD4EDAB2A9DE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b5b8cd4edab2a9de(regime);
                    bencher.iter(|| reference_b5b8cd4edab2a9de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B5F851E10A67115B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b5f851e10a67115b(regime);
                    bencher.iter(|| rust_b5f851e10a67115b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B5F851E10A67115B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b5f851e10a67115b(regime);
                    bencher.iter(|| reference_b5f851e10a67115b(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_9982A717B720D1D7 , REFERENCE_9982A717B720D1D7 , RUST_99D78417B768D65D , REFERENCE_99D78417B768D65D , RUST_9D29CF81D8FA265F , REFERENCE_9D29CF81D8FA265F , RUST_9DA0E0A2B9619E58 , REFERENCE_9DA0E0A2B9619E58 , RUST_9DB921408BF3D253 , REFERENCE_9DB921408BF3D253 , RUST_9E2D1B29A040AF95 , REFERENCE_9E2D1B29A040AF95 , RUST_9F3922E570B8AC6A , REFERENCE_9F3922E570B8AC6A , RUST_A00A62A942B20165 , REFERENCE_A00A62A942B20165 , RUST_A0BFF0214CEE4C65 , REFERENCE_A0BFF0214CEE4C65 , RUST_A12932658617095F , REFERENCE_A12932658617095F , RUST_A2BA733C610E7F5D , REFERENCE_A2BA733C610E7F5D , RUST_A2FF72452469EFEF , REFERENCE_A2FF72452469EFEF , RUST_A37C473D83F6E347 , REFERENCE_A37C473D83F6E347 , RUST_A602E3FD3F2D98FD , REFERENCE_A602E3FD3F2D98FD , RUST_A792C31A02B3B9C3 , REFERENCE_A792C31A02B3B9C3 , RUST_A8A0EEE283E75CE0 , REFERENCE_A8A0EEE283E75CE0 , RUST_A96277B54E716590 , REFERENCE_A96277B54E716590 , RUST_A9AE4BEBDF5611D4 , REFERENCE_A9AE4BEBDF5611D4 , RUST_A9CB2F8674A16C59 , REFERENCE_A9CB2F8674A16C59 , RUST_AA32840C9EA3BEB8 , REFERENCE_AA32840C9EA3BEB8 , RUST_AABAD16E7BF0CC2D , REFERENCE_AABAD16E7BF0CC2D , RUST_ADC0F83C67F8A384 , REFERENCE_ADC0F83C67F8A384 , RUST_AEFA841AF0E56F1C , REFERENCE_AEFA841AF0E56F1C , RUST_B168148C4585AD52 , REFERENCE_B168148C4585AD52 , RUST_B17ED61A08AD947F , REFERENCE_B17ED61A08AD947F , RUST_B17ED81A08AD97E5 , REFERENCE_B17ED81A08AD97E5 , RUST_B17F161A08AE013F , REFERENCE_B17F161A08AE013F , RUST_B17F1C1A08AE0B71 , REFERENCE_B17F1C1A08AE0B71 , RUST_B17F281A08AE1FD5 , REFERENCE_B17F281A08AE1FD5 , RUST_B51BC807F68EFF1D , REFERENCE_B51BC807F68EFF1D , RUST_B5B8CD4EDAB2A9DE , REFERENCE_B5B8CD4EDAB2A9DE , RUST_B5F851E10A67115B , REFERENCE_B5F851E10A67115B] , } , } ,);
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
