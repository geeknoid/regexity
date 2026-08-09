//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_literal_ascii_002";
regexity::regex!(Native0, "NUM_HEMI_LIGHTS", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "NUM_HEMI_LIGHTS", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "bytes=", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "bytes=", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "\\\\\\*", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\\\\\*", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\\\\\)", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\\\\\)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\\\\\(", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\\\\\(", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\\\\\/", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\\\\\/", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\\\\\$", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\\\\\$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "NUM_SUN_LIGHT_SHADOWS", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "NUM_SUN_LIGHT_SHADOWS", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "NUM_SUN_LIGHTS", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "NUM_SUN_LIGHTS", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "prettier stable", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "prettier stable", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "NUM_SPOT_LIGHT_COORDS", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "NUM_SPOT_LIGHT_COORDS", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "Promise", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "Promise", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\[query\\]", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\[query\\]", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "<SPREAD>", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "<SPREAD>", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "vite\\/dist\\/client\\/client\\.mjs",
    dialect = JavaScript
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "vite\\/dist\\/client\\/client\\.mjs",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "regex=", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "regex=", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "\\$interceptModuleExecution\\$",
    dialect = JavaScript
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\$interceptModuleExecution\\$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "content_frame", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "content_frame", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "<alpha-value>", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "<alpha-value>", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, ",includehidden=", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, ",includehidden=", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\\\\\\\\\?", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\\\\\\\\\?", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\.module\\.", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\.module\\.", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\\\\\\\n", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\\\\\\\n", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "vec4", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "vec4", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "vec3", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "vec3", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "vec2", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "vec2", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "#light-dark", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "#light-dark", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "file:", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "file:", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "frame_locator", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "frame_locator", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "\\.and_\\(", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\.and_\\(", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "one-time pass", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "one-time pass", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "\\r\\n", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\r\\n", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 5007usize,
        id: "4550b49b30a2d22f",
        pattern: "NUM_HEMI_LIGHTS",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/renderers/webgl/WebGLProgram.js",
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
        index: 13129usize,
        id: "48c0922b6d1badbb",
        pattern: "bytes=",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/utils/httpServer.ts",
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
        index: 7526usize,
        id: "49a49b3cc04267c3",
        pattern: "\\\\\\*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/config/matcher/src/index.ts",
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
        index: 7525usize,
        id: "49a49c3cc0426976",
        pattern: "\\\\\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/doclint/documentation.js",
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
        index: 7524usize,
        id: "49a49d3cc0426b29",
        pattern: "\\\\\\(",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/doclint/documentation.js",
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
        index: 7528usize,
        id: "49a49e3cc0426cdc",
        pattern: "\\\\\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorGenerators.ts",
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
        index: 7523usize,
        id: "49a4a93cc0427f8d",
        pattern: "\\\\\\$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/DotenvPlugin.js",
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
        index: 5017usize,
        id: "4af3ef76f6724c8b",
        pattern: "NUM_SUN_LIGHT_SHADOWS",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/renderers/webgl/WebGLProgram.js",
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
        index: 5016usize,
        id: "4eef28910536902e",
        pattern: "NUM_SUN_LIGHTS",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/renderers/webgl/WebGLProgram.js",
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
        index: 13661usize,
        id: "502ee782dac01dbd",
        pattern: "prettier stable",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/scripts/utilities/changelog.js",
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
        index: 5012usize,
        id: "50c2b6dabe6717e2",
        pattern: "NUM_SPOT_LIGHT_COORDS",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/renderers/webgl/WebGLProgram.js",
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
        index: 5088usize,
        id: "52f7171195e80782",
        pattern: "Promise",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/doclint/dotnetXmlDocumentation.js",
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
        index: 7454usize,
        id: "576ee99aa957ae4f",
        pattern: "\\[query\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/ModuleFilenameHelpers.js",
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
        index: 4299usize,
        id: "5c90cbe0c3cf9a16",
        pattern: "<SPREAD>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro-prism/src/plugin.ts",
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
        index: 13895usize,
        id: "5dcbef8411f272a0",
        pattern: "vite\\/dist\\/client\\/client\\.mjs",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/vite-plugin-overlay/index.ts",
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
        index: 13693usize,
        id: "5e578723b9464fdf",
        pattern: "regex=",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 6337usize,
        id: "5ee41d266706f16d",
        pattern: "\\$interceptModuleExecution\\$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/hmr/HotModuleReplacementRuntimeModule.js",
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
        index: 13165usize,
        id: "5ef91046f500858c",
        pattern: "content_frame",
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
        index: 4366usize,
        id: "61c28f4287ae677d",
        pattern: "<alpha-value>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-upgrade/src/codemods/config/migrate-js-config.ts",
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
        index: 3283usize,
        id: "62b7b9b6eaf5c1c0",
        pattern: ",includehidden=",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 7532usize,
        id: "63cc00bae90d02ac",
        pattern: "\\\\\\\\\\?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/urlMatch.ts",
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
        index: 6752usize,
        id: "6545f2287b660c31",
        pattern: "\\.module\\.",
        engine: "ECMAScript RegExp",
        url: "https://github.com/parcel-bundler/parcel/blob/59484858a1a0bcbb71f74088956bb437a2db6505/packages/transformers/css/src/CSSTransformer.js",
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
        index: 7534usize,
        id: "6566753ab1161671",
        pattern: "\\\\\\\\n",
        engine: "ECMAScript RegExp",
        url: "https://github.com/socketio/socket.io/blob/ae7fb46e08c5ed964b4a1ea8b1703e816511598e/packages/engine.io/lib/transports/polling-jsonp.ts",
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
        index: 13884usize,
        id: "670b8f01024b95c3",
        pattern: "vec4",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/nodes/core/NodeUtils.js",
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
        index: 13883usize,
        id: "670b9401024b9e42",
        pattern: "vec3",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/nodes/core/NodeUtils.js",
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
        index: 13882usize,
        id: "670b9501024b9ff5",
        pattern: "vec2",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/nodes/core/NodeUtils.js",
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
        index: 337usize,
        id: "694540721f8967c9",
        pattern: "#light-dark",
        engine: "ECMAScript RegExp",
        url: "https://github.com/parcel-bundler/parcel/blob/59484858a1a0bcbb71f74088956bb437a2db6505/packages/utils/error-overlay/src/utils/generateAnsiHTML.js",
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
        index: 13272usize,
        id: "69f7c9801812487b",
        pattern: "file:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/arborist/lib/shrinkwrap.js",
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
        index: 13298usize,
        id: "6a268cd5572b223f",
        pattern: "frame_locator",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 6709usize,
        id: "6e1cb300bfc0bb09",
        pattern: "\\.and_\\(",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 13600usize,
        id: "6e4e5a6b78007ce0",
        pattern: "one-time pass",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/utils/auth.js",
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
        index: 8134usize,
        id: "6e58513d6588ce61",
        pattern: "\\r\\n",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/injected/src/roleUtils.ts",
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
    fn setup_rust_4550b49b30a2d22f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4550B49B30A2D22F,
        GROUP_NAME,
        "count_rust_num_hemi_lights_4550b49b30a2d22f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4550b49b30a2d22f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4550b49b30a2d22f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4550b49b30a2d22f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4550b49b30a2d22f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4550b49b30a2d22f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4550b49b30a2d22f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4550b49b30a2d22f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4550b49b30a2d22f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4550b49b30a2d22f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4550b49b30a2d22f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4550b49b30a2d22f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4550b49b30a2d22f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4550b49b30a2d22f)]
    fn rust_4550b49b30a2d22f(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4550b49b30a2d22f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4550b49b30a2d22f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4550B49B30A2D22F,
        GROUP_NAME,
        "count_rust_num_hemi_lights_4550b49b30a2d22f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4550b49b30a2d22f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4550b49b30a2d22f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4550b49b30a2d22f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4550b49b30a2d22f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4550b49b30a2d22f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4550b49b30a2d22f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4550b49b30a2d22f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4550b49b30a2d22f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4550b49b30a2d22f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4550b49b30a2d22f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4550b49b30a2d22f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4550b49b30a2d22f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4550b49b30a2d22f)]
    fn reference_4550b49b30a2d22f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4550b49b30a2d22f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_48c0922b6d1badbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_48C0922B6D1BADBB, GROUP_NAME, "count_rust_bytes_48c0922b6d1badbb")]
    #[bench::empty(args = (0usize), setup = setup_rust_48c0922b6d1badbb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_48c0922b6d1badbb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_48c0922b6d1badbb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_48c0922b6d1badbb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_48c0922b6d1badbb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_48c0922b6d1badbb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_48c0922b6d1badbb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_48c0922b6d1badbb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_48c0922b6d1badbb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_48c0922b6d1badbb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_48c0922b6d1badbb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_48c0922b6d1badbb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_48c0922b6d1badbb)]
    fn rust_48c0922b6d1badbb(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_48c0922b6d1badbb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_48c0922b6d1badbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_48C0922B6D1BADBB,
        GROUP_NAME,
        "count_rust_bytes_48c0922b6d1badbb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_48c0922b6d1badbb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_48c0922b6d1badbb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_48c0922b6d1badbb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_48c0922b6d1badbb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_48c0922b6d1badbb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_48c0922b6d1badbb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_48c0922b6d1badbb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_48c0922b6d1badbb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_48c0922b6d1badbb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_48c0922b6d1badbb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_48c0922b6d1badbb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_48c0922b6d1badbb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_48c0922b6d1badbb)]
    fn reference_48c0922b6d1badbb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_48c0922b6d1badbb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_49a49b3cc04267c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_49A49B3CC04267C3,
        GROUP_NAME,
        "count_rust_pattern_49a49b3cc04267c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_49a49b3cc04267c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_49a49b3cc04267c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_49a49b3cc04267c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_49a49b3cc04267c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_49a49b3cc04267c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_49a49b3cc04267c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_49a49b3cc04267c3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_49a49b3cc04267c3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_49a49b3cc04267c3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_49a49b3cc04267c3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_49a49b3cc04267c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_49a49b3cc04267c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_49a49b3cc04267c3)]
    fn rust_49a49b3cc04267c3(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_49a49b3cc04267c3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_49a49b3cc04267c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_49A49B3CC04267C3,
        GROUP_NAME,
        "count_rust_pattern_49a49b3cc04267c3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_49a49b3cc04267c3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_49a49b3cc04267c3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_49a49b3cc04267c3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_49a49b3cc04267c3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_49a49b3cc04267c3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_49a49b3cc04267c3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_49a49b3cc04267c3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_49a49b3cc04267c3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_49a49b3cc04267c3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_49a49b3cc04267c3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_49a49b3cc04267c3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_49a49b3cc04267c3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_49a49b3cc04267c3)]
    fn reference_49a49b3cc04267c3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_49a49b3cc04267c3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_49a49c3cc0426976(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_49A49C3CC0426976,
        GROUP_NAME,
        "count_rust_pattern_49a49c3cc0426976"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_49a49c3cc0426976)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_49a49c3cc0426976)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_49a49c3cc0426976)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_49a49c3cc0426976)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_49a49c3cc0426976)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_49a49c3cc0426976)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_49a49c3cc0426976)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_49a49c3cc0426976)]
    #[bench::space_run(args = (8usize), setup = setup_rust_49a49c3cc0426976)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_49a49c3cc0426976)]
    #[bench::alternating(args = (10usize), setup = setup_rust_49a49c3cc0426976)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_49a49c3cc0426976)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_49a49c3cc0426976)]
    fn rust_49a49c3cc0426976(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_49a49c3cc0426976"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_49a49c3cc0426976(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_49A49C3CC0426976,
        GROUP_NAME,
        "count_rust_pattern_49a49c3cc0426976"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_49a49c3cc0426976)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_49a49c3cc0426976)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_49a49c3cc0426976)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_49a49c3cc0426976)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_49a49c3cc0426976)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_49a49c3cc0426976)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_49a49c3cc0426976)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_49a49c3cc0426976)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_49a49c3cc0426976)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_49a49c3cc0426976)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_49a49c3cc0426976)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_49a49c3cc0426976)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_49a49c3cc0426976)]
    fn reference_49a49c3cc0426976(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_49a49c3cc0426976"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_49a49d3cc0426b29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_49A49D3CC0426B29,
        GROUP_NAME,
        "count_rust_pattern_49a49d3cc0426b29"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_49a49d3cc0426b29)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_49a49d3cc0426b29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_49a49d3cc0426b29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_49a49d3cc0426b29)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_49a49d3cc0426b29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_49a49d3cc0426b29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_49a49d3cc0426b29)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_49a49d3cc0426b29)]
    #[bench::space_run(args = (8usize), setup = setup_rust_49a49d3cc0426b29)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_49a49d3cc0426b29)]
    #[bench::alternating(args = (10usize), setup = setup_rust_49a49d3cc0426b29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_49a49d3cc0426b29)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_49a49d3cc0426b29)]
    fn rust_49a49d3cc0426b29(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_49a49d3cc0426b29"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_49a49d3cc0426b29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_49A49D3CC0426B29,
        GROUP_NAME,
        "count_rust_pattern_49a49d3cc0426b29"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_49a49d3cc0426b29)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_49a49d3cc0426b29)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_49a49d3cc0426b29)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_49a49d3cc0426b29)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_49a49d3cc0426b29)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_49a49d3cc0426b29)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_49a49d3cc0426b29)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_49a49d3cc0426b29)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_49a49d3cc0426b29)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_49a49d3cc0426b29)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_49a49d3cc0426b29)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_49a49d3cc0426b29)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_49a49d3cc0426b29)]
    fn reference_49a49d3cc0426b29(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_49a49d3cc0426b29"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_49a49e3cc0426cdc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_49A49E3CC0426CDC,
        GROUP_NAME,
        "count_rust_pattern_49a49e3cc0426cdc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_49a49e3cc0426cdc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_49a49e3cc0426cdc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_49a49e3cc0426cdc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_49a49e3cc0426cdc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_49a49e3cc0426cdc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_49a49e3cc0426cdc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_49a49e3cc0426cdc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_49a49e3cc0426cdc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_49a49e3cc0426cdc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_49a49e3cc0426cdc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_49a49e3cc0426cdc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_49a49e3cc0426cdc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_49a49e3cc0426cdc)]
    fn rust_49a49e3cc0426cdc(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_49a49e3cc0426cdc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_49a49e3cc0426cdc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_49A49E3CC0426CDC,
        GROUP_NAME,
        "count_rust_pattern_49a49e3cc0426cdc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_49a49e3cc0426cdc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_49a49e3cc0426cdc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_49a49e3cc0426cdc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_49a49e3cc0426cdc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_49a49e3cc0426cdc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_49a49e3cc0426cdc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_49a49e3cc0426cdc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_49a49e3cc0426cdc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_49a49e3cc0426cdc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_49a49e3cc0426cdc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_49a49e3cc0426cdc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_49a49e3cc0426cdc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_49a49e3cc0426cdc)]
    fn reference_49a49e3cc0426cdc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_49a49e3cc0426cdc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_49a4a93cc0427f8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_49A4A93CC0427F8D,
        GROUP_NAME,
        "count_rust_pattern_49a4a93cc0427f8d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_49a4a93cc0427f8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_49a4a93cc0427f8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_49a4a93cc0427f8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_49a4a93cc0427f8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_49a4a93cc0427f8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_49a4a93cc0427f8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_49a4a93cc0427f8d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_49a4a93cc0427f8d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_49a4a93cc0427f8d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_49a4a93cc0427f8d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_49a4a93cc0427f8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_49a4a93cc0427f8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_49a4a93cc0427f8d)]
    fn rust_49a4a93cc0427f8d(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_49a4a93cc0427f8d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_49a4a93cc0427f8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_49A4A93CC0427F8D,
        GROUP_NAME,
        "count_rust_pattern_49a4a93cc0427f8d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_49a4a93cc0427f8d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_49a4a93cc0427f8d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_49a4a93cc0427f8d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_49a4a93cc0427f8d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_49a4a93cc0427f8d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_49a4a93cc0427f8d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_49a4a93cc0427f8d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_49a4a93cc0427f8d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_49a4a93cc0427f8d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_49a4a93cc0427f8d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_49a4a93cc0427f8d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_49a4a93cc0427f8d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_49a4a93cc0427f8d)]
    fn reference_49a4a93cc0427f8d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_49a4a93cc0427f8d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4af3ef76f6724c8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4AF3EF76F6724C8B,
        GROUP_NAME,
        "count_rust_num_sun_light_shadows_4af3ef76f6724c8b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4af3ef76f6724c8b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4af3ef76f6724c8b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4af3ef76f6724c8b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4af3ef76f6724c8b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4af3ef76f6724c8b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4af3ef76f6724c8b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4af3ef76f6724c8b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4af3ef76f6724c8b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4af3ef76f6724c8b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4af3ef76f6724c8b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4af3ef76f6724c8b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4af3ef76f6724c8b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4af3ef76f6724c8b)]
    fn rust_4af3ef76f6724c8b(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4af3ef76f6724c8b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4af3ef76f6724c8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4AF3EF76F6724C8B,
        GROUP_NAME,
        "count_rust_num_sun_light_shadows_4af3ef76f6724c8b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4af3ef76f6724c8b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4af3ef76f6724c8b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4af3ef76f6724c8b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4af3ef76f6724c8b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4af3ef76f6724c8b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4af3ef76f6724c8b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4af3ef76f6724c8b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4af3ef76f6724c8b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4af3ef76f6724c8b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4af3ef76f6724c8b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4af3ef76f6724c8b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4af3ef76f6724c8b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4af3ef76f6724c8b)]
    fn reference_4af3ef76f6724c8b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4af3ef76f6724c8b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4eef28910536902e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4EEF28910536902E,
        GROUP_NAME,
        "count_rust_num_sun_lights_4eef28910536902e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4eef28910536902e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4eef28910536902e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4eef28910536902e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4eef28910536902e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4eef28910536902e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4eef28910536902e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4eef28910536902e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4eef28910536902e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4eef28910536902e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4eef28910536902e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4eef28910536902e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4eef28910536902e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4eef28910536902e)]
    fn rust_4eef28910536902e(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4eef28910536902e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4eef28910536902e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4EEF28910536902E,
        GROUP_NAME,
        "count_rust_num_sun_lights_4eef28910536902e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4eef28910536902e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4eef28910536902e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4eef28910536902e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4eef28910536902e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4eef28910536902e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4eef28910536902e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4eef28910536902e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4eef28910536902e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4eef28910536902e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4eef28910536902e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4eef28910536902e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4eef28910536902e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4eef28910536902e)]
    fn reference_4eef28910536902e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4eef28910536902e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_502ee782dac01dbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_502EE782DAC01DBD,
        GROUP_NAME,
        "count_rust_prettier_stable_502ee782dac01dbd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_502ee782dac01dbd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_502ee782dac01dbd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_502ee782dac01dbd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_502ee782dac01dbd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_502ee782dac01dbd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_502ee782dac01dbd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_502ee782dac01dbd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_502ee782dac01dbd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_502ee782dac01dbd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_502ee782dac01dbd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_502ee782dac01dbd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_502ee782dac01dbd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_502ee782dac01dbd)]
    fn rust_502ee782dac01dbd(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_502ee782dac01dbd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_502ee782dac01dbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_502EE782DAC01DBD,
        GROUP_NAME,
        "count_rust_prettier_stable_502ee782dac01dbd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_502ee782dac01dbd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_502ee782dac01dbd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_502ee782dac01dbd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_502ee782dac01dbd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_502ee782dac01dbd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_502ee782dac01dbd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_502ee782dac01dbd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_502ee782dac01dbd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_502ee782dac01dbd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_502ee782dac01dbd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_502ee782dac01dbd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_502ee782dac01dbd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_502ee782dac01dbd)]
    fn reference_502ee782dac01dbd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_502ee782dac01dbd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_50c2b6dabe6717e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_50C2B6DABE6717E2,
        GROUP_NAME,
        "count_rust_num_spot_light_coords_50c2b6dabe6717e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_50c2b6dabe6717e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_50c2b6dabe6717e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_50c2b6dabe6717e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_50c2b6dabe6717e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_50c2b6dabe6717e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_50c2b6dabe6717e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_50c2b6dabe6717e2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_50c2b6dabe6717e2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_50c2b6dabe6717e2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_50c2b6dabe6717e2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_50c2b6dabe6717e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_50c2b6dabe6717e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_50c2b6dabe6717e2)]
    fn rust_50c2b6dabe6717e2(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_50c2b6dabe6717e2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_50c2b6dabe6717e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_50C2B6DABE6717E2,
        GROUP_NAME,
        "count_rust_num_spot_light_coords_50c2b6dabe6717e2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_50c2b6dabe6717e2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_50c2b6dabe6717e2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_50c2b6dabe6717e2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_50c2b6dabe6717e2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_50c2b6dabe6717e2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_50c2b6dabe6717e2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_50c2b6dabe6717e2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_50c2b6dabe6717e2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_50c2b6dabe6717e2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_50c2b6dabe6717e2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_50c2b6dabe6717e2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_50c2b6dabe6717e2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_50c2b6dabe6717e2)]
    fn reference_50c2b6dabe6717e2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_50c2b6dabe6717e2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_52f7171195e80782(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_52F7171195E80782,
        GROUP_NAME,
        "count_rust_promise_52f7171195e80782"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_52f7171195e80782)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_52f7171195e80782)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_52f7171195e80782)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_52f7171195e80782)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_52f7171195e80782)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_52f7171195e80782)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_52f7171195e80782)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_52f7171195e80782)]
    #[bench::space_run(args = (8usize), setup = setup_rust_52f7171195e80782)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_52f7171195e80782)]
    #[bench::alternating(args = (10usize), setup = setup_rust_52f7171195e80782)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_52f7171195e80782)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_52f7171195e80782)]
    fn rust_52f7171195e80782(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_52f7171195e80782"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_52f7171195e80782(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_52F7171195E80782,
        GROUP_NAME,
        "count_rust_promise_52f7171195e80782"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_52f7171195e80782)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_52f7171195e80782)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_52f7171195e80782)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_52f7171195e80782)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_52f7171195e80782)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_52f7171195e80782)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_52f7171195e80782)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_52f7171195e80782)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_52f7171195e80782)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_52f7171195e80782)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_52f7171195e80782)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_52f7171195e80782)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_52f7171195e80782)]
    fn reference_52f7171195e80782(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_52f7171195e80782"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_576ee99aa957ae4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_576EE99AA957AE4F, GROUP_NAME, "count_rust_query_576ee99aa957ae4f")]
    #[bench::empty(args = (0usize), setup = setup_rust_576ee99aa957ae4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_576ee99aa957ae4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_576ee99aa957ae4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_576ee99aa957ae4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_576ee99aa957ae4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_576ee99aa957ae4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_576ee99aa957ae4f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_576ee99aa957ae4f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_576ee99aa957ae4f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_576ee99aa957ae4f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_576ee99aa957ae4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_576ee99aa957ae4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_576ee99aa957ae4f)]
    fn rust_576ee99aa957ae4f(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_576ee99aa957ae4f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_576ee99aa957ae4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_576EE99AA957AE4F,
        GROUP_NAME,
        "count_rust_query_576ee99aa957ae4f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_576ee99aa957ae4f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_576ee99aa957ae4f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_576ee99aa957ae4f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_576ee99aa957ae4f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_576ee99aa957ae4f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_576ee99aa957ae4f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_576ee99aa957ae4f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_576ee99aa957ae4f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_576ee99aa957ae4f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_576ee99aa957ae4f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_576ee99aa957ae4f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_576ee99aa957ae4f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_576ee99aa957ae4f)]
    fn reference_576ee99aa957ae4f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_576ee99aa957ae4f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5c90cbe0c3cf9a16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5C90CBE0C3CF9A16,
        GROUP_NAME,
        "count_rust_spread_5c90cbe0c3cf9a16"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5c90cbe0c3cf9a16)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5c90cbe0c3cf9a16)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5c90cbe0c3cf9a16)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5c90cbe0c3cf9a16)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5c90cbe0c3cf9a16)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5c90cbe0c3cf9a16)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5c90cbe0c3cf9a16)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5c90cbe0c3cf9a16)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5c90cbe0c3cf9a16)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5c90cbe0c3cf9a16)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5c90cbe0c3cf9a16)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5c90cbe0c3cf9a16)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5c90cbe0c3cf9a16)]
    fn rust_5c90cbe0c3cf9a16(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5c90cbe0c3cf9a16"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5c90cbe0c3cf9a16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5C90CBE0C3CF9A16,
        GROUP_NAME,
        "count_rust_spread_5c90cbe0c3cf9a16"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5c90cbe0c3cf9a16)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5c90cbe0c3cf9a16)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5c90cbe0c3cf9a16)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5c90cbe0c3cf9a16)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5c90cbe0c3cf9a16)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5c90cbe0c3cf9a16)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5c90cbe0c3cf9a16)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5c90cbe0c3cf9a16)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5c90cbe0c3cf9a16)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5c90cbe0c3cf9a16)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5c90cbe0c3cf9a16)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5c90cbe0c3cf9a16)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5c90cbe0c3cf9a16)]
    fn reference_5c90cbe0c3cf9a16(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5c90cbe0c3cf9a16"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5dcbef8411f272a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5DCBEF8411F272A0,
        GROUP_NAME,
        "count_rust_vite_dist_client_client_5dcbef8411f272a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5dcbef8411f272a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5dcbef8411f272a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5dcbef8411f272a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5dcbef8411f272a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5dcbef8411f272a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5dcbef8411f272a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5dcbef8411f272a0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5dcbef8411f272a0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5dcbef8411f272a0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5dcbef8411f272a0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5dcbef8411f272a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5dcbef8411f272a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5dcbef8411f272a0)]
    fn rust_5dcbef8411f272a0(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5dcbef8411f272a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5dcbef8411f272a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5DCBEF8411F272A0,
        GROUP_NAME,
        "count_rust_vite_dist_client_client_5dcbef8411f272a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5dcbef8411f272a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5dcbef8411f272a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5dcbef8411f272a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5dcbef8411f272a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5dcbef8411f272a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5dcbef8411f272a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5dcbef8411f272a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5dcbef8411f272a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5dcbef8411f272a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5dcbef8411f272a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5dcbef8411f272a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5dcbef8411f272a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5dcbef8411f272a0)]
    fn reference_5dcbef8411f272a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5dcbef8411f272a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5e578723b9464fdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5E578723B9464FDF, GROUP_NAME, "count_rust_regex_5e578723b9464fdf")]
    #[bench::empty(args = (0usize), setup = setup_rust_5e578723b9464fdf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5e578723b9464fdf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5e578723b9464fdf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5e578723b9464fdf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5e578723b9464fdf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5e578723b9464fdf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5e578723b9464fdf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5e578723b9464fdf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5e578723b9464fdf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5e578723b9464fdf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5e578723b9464fdf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5e578723b9464fdf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5e578723b9464fdf)]
    fn rust_5e578723b9464fdf(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5e578723b9464fdf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5e578723b9464fdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5E578723B9464FDF,
        GROUP_NAME,
        "count_rust_regex_5e578723b9464fdf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5e578723b9464fdf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5e578723b9464fdf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5e578723b9464fdf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5e578723b9464fdf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5e578723b9464fdf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5e578723b9464fdf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5e578723b9464fdf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5e578723b9464fdf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5e578723b9464fdf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5e578723b9464fdf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5e578723b9464fdf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5e578723b9464fdf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5e578723b9464fdf)]
    fn reference_5e578723b9464fdf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5e578723b9464fdf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5ee41d266706f16d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5EE41D266706F16D,
        GROUP_NAME,
        "count_rust_interceptmoduleexecution_5ee41d266706f16d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5ee41d266706f16d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5ee41d266706f16d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5ee41d266706f16d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5ee41d266706f16d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5ee41d266706f16d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5ee41d266706f16d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5ee41d266706f16d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5ee41d266706f16d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5ee41d266706f16d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5ee41d266706f16d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5ee41d266706f16d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5ee41d266706f16d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5ee41d266706f16d)]
    fn rust_5ee41d266706f16d(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5ee41d266706f16d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ee41d266706f16d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5EE41D266706F16D,
        GROUP_NAME,
        "count_rust_interceptmoduleexecution_5ee41d266706f16d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ee41d266706f16d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ee41d266706f16d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ee41d266706f16d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ee41d266706f16d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ee41d266706f16d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ee41d266706f16d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ee41d266706f16d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ee41d266706f16d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ee41d266706f16d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ee41d266706f16d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ee41d266706f16d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ee41d266706f16d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ee41d266706f16d)]
    fn reference_5ee41d266706f16d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ee41d266706f16d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5ef91046f500858c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5EF91046F500858C,
        GROUP_NAME,
        "count_rust_content_frame_5ef91046f500858c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5ef91046f500858c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5ef91046f500858c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5ef91046f500858c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5ef91046f500858c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5ef91046f500858c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5ef91046f500858c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5ef91046f500858c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5ef91046f500858c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5ef91046f500858c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5ef91046f500858c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5ef91046f500858c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5ef91046f500858c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5ef91046f500858c)]
    fn rust_5ef91046f500858c(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5ef91046f500858c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ef91046f500858c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5EF91046F500858C,
        GROUP_NAME,
        "count_rust_content_frame_5ef91046f500858c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ef91046f500858c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ef91046f500858c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ef91046f500858c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ef91046f500858c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ef91046f500858c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ef91046f500858c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ef91046f500858c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ef91046f500858c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ef91046f500858c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ef91046f500858c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ef91046f500858c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ef91046f500858c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ef91046f500858c)]
    fn reference_5ef91046f500858c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ef91046f500858c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_61c28f4287ae677d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_61C28F4287AE677D,
        GROUP_NAME,
        "count_rust_alpha_value_61c28f4287ae677d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_61c28f4287ae677d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_61c28f4287ae677d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_61c28f4287ae677d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_61c28f4287ae677d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_61c28f4287ae677d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_61c28f4287ae677d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_61c28f4287ae677d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_61c28f4287ae677d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_61c28f4287ae677d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_61c28f4287ae677d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_61c28f4287ae677d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_61c28f4287ae677d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_61c28f4287ae677d)]
    fn rust_61c28f4287ae677d(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_61c28f4287ae677d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_61c28f4287ae677d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_61C28F4287AE677D,
        GROUP_NAME,
        "count_rust_alpha_value_61c28f4287ae677d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_61c28f4287ae677d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_61c28f4287ae677d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_61c28f4287ae677d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_61c28f4287ae677d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_61c28f4287ae677d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_61c28f4287ae677d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_61c28f4287ae677d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_61c28f4287ae677d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_61c28f4287ae677d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_61c28f4287ae677d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_61c28f4287ae677d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_61c28f4287ae677d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_61c28f4287ae677d)]
    fn reference_61c28f4287ae677d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_61c28f4287ae677d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_62b7b9b6eaf5c1c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_62B7B9B6EAF5C1C0,
        GROUP_NAME,
        "count_rust_includehidden_62b7b9b6eaf5c1c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_62b7b9b6eaf5c1c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_62b7b9b6eaf5c1c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_62b7b9b6eaf5c1c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_62b7b9b6eaf5c1c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_62b7b9b6eaf5c1c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_62b7b9b6eaf5c1c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_62b7b9b6eaf5c1c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_62b7b9b6eaf5c1c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_62b7b9b6eaf5c1c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_62b7b9b6eaf5c1c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_62b7b9b6eaf5c1c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_62b7b9b6eaf5c1c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_62b7b9b6eaf5c1c0)]
    fn rust_62b7b9b6eaf5c1c0(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_62b7b9b6eaf5c1c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_62b7b9b6eaf5c1c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_62B7B9B6EAF5C1C0,
        GROUP_NAME,
        "count_rust_includehidden_62b7b9b6eaf5c1c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_62b7b9b6eaf5c1c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_62b7b9b6eaf5c1c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_62b7b9b6eaf5c1c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_62b7b9b6eaf5c1c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_62b7b9b6eaf5c1c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_62b7b9b6eaf5c1c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_62b7b9b6eaf5c1c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_62b7b9b6eaf5c1c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_62b7b9b6eaf5c1c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_62b7b9b6eaf5c1c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_62b7b9b6eaf5c1c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_62b7b9b6eaf5c1c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_62b7b9b6eaf5c1c0)]
    fn reference_62b7b9b6eaf5c1c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_62b7b9b6eaf5c1c0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_63cc00bae90d02ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_63CC00BAE90D02AC,
        GROUP_NAME,
        "count_rust_pattern_63cc00bae90d02ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_63cc00bae90d02ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_63cc00bae90d02ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_63cc00bae90d02ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_63cc00bae90d02ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_63cc00bae90d02ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_63cc00bae90d02ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_63cc00bae90d02ac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_63cc00bae90d02ac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_63cc00bae90d02ac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_63cc00bae90d02ac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_63cc00bae90d02ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_63cc00bae90d02ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_63cc00bae90d02ac)]
    fn rust_63cc00bae90d02ac(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_63cc00bae90d02ac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_63cc00bae90d02ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_63CC00BAE90D02AC,
        GROUP_NAME,
        "count_rust_pattern_63cc00bae90d02ac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_63cc00bae90d02ac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_63cc00bae90d02ac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_63cc00bae90d02ac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_63cc00bae90d02ac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_63cc00bae90d02ac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_63cc00bae90d02ac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_63cc00bae90d02ac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_63cc00bae90d02ac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_63cc00bae90d02ac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_63cc00bae90d02ac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_63cc00bae90d02ac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_63cc00bae90d02ac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_63cc00bae90d02ac)]
    fn reference_63cc00bae90d02ac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_63cc00bae90d02ac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6545f2287b660c31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6545F2287B660C31,
        GROUP_NAME,
        "count_rust_module_6545f2287b660c31"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6545f2287b660c31)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6545f2287b660c31)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6545f2287b660c31)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6545f2287b660c31)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6545f2287b660c31)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6545f2287b660c31)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6545f2287b660c31)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6545f2287b660c31)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6545f2287b660c31)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6545f2287b660c31)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6545f2287b660c31)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6545f2287b660c31)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6545f2287b660c31)]
    fn rust_6545f2287b660c31(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6545f2287b660c31"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6545f2287b660c31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6545F2287B660C31,
        GROUP_NAME,
        "count_rust_module_6545f2287b660c31"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6545f2287b660c31)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6545f2287b660c31)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6545f2287b660c31)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6545f2287b660c31)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6545f2287b660c31)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6545f2287b660c31)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6545f2287b660c31)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6545f2287b660c31)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6545f2287b660c31)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6545f2287b660c31)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6545f2287b660c31)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6545f2287b660c31)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6545f2287b660c31)]
    fn reference_6545f2287b660c31(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6545f2287b660c31"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6566753ab1161671(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6566753AB1161671, GROUP_NAME, "count_rust_n_6566753ab1161671")]
    #[bench::empty(args = (0usize), setup = setup_rust_6566753ab1161671)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6566753ab1161671)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6566753ab1161671)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6566753ab1161671)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6566753ab1161671)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6566753ab1161671)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6566753ab1161671)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6566753ab1161671)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6566753ab1161671)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6566753ab1161671)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6566753ab1161671)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6566753ab1161671)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6566753ab1161671)]
    fn rust_6566753ab1161671(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6566753ab1161671"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6566753ab1161671(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6566753AB1161671,
        GROUP_NAME,
        "count_rust_n_6566753ab1161671"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6566753ab1161671)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6566753ab1161671)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6566753ab1161671)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6566753ab1161671)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6566753ab1161671)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6566753ab1161671)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6566753ab1161671)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6566753ab1161671)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6566753ab1161671)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6566753ab1161671)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6566753ab1161671)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6566753ab1161671)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6566753ab1161671)]
    fn reference_6566753ab1161671(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6566753ab1161671"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_670b8f01024b95c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_670B8F01024B95C3, GROUP_NAME, "count_rust_vec4_670b8f01024b95c3")]
    #[bench::empty(args = (0usize), setup = setup_rust_670b8f01024b95c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_670b8f01024b95c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_670b8f01024b95c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_670b8f01024b95c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_670b8f01024b95c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_670b8f01024b95c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_670b8f01024b95c3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_670b8f01024b95c3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_670b8f01024b95c3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_670b8f01024b95c3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_670b8f01024b95c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_670b8f01024b95c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_670b8f01024b95c3)]
    fn rust_670b8f01024b95c3(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_670b8f01024b95c3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_670b8f01024b95c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_670B8F01024B95C3,
        GROUP_NAME,
        "count_rust_vec4_670b8f01024b95c3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_670b8f01024b95c3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_670b8f01024b95c3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_670b8f01024b95c3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_670b8f01024b95c3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_670b8f01024b95c3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_670b8f01024b95c3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_670b8f01024b95c3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_670b8f01024b95c3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_670b8f01024b95c3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_670b8f01024b95c3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_670b8f01024b95c3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_670b8f01024b95c3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_670b8f01024b95c3)]
    fn reference_670b8f01024b95c3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_670b8f01024b95c3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_670b9401024b9e42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_670B9401024B9E42, GROUP_NAME, "count_rust_vec3_670b9401024b9e42")]
    #[bench::empty(args = (0usize), setup = setup_rust_670b9401024b9e42)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_670b9401024b9e42)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_670b9401024b9e42)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_670b9401024b9e42)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_670b9401024b9e42)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_670b9401024b9e42)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_670b9401024b9e42)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_670b9401024b9e42)]
    #[bench::space_run(args = (8usize), setup = setup_rust_670b9401024b9e42)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_670b9401024b9e42)]
    #[bench::alternating(args = (10usize), setup = setup_rust_670b9401024b9e42)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_670b9401024b9e42)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_670b9401024b9e42)]
    fn rust_670b9401024b9e42(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_670b9401024b9e42"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_670b9401024b9e42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_670B9401024B9E42,
        GROUP_NAME,
        "count_rust_vec3_670b9401024b9e42"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_670b9401024b9e42)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_670b9401024b9e42)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_670b9401024b9e42)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_670b9401024b9e42)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_670b9401024b9e42)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_670b9401024b9e42)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_670b9401024b9e42)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_670b9401024b9e42)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_670b9401024b9e42)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_670b9401024b9e42)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_670b9401024b9e42)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_670b9401024b9e42)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_670b9401024b9e42)]
    fn reference_670b9401024b9e42(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_670b9401024b9e42"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_670b9501024b9ff5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_670B9501024B9FF5, GROUP_NAME, "count_rust_vec2_670b9501024b9ff5")]
    #[bench::empty(args = (0usize), setup = setup_rust_670b9501024b9ff5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_670b9501024b9ff5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_670b9501024b9ff5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_670b9501024b9ff5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_670b9501024b9ff5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_670b9501024b9ff5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_670b9501024b9ff5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_670b9501024b9ff5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_670b9501024b9ff5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_670b9501024b9ff5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_670b9501024b9ff5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_670b9501024b9ff5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_670b9501024b9ff5)]
    fn rust_670b9501024b9ff5(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_670b9501024b9ff5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_670b9501024b9ff5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_670B9501024B9FF5,
        GROUP_NAME,
        "count_rust_vec2_670b9501024b9ff5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_670b9501024b9ff5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_670b9501024b9ff5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_670b9501024b9ff5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_670b9501024b9ff5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_670b9501024b9ff5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_670b9501024b9ff5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_670b9501024b9ff5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_670b9501024b9ff5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_670b9501024b9ff5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_670b9501024b9ff5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_670b9501024b9ff5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_670b9501024b9ff5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_670b9501024b9ff5)]
    fn reference_670b9501024b9ff5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_670b9501024b9ff5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_694540721f8967c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_694540721F8967C9,
        GROUP_NAME,
        "count_rust_light_dark_694540721f8967c9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_694540721f8967c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_694540721f8967c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_694540721f8967c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_694540721f8967c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_694540721f8967c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_694540721f8967c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_694540721f8967c9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_694540721f8967c9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_694540721f8967c9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_694540721f8967c9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_694540721f8967c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_694540721f8967c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_694540721f8967c9)]
    fn rust_694540721f8967c9(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_694540721f8967c9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_694540721f8967c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_694540721F8967C9,
        GROUP_NAME,
        "count_rust_light_dark_694540721f8967c9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_694540721f8967c9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_694540721f8967c9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_694540721f8967c9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_694540721f8967c9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_694540721f8967c9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_694540721f8967c9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_694540721f8967c9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_694540721f8967c9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_694540721f8967c9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_694540721f8967c9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_694540721f8967c9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_694540721f8967c9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_694540721f8967c9)]
    fn reference_694540721f8967c9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_694540721f8967c9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_69f7c9801812487b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_69F7C9801812487B, GROUP_NAME, "count_rust_file_69f7c9801812487b")]
    #[bench::empty(args = (0usize), setup = setup_rust_69f7c9801812487b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_69f7c9801812487b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_69f7c9801812487b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_69f7c9801812487b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_69f7c9801812487b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_69f7c9801812487b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_69f7c9801812487b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_69f7c9801812487b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_69f7c9801812487b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_69f7c9801812487b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_69f7c9801812487b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_69f7c9801812487b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_69f7c9801812487b)]
    fn rust_69f7c9801812487b(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_69f7c9801812487b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_69f7c9801812487b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_69F7C9801812487B,
        GROUP_NAME,
        "count_rust_file_69f7c9801812487b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_69f7c9801812487b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_69f7c9801812487b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_69f7c9801812487b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_69f7c9801812487b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_69f7c9801812487b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_69f7c9801812487b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_69f7c9801812487b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_69f7c9801812487b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_69f7c9801812487b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_69f7c9801812487b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_69f7c9801812487b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_69f7c9801812487b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_69f7c9801812487b)]
    fn reference_69f7c9801812487b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_69f7c9801812487b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a268cd5572b223f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6A268CD5572B223F,
        GROUP_NAME,
        "count_rust_frame_locator_6a268cd5572b223f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6a268cd5572b223f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a268cd5572b223f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a268cd5572b223f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a268cd5572b223f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a268cd5572b223f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a268cd5572b223f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a268cd5572b223f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a268cd5572b223f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a268cd5572b223f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a268cd5572b223f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a268cd5572b223f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a268cd5572b223f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a268cd5572b223f)]
    fn rust_6a268cd5572b223f(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a268cd5572b223f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a268cd5572b223f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A268CD5572B223F,
        GROUP_NAME,
        "count_rust_frame_locator_6a268cd5572b223f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a268cd5572b223f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a268cd5572b223f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a268cd5572b223f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a268cd5572b223f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a268cd5572b223f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a268cd5572b223f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a268cd5572b223f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a268cd5572b223f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a268cd5572b223f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a268cd5572b223f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a268cd5572b223f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a268cd5572b223f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a268cd5572b223f)]
    fn reference_6a268cd5572b223f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a268cd5572b223f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6e1cb300bfc0bb09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6E1CB300BFC0BB09, GROUP_NAME, "count_rust_and_6e1cb300bfc0bb09")]
    #[bench::empty(args = (0usize), setup = setup_rust_6e1cb300bfc0bb09)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6e1cb300bfc0bb09)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6e1cb300bfc0bb09)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6e1cb300bfc0bb09)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6e1cb300bfc0bb09)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6e1cb300bfc0bb09)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6e1cb300bfc0bb09)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6e1cb300bfc0bb09)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6e1cb300bfc0bb09)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6e1cb300bfc0bb09)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6e1cb300bfc0bb09)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6e1cb300bfc0bb09)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6e1cb300bfc0bb09)]
    fn rust_6e1cb300bfc0bb09(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6e1cb300bfc0bb09"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6e1cb300bfc0bb09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6E1CB300BFC0BB09,
        GROUP_NAME,
        "count_rust_and_6e1cb300bfc0bb09"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6e1cb300bfc0bb09)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6e1cb300bfc0bb09)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6e1cb300bfc0bb09)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6e1cb300bfc0bb09)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6e1cb300bfc0bb09)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6e1cb300bfc0bb09)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6e1cb300bfc0bb09)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6e1cb300bfc0bb09)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6e1cb300bfc0bb09)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6e1cb300bfc0bb09)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6e1cb300bfc0bb09)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6e1cb300bfc0bb09)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6e1cb300bfc0bb09)]
    fn reference_6e1cb300bfc0bb09(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6e1cb300bfc0bb09"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6e4e5a6b78007ce0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6E4E5A6B78007CE0,
        GROUP_NAME,
        "count_rust_one_time_pass_6e4e5a6b78007ce0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6e4e5a6b78007ce0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6e4e5a6b78007ce0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6e4e5a6b78007ce0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6e4e5a6b78007ce0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6e4e5a6b78007ce0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6e4e5a6b78007ce0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6e4e5a6b78007ce0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6e4e5a6b78007ce0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6e4e5a6b78007ce0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6e4e5a6b78007ce0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6e4e5a6b78007ce0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6e4e5a6b78007ce0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6e4e5a6b78007ce0)]
    fn rust_6e4e5a6b78007ce0(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6e4e5a6b78007ce0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6e4e5a6b78007ce0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6E4E5A6B78007CE0,
        GROUP_NAME,
        "count_rust_one_time_pass_6e4e5a6b78007ce0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6e4e5a6b78007ce0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6e4e5a6b78007ce0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6e4e5a6b78007ce0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6e4e5a6b78007ce0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6e4e5a6b78007ce0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6e4e5a6b78007ce0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6e4e5a6b78007ce0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6e4e5a6b78007ce0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6e4e5a6b78007ce0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6e4e5a6b78007ce0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6e4e5a6b78007ce0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6e4e5a6b78007ce0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6e4e5a6b78007ce0)]
    fn reference_6e4e5a6b78007ce0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6e4e5a6b78007ce0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6e58513d6588ce61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6E58513D6588CE61, GROUP_NAME, "count_rust_r_n_6e58513d6588ce61")]
    #[bench::empty(args = (0usize), setup = setup_rust_6e58513d6588ce61)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6e58513d6588ce61)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6e58513d6588ce61)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6e58513d6588ce61)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6e58513d6588ce61)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6e58513d6588ce61)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6e58513d6588ce61)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6e58513d6588ce61)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6e58513d6588ce61)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6e58513d6588ce61)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6e58513d6588ce61)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6e58513d6588ce61)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6e58513d6588ce61)]
    fn rust_6e58513d6588ce61(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6e58513d6588ce61"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6e58513d6588ce61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6E58513D6588CE61,
        GROUP_NAME,
        "count_rust_r_n_6e58513d6588ce61"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6e58513d6588ce61)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6e58513d6588ce61)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6e58513d6588ce61)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6e58513d6588ce61)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6e58513d6588ce61)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6e58513d6588ce61)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6e58513d6588ce61)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6e58513d6588ce61)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6e58513d6588ce61)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6e58513d6588ce61)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6e58513d6588ce61)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6e58513d6588ce61)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6e58513d6588ce61)]
    fn reference_6e58513d6588ce61(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6e58513d6588ce61"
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
                criterion::BenchmarkId::new(RUST_4550B49B30A2D22F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4550b49b30a2d22f(regime);
                    bencher.iter(|| rust_4550b49b30a2d22f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4550B49B30A2D22F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4550b49b30a2d22f(regime);
                    bencher.iter(|| reference_4550b49b30a2d22f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_48C0922B6D1BADBB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_48c0922b6d1badbb(regime);
                    bencher.iter(|| rust_48c0922b6d1badbb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_48C0922B6D1BADBB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_48c0922b6d1badbb(regime);
                    bencher.iter(|| reference_48c0922b6d1badbb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_49A49B3CC04267C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_49a49b3cc04267c3(regime);
                    bencher.iter(|| rust_49a49b3cc04267c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_49A49B3CC04267C3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_49a49b3cc04267c3(regime);
                    bencher.iter(|| reference_49a49b3cc04267c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_49A49C3CC0426976.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_49a49c3cc0426976(regime);
                    bencher.iter(|| rust_49a49c3cc0426976(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_49A49C3CC0426976.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_49a49c3cc0426976(regime);
                    bencher.iter(|| reference_49a49c3cc0426976(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_49A49D3CC0426B29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_49a49d3cc0426b29(regime);
                    bencher.iter(|| rust_49a49d3cc0426b29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_49A49D3CC0426B29.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_49a49d3cc0426b29(regime);
                    bencher.iter(|| reference_49a49d3cc0426b29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_49A49E3CC0426CDC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_49a49e3cc0426cdc(regime);
                    bencher.iter(|| rust_49a49e3cc0426cdc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_49A49E3CC0426CDC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_49a49e3cc0426cdc(regime);
                    bencher.iter(|| reference_49a49e3cc0426cdc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_49A4A93CC0427F8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_49a4a93cc0427f8d(regime);
                    bencher.iter(|| rust_49a4a93cc0427f8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_49A4A93CC0427F8D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_49a4a93cc0427f8d(regime);
                    bencher.iter(|| reference_49a4a93cc0427f8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4AF3EF76F6724C8B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4af3ef76f6724c8b(regime);
                    bencher.iter(|| rust_4af3ef76f6724c8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4AF3EF76F6724C8B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4af3ef76f6724c8b(regime);
                    bencher.iter(|| reference_4af3ef76f6724c8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4EEF28910536902E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4eef28910536902e(regime);
                    bencher.iter(|| rust_4eef28910536902e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4EEF28910536902E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4eef28910536902e(regime);
                    bencher.iter(|| reference_4eef28910536902e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_502EE782DAC01DBD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_502ee782dac01dbd(regime);
                    bencher.iter(|| rust_502ee782dac01dbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_502EE782DAC01DBD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_502ee782dac01dbd(regime);
                    bencher.iter(|| reference_502ee782dac01dbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_50C2B6DABE6717E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_50c2b6dabe6717e2(regime);
                    bencher.iter(|| rust_50c2b6dabe6717e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_50C2B6DABE6717E2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_50c2b6dabe6717e2(regime);
                    bencher.iter(|| reference_50c2b6dabe6717e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_52F7171195E80782.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_52f7171195e80782(regime);
                    bencher.iter(|| rust_52f7171195e80782(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_52F7171195E80782.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_52f7171195e80782(regime);
                    bencher.iter(|| reference_52f7171195e80782(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_576EE99AA957AE4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_576ee99aa957ae4f(regime);
                    bencher.iter(|| rust_576ee99aa957ae4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_576EE99AA957AE4F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_576ee99aa957ae4f(regime);
                    bencher.iter(|| reference_576ee99aa957ae4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5C90CBE0C3CF9A16.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5c90cbe0c3cf9a16(regime);
                    bencher.iter(|| rust_5c90cbe0c3cf9a16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5C90CBE0C3CF9A16.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5c90cbe0c3cf9a16(regime);
                    bencher.iter(|| reference_5c90cbe0c3cf9a16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5DCBEF8411F272A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5dcbef8411f272a0(regime);
                    bencher.iter(|| rust_5dcbef8411f272a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5DCBEF8411F272A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5dcbef8411f272a0(regime);
                    bencher.iter(|| reference_5dcbef8411f272a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5E578723B9464FDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5e578723b9464fdf(regime);
                    bencher.iter(|| rust_5e578723b9464fdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5E578723B9464FDF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5e578723b9464fdf(regime);
                    bencher.iter(|| reference_5e578723b9464fdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5EE41D266706F16D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5ee41d266706f16d(regime);
                    bencher.iter(|| rust_5ee41d266706f16d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5EE41D266706F16D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ee41d266706f16d(regime);
                    bencher.iter(|| reference_5ee41d266706f16d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5EF91046F500858C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5ef91046f500858c(regime);
                    bencher.iter(|| rust_5ef91046f500858c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5EF91046F500858C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ef91046f500858c(regime);
                    bencher.iter(|| reference_5ef91046f500858c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_61C28F4287AE677D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_61c28f4287ae677d(regime);
                    bencher.iter(|| rust_61c28f4287ae677d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_61C28F4287AE677D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_61c28f4287ae677d(regime);
                    bencher.iter(|| reference_61c28f4287ae677d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_62B7B9B6EAF5C1C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_62b7b9b6eaf5c1c0(regime);
                    bencher.iter(|| rust_62b7b9b6eaf5c1c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_62B7B9B6EAF5C1C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_62b7b9b6eaf5c1c0(regime);
                    bencher.iter(|| reference_62b7b9b6eaf5c1c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_63CC00BAE90D02AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_63cc00bae90d02ac(regime);
                    bencher.iter(|| rust_63cc00bae90d02ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_63CC00BAE90D02AC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_63cc00bae90d02ac(regime);
                    bencher.iter(|| reference_63cc00bae90d02ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6545F2287B660C31.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6545f2287b660c31(regime);
                    bencher.iter(|| rust_6545f2287b660c31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6545F2287B660C31.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6545f2287b660c31(regime);
                    bencher.iter(|| reference_6545f2287b660c31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6566753AB1161671.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6566753ab1161671(regime);
                    bencher.iter(|| rust_6566753ab1161671(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6566753AB1161671.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6566753ab1161671(regime);
                    bencher.iter(|| reference_6566753ab1161671(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_670B8F01024B95C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_670b8f01024b95c3(regime);
                    bencher.iter(|| rust_670b8f01024b95c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_670B8F01024B95C3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_670b8f01024b95c3(regime);
                    bencher.iter(|| reference_670b8f01024b95c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_670B9401024B9E42.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_670b9401024b9e42(regime);
                    bencher.iter(|| rust_670b9401024b9e42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_670B9401024B9E42.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_670b9401024b9e42(regime);
                    bencher.iter(|| reference_670b9401024b9e42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_670B9501024B9FF5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_670b9501024b9ff5(regime);
                    bencher.iter(|| rust_670b9501024b9ff5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_670B9501024B9FF5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_670b9501024b9ff5(regime);
                    bencher.iter(|| reference_670b9501024b9ff5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_694540721F8967C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_694540721f8967c9(regime);
                    bencher.iter(|| rust_694540721f8967c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_694540721F8967C9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_694540721f8967c9(regime);
                    bencher.iter(|| reference_694540721f8967c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_69F7C9801812487B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_69f7c9801812487b(regime);
                    bencher.iter(|| rust_69f7c9801812487b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_69F7C9801812487B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_69f7c9801812487b(regime);
                    bencher.iter(|| reference_69f7c9801812487b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A268CD5572B223F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a268cd5572b223f(regime);
                    bencher.iter(|| rust_6a268cd5572b223f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A268CD5572B223F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a268cd5572b223f(regime);
                    bencher.iter(|| reference_6a268cd5572b223f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6E1CB300BFC0BB09.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6e1cb300bfc0bb09(regime);
                    bencher.iter(|| rust_6e1cb300bfc0bb09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6E1CB300BFC0BB09.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6e1cb300bfc0bb09(regime);
                    bencher.iter(|| reference_6e1cb300bfc0bb09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6E4E5A6B78007CE0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6e4e5a6b78007ce0(regime);
                    bencher.iter(|| rust_6e4e5a6b78007ce0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6E4E5A6B78007CE0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6e4e5a6b78007ce0(regime);
                    bencher.iter(|| reference_6e4e5a6b78007ce0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6E58513D6588CE61.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6e58513d6588ce61(regime);
                    bencher.iter(|| rust_6e58513d6588ce61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6E58513D6588CE61.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6e58513d6588ce61(regime);
                    bencher.iter(|| reference_6e58513d6588ce61(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_4550B49B30A2D22F , REFERENCE_4550B49B30A2D22F , RUST_48C0922B6D1BADBB , REFERENCE_48C0922B6D1BADBB , RUST_49A49B3CC04267C3 , REFERENCE_49A49B3CC04267C3 , RUST_49A49C3CC0426976 , REFERENCE_49A49C3CC0426976 , RUST_49A49D3CC0426B29 , REFERENCE_49A49D3CC0426B29 , RUST_49A49E3CC0426CDC , REFERENCE_49A49E3CC0426CDC , RUST_49A4A93CC0427F8D , REFERENCE_49A4A93CC0427F8D , RUST_4AF3EF76F6724C8B , REFERENCE_4AF3EF76F6724C8B , RUST_4EEF28910536902E , REFERENCE_4EEF28910536902E , RUST_502EE782DAC01DBD , REFERENCE_502EE782DAC01DBD , RUST_50C2B6DABE6717E2 , REFERENCE_50C2B6DABE6717E2 , RUST_52F7171195E80782 , REFERENCE_52F7171195E80782 , RUST_576EE99AA957AE4F , REFERENCE_576EE99AA957AE4F , RUST_5C90CBE0C3CF9A16 , REFERENCE_5C90CBE0C3CF9A16 , RUST_5DCBEF8411F272A0 , REFERENCE_5DCBEF8411F272A0 , RUST_5E578723B9464FDF , REFERENCE_5E578723B9464FDF , RUST_5EE41D266706F16D , REFERENCE_5EE41D266706F16D , RUST_5EF91046F500858C , REFERENCE_5EF91046F500858C , RUST_61C28F4287AE677D , REFERENCE_61C28F4287AE677D , RUST_62B7B9B6EAF5C1C0 , REFERENCE_62B7B9B6EAF5C1C0 , RUST_63CC00BAE90D02AC , REFERENCE_63CC00BAE90D02AC , RUST_6545F2287B660C31 , REFERENCE_6545F2287B660C31 , RUST_6566753AB1161671 , REFERENCE_6566753AB1161671 , RUST_670B8F01024B95C3 , REFERENCE_670B8F01024B95C3 , RUST_670B9401024B9E42 , REFERENCE_670B9401024B9E42 , RUST_670B9501024B9FF5 , REFERENCE_670B9501024B9FF5 , RUST_694540721F8967C9 , REFERENCE_694540721F8967C9 , RUST_69F7C9801812487B , REFERENCE_69F7C9801812487B , RUST_6A268CD5572B223F , REFERENCE_6A268CD5572B223F , RUST_6E1CB300BFC0BB09 , REFERENCE_6E1CB300BFC0BB09 , RUST_6E4E5A6B78007CE0 , REFERENCE_6E4E5A6B78007CE0 , RUST_6E58513D6588CE61 , REFERENCE_6E58513D6588CE61] , } , } ,);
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
