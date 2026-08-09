//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_literal_ascii_005";
regexity::regex!(Native0, "\\$hasOwnProperty\\$", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\$hasOwnProperty\\$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "boundary=", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "boundary=", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "&lang\\.css", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "&lang\\.css", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, ",exact=true", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, ",exact=true", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "Unable to open X display", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "Unable to open X display", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\$moduleFactories\\$", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\$moduleFactories\\$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "ReflectNonNegative", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "ReflectNonNegative", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\.zip::", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\.zip::", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\.zip\\/", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\.zip\\/", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "Curve", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "Curve", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "jest-source-map", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "jest-source-map", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "ReflectURL", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "ReflectURL", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "YYY", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "YYY", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "NUM_DIR_LIGHTS", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "NUM_DIR_LIGHTS", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\$hmrModuleData\\$", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\$hmrModuleData\\$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\$ensureChunkHandlers\\$", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\$ensureChunkHandlers\\$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "<!doctype html", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "<!doctype html", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\$hmrDownloadManifest\\$", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\$hmrDownloadManifest\\$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "NUM_CLIPPING_PLANES", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "NUM_CLIPPING_PLANES", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "XXX", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "XXX", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "NUM_RECT_AREA_LIGHTS", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "NUM_RECT_AREA_LIGHTS", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\$installedChunks\\$", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\$installedChunks\\$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "jest-environment-node", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "jest-environment-node", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\{node-version\\}", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\{node-version\\}", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\"\"\"", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\"\"\"", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "\\[map\\]", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\[map\\]", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "css-import-global-module", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "css-import-global-module", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "\\/@fs\\/", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\/@fs\\/", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "<BRACES>", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "<BRACES>", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "NUM_POINT_LIGHTS", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "NUM_POINT_LIGHTS", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "NUM_SPOT_LIGHT_MAPS", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "NUM_SPOT_LIGHT_MAPS", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "@deprecated in ESLint", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "@deprecated in ESLint", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 6331usize,
        id: "b788ef85327fac70",
        pattern: "\\$hasOwnProperty\\$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/hmr/JavascriptHotModuleReplacementHelper.js",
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
        index: 13114usize,
        id: "b7cc1d6b98b842ee",
        pattern: "boundary=",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/adapters/fetch.js",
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
        index: 460usize,
        id: "b84f998fca4cc7d6",
        pattern: "&lang\\.css",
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
        index: 3282usize,
        id: "bb95d22875bb140d",
        pattern: ",exact=true",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 5213usize,
        id: "c1188832778da1e3",
        pattern: "Unable to open X display",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/server/electron/electron.ts",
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
        index: 6341usize,
        id: "c14a62e62d4ef809",
        pattern: "\\$moduleFactories\\$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/hmr/JavascriptHotModuleReplacementHelper.js",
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
        index: 5115usize,
        id: "c19f526be515d98a",
        pattern: "ReflectNonNegative",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-html-data.js",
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
        index: 6792usize,
        id: "c218943d62bb2c0a",
        pattern: "\\.zip::",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/.yarn/sdks/typescript/lib/tsserver.js",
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
        index: 6793usize,
        id: "c27e813d6311bef3",
        pattern: "\\.zip\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/.yarn/sdks/typescript/lib/tsserver.js",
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
        index: 4792usize,
        id: "c341553c3556d2b4",
        pattern: "Curve",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/utils/llms/build.js",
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
        index: 13500usize,
        id: "c697afbd3fbb999c",
        pattern: "jest-source-map",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/e2e/transform/babel-jest-ignored/babel.config.js",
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
        index: 5116usize,
        id: "cb3e2b48b5818253",
        pattern: "ReflectURL",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-html-data.js",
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
        index: 5273usize,
        id: "cba7cc1a178bad6a",
        pattern: "YYY",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/dependencies/AMDDefineDependency.js",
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
        index: 5005usize,
        id: "ccb37d7fb3898e59",
        pattern: "NUM_DIR_LIGHTS",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/renderers/webgl/WebGLProgram.js",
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
        index: 6335usize,
        id: "cccc1bebce6ea87c",
        pattern: "\\$hmrModuleData\\$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/hmr/HotModuleReplacementRuntimeModule.js",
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
        index: 6330usize,
        id: "ce1b0c5486aed1e9",
        pattern: "\\$ensureChunkHandlers\\$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/hmr/JavascriptHotModuleReplacementHelper.js",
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
        index: 4223usize,
        id: "cf720261acc293ed",
        pattern: "<!doctype html",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/runtime/server/render/astro/render.ts",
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
        index: 6332usize,
        id: "d1b1b8fefb2ffd29",
        pattern: "\\$hmrDownloadManifest\\$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/hmr/HotModuleReplacementRuntimeModule.js",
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
        index: 5004usize,
        id: "d2d43f2cbd6ae81c",
        pattern: "NUM_CLIPPING_PLANES",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/renderers/webgl/WebGLProgram.js",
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
        index: 5271usize,
        id: "d307b21a1b5bb66f",
        pattern: "XXX",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/dependencies/AMDDefineDependency.js",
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
        index: 5010usize,
        id: "d39203d11b30050e",
        pattern: "NUM_RECT_AREA_LIGHTS",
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
        index: 6336usize,
        id: "d40a5f8a0de9d45f",
        pattern: "\\$installedChunks\\$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/hmr/JavascriptHotModuleReplacementHelper.js",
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
        index: 13498usize,
        id: "d4e18cdefabe7d06",
        pattern: "jest-environment-node",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/e2e/transform/babel-jest-ignored/babel.config.js",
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
        index: 8536usize,
        id: "d4e8f98928bd6d7a",
        pattern: "\\{node-version\\}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/config/lib/definitions/definitions.js",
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
        index: 259usize,
        id: "d50a9617d88885e5",
        pattern: "\"\"\"",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/stringUtils.ts",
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
        index: 7450usize,
        id: "d51c808274cfb639",
        pattern: "\\[map\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/SourceMapDevToolPlugin.js",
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
        index: 13173usize,
        id: "d5b83128296411dd",
        pattern: "css-import-global-module",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/config/defaults.js",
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
        index: 6815usize,
        id: "d60636e16a853ce2",
        pattern: "\\/@fs\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/errors/dev/utils.ts",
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
        index: 4292usize,
        id: "d6a50ae5c26199a3",
        pattern: "<BRACES>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro-prism/src/plugin.ts",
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
        index: 5008usize,
        id: "d7b9bae37a50effe",
        pattern: "NUM_POINT_LIGHTS",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/renderers/webgl/WebGLProgram.js",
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
        index: 5013usize,
        id: "d8311f3bb15f15bb",
        pattern: "NUM_SPOT_LIGHT_MAPS",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/renderers/webgl/WebGLProgram.js",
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
        index: 4565usize,
        id: "d93cb6c916eaa53a",
        pattern: "@deprecated in ESLint",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/Makefile.js",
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
    fn setup_rust_b788ef85327fac70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B788EF85327FAC70,
        GROUP_NAME,
        "count_rust_hasownproperty_b788ef85327fac70"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b788ef85327fac70)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b788ef85327fac70)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b788ef85327fac70)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b788ef85327fac70)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b788ef85327fac70)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b788ef85327fac70)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b788ef85327fac70)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b788ef85327fac70)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b788ef85327fac70)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b788ef85327fac70)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b788ef85327fac70)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b788ef85327fac70)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b788ef85327fac70)]
    fn rust_b788ef85327fac70(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b788ef85327fac70"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b788ef85327fac70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B788EF85327FAC70,
        GROUP_NAME,
        "count_rust_hasownproperty_b788ef85327fac70"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b788ef85327fac70)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b788ef85327fac70)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b788ef85327fac70)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b788ef85327fac70)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b788ef85327fac70)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b788ef85327fac70)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b788ef85327fac70)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b788ef85327fac70)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b788ef85327fac70)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b788ef85327fac70)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b788ef85327fac70)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b788ef85327fac70)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b788ef85327fac70)]
    fn reference_b788ef85327fac70(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b788ef85327fac70"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b7cc1d6b98b842ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B7CC1D6B98B842EE,
        GROUP_NAME,
        "count_rust_boundary_b7cc1d6b98b842ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b7cc1d6b98b842ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b7cc1d6b98b842ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b7cc1d6b98b842ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b7cc1d6b98b842ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b7cc1d6b98b842ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b7cc1d6b98b842ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b7cc1d6b98b842ee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b7cc1d6b98b842ee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b7cc1d6b98b842ee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b7cc1d6b98b842ee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b7cc1d6b98b842ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b7cc1d6b98b842ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b7cc1d6b98b842ee)]
    fn rust_b7cc1d6b98b842ee(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b7cc1d6b98b842ee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b7cc1d6b98b842ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B7CC1D6B98B842EE,
        GROUP_NAME,
        "count_rust_boundary_b7cc1d6b98b842ee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b7cc1d6b98b842ee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b7cc1d6b98b842ee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b7cc1d6b98b842ee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b7cc1d6b98b842ee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b7cc1d6b98b842ee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b7cc1d6b98b842ee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b7cc1d6b98b842ee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b7cc1d6b98b842ee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b7cc1d6b98b842ee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b7cc1d6b98b842ee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b7cc1d6b98b842ee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b7cc1d6b98b842ee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b7cc1d6b98b842ee)]
    fn reference_b7cc1d6b98b842ee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b7cc1d6b98b842ee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b84f998fca4cc7d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B84F998FCA4CC7D6,
        GROUP_NAME,
        "count_rust_lang_css_b84f998fca4cc7d6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b84f998fca4cc7d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b84f998fca4cc7d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b84f998fca4cc7d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b84f998fca4cc7d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b84f998fca4cc7d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b84f998fca4cc7d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b84f998fca4cc7d6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b84f998fca4cc7d6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b84f998fca4cc7d6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b84f998fca4cc7d6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b84f998fca4cc7d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b84f998fca4cc7d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b84f998fca4cc7d6)]
    fn rust_b84f998fca4cc7d6(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b84f998fca4cc7d6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b84f998fca4cc7d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B84F998FCA4CC7D6,
        GROUP_NAME,
        "count_rust_lang_css_b84f998fca4cc7d6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b84f998fca4cc7d6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b84f998fca4cc7d6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b84f998fca4cc7d6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b84f998fca4cc7d6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b84f998fca4cc7d6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b84f998fca4cc7d6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b84f998fca4cc7d6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b84f998fca4cc7d6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b84f998fca4cc7d6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b84f998fca4cc7d6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b84f998fca4cc7d6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b84f998fca4cc7d6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b84f998fca4cc7d6)]
    fn reference_b84f998fca4cc7d6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b84f998fca4cc7d6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bb95d22875bb140d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BB95D22875BB140D,
        GROUP_NAME,
        "count_rust_exact_true_bb95d22875bb140d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bb95d22875bb140d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bb95d22875bb140d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bb95d22875bb140d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bb95d22875bb140d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bb95d22875bb140d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bb95d22875bb140d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bb95d22875bb140d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bb95d22875bb140d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bb95d22875bb140d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bb95d22875bb140d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bb95d22875bb140d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bb95d22875bb140d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bb95d22875bb140d)]
    fn rust_bb95d22875bb140d(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bb95d22875bb140d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bb95d22875bb140d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BB95D22875BB140D,
        GROUP_NAME,
        "count_rust_exact_true_bb95d22875bb140d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bb95d22875bb140d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bb95d22875bb140d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bb95d22875bb140d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bb95d22875bb140d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bb95d22875bb140d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bb95d22875bb140d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bb95d22875bb140d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bb95d22875bb140d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bb95d22875bb140d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bb95d22875bb140d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bb95d22875bb140d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bb95d22875bb140d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bb95d22875bb140d)]
    fn reference_bb95d22875bb140d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bb95d22875bb140d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c1188832778da1e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C1188832778DA1E3,
        GROUP_NAME,
        "count_rust_unable_to_open_x_c1188832778da1e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c1188832778da1e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c1188832778da1e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c1188832778da1e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c1188832778da1e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c1188832778da1e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c1188832778da1e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c1188832778da1e3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c1188832778da1e3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c1188832778da1e3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c1188832778da1e3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c1188832778da1e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c1188832778da1e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c1188832778da1e3)]
    fn rust_c1188832778da1e3(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c1188832778da1e3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c1188832778da1e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C1188832778DA1E3,
        GROUP_NAME,
        "count_rust_unable_to_open_x_c1188832778da1e3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c1188832778da1e3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c1188832778da1e3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c1188832778da1e3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c1188832778da1e3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c1188832778da1e3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c1188832778da1e3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c1188832778da1e3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c1188832778da1e3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c1188832778da1e3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c1188832778da1e3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c1188832778da1e3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c1188832778da1e3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c1188832778da1e3)]
    fn reference_c1188832778da1e3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c1188832778da1e3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c14a62e62d4ef809(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C14A62E62D4EF809,
        GROUP_NAME,
        "count_rust_modulefactories_c14a62e62d4ef809"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c14a62e62d4ef809)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c14a62e62d4ef809)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c14a62e62d4ef809)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c14a62e62d4ef809)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c14a62e62d4ef809)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c14a62e62d4ef809)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c14a62e62d4ef809)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c14a62e62d4ef809)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c14a62e62d4ef809)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c14a62e62d4ef809)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c14a62e62d4ef809)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c14a62e62d4ef809)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c14a62e62d4ef809)]
    fn rust_c14a62e62d4ef809(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c14a62e62d4ef809"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c14a62e62d4ef809(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C14A62E62D4EF809,
        GROUP_NAME,
        "count_rust_modulefactories_c14a62e62d4ef809"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c14a62e62d4ef809)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c14a62e62d4ef809)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c14a62e62d4ef809)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c14a62e62d4ef809)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c14a62e62d4ef809)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c14a62e62d4ef809)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c14a62e62d4ef809)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c14a62e62d4ef809)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c14a62e62d4ef809)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c14a62e62d4ef809)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c14a62e62d4ef809)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c14a62e62d4ef809)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c14a62e62d4ef809)]
    fn reference_c14a62e62d4ef809(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c14a62e62d4ef809"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c19f526be515d98a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C19F526BE515D98A,
        GROUP_NAME,
        "count_rust_reflectnonnegative_c19f526be515d98a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c19f526be515d98a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c19f526be515d98a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c19f526be515d98a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c19f526be515d98a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c19f526be515d98a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c19f526be515d98a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c19f526be515d98a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c19f526be515d98a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c19f526be515d98a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c19f526be515d98a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c19f526be515d98a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c19f526be515d98a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c19f526be515d98a)]
    fn rust_c19f526be515d98a(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c19f526be515d98a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c19f526be515d98a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C19F526BE515D98A,
        GROUP_NAME,
        "count_rust_reflectnonnegative_c19f526be515d98a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c19f526be515d98a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c19f526be515d98a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c19f526be515d98a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c19f526be515d98a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c19f526be515d98a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c19f526be515d98a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c19f526be515d98a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c19f526be515d98a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c19f526be515d98a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c19f526be515d98a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c19f526be515d98a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c19f526be515d98a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c19f526be515d98a)]
    fn reference_c19f526be515d98a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c19f526be515d98a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c218943d62bb2c0a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C218943D62BB2C0A, GROUP_NAME, "count_rust_zip_c218943d62bb2c0a")]
    #[bench::empty(args = (0usize), setup = setup_rust_c218943d62bb2c0a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c218943d62bb2c0a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c218943d62bb2c0a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c218943d62bb2c0a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c218943d62bb2c0a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c218943d62bb2c0a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c218943d62bb2c0a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c218943d62bb2c0a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c218943d62bb2c0a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c218943d62bb2c0a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c218943d62bb2c0a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c218943d62bb2c0a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c218943d62bb2c0a)]
    fn rust_c218943d62bb2c0a(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c218943d62bb2c0a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c218943d62bb2c0a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C218943D62BB2C0A,
        GROUP_NAME,
        "count_rust_zip_c218943d62bb2c0a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c218943d62bb2c0a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c218943d62bb2c0a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c218943d62bb2c0a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c218943d62bb2c0a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c218943d62bb2c0a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c218943d62bb2c0a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c218943d62bb2c0a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c218943d62bb2c0a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c218943d62bb2c0a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c218943d62bb2c0a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c218943d62bb2c0a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c218943d62bb2c0a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c218943d62bb2c0a)]
    fn reference_c218943d62bb2c0a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c218943d62bb2c0a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c27e813d6311bef3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C27E813D6311BEF3, GROUP_NAME, "count_rust_zip_c27e813d6311bef3")]
    #[bench::empty(args = (0usize), setup = setup_rust_c27e813d6311bef3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c27e813d6311bef3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c27e813d6311bef3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c27e813d6311bef3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c27e813d6311bef3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c27e813d6311bef3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c27e813d6311bef3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c27e813d6311bef3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c27e813d6311bef3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c27e813d6311bef3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c27e813d6311bef3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c27e813d6311bef3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c27e813d6311bef3)]
    fn rust_c27e813d6311bef3(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c27e813d6311bef3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c27e813d6311bef3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C27E813D6311BEF3,
        GROUP_NAME,
        "count_rust_zip_c27e813d6311bef3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c27e813d6311bef3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c27e813d6311bef3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c27e813d6311bef3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c27e813d6311bef3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c27e813d6311bef3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c27e813d6311bef3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c27e813d6311bef3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c27e813d6311bef3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c27e813d6311bef3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c27e813d6311bef3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c27e813d6311bef3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c27e813d6311bef3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c27e813d6311bef3)]
    fn reference_c27e813d6311bef3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c27e813d6311bef3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c341553c3556d2b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C341553C3556D2B4, GROUP_NAME, "count_rust_curve_c341553c3556d2b4")]
    #[bench::empty(args = (0usize), setup = setup_rust_c341553c3556d2b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c341553c3556d2b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c341553c3556d2b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c341553c3556d2b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c341553c3556d2b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c341553c3556d2b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c341553c3556d2b4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c341553c3556d2b4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c341553c3556d2b4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c341553c3556d2b4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c341553c3556d2b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c341553c3556d2b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c341553c3556d2b4)]
    fn rust_c341553c3556d2b4(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c341553c3556d2b4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c341553c3556d2b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C341553C3556D2B4,
        GROUP_NAME,
        "count_rust_curve_c341553c3556d2b4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c341553c3556d2b4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c341553c3556d2b4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c341553c3556d2b4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c341553c3556d2b4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c341553c3556d2b4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c341553c3556d2b4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c341553c3556d2b4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c341553c3556d2b4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c341553c3556d2b4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c341553c3556d2b4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c341553c3556d2b4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c341553c3556d2b4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c341553c3556d2b4)]
    fn reference_c341553c3556d2b4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c341553c3556d2b4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c697afbd3fbb999c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C697AFBD3FBB999C,
        GROUP_NAME,
        "count_rust_jest_source_map_c697afbd3fbb999c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c697afbd3fbb999c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c697afbd3fbb999c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c697afbd3fbb999c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c697afbd3fbb999c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c697afbd3fbb999c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c697afbd3fbb999c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c697afbd3fbb999c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c697afbd3fbb999c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c697afbd3fbb999c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c697afbd3fbb999c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c697afbd3fbb999c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c697afbd3fbb999c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c697afbd3fbb999c)]
    fn rust_c697afbd3fbb999c(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c697afbd3fbb999c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c697afbd3fbb999c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C697AFBD3FBB999C,
        GROUP_NAME,
        "count_rust_jest_source_map_c697afbd3fbb999c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c697afbd3fbb999c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c697afbd3fbb999c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c697afbd3fbb999c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c697afbd3fbb999c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c697afbd3fbb999c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c697afbd3fbb999c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c697afbd3fbb999c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c697afbd3fbb999c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c697afbd3fbb999c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c697afbd3fbb999c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c697afbd3fbb999c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c697afbd3fbb999c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c697afbd3fbb999c)]
    fn reference_c697afbd3fbb999c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c697afbd3fbb999c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cb3e2b48b5818253(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CB3E2B48B5818253,
        GROUP_NAME,
        "count_rust_reflecturl_cb3e2b48b5818253"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cb3e2b48b5818253)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cb3e2b48b5818253)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cb3e2b48b5818253)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cb3e2b48b5818253)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cb3e2b48b5818253)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cb3e2b48b5818253)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cb3e2b48b5818253)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cb3e2b48b5818253)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cb3e2b48b5818253)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cb3e2b48b5818253)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cb3e2b48b5818253)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cb3e2b48b5818253)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cb3e2b48b5818253)]
    fn rust_cb3e2b48b5818253(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cb3e2b48b5818253"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cb3e2b48b5818253(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CB3E2B48B5818253,
        GROUP_NAME,
        "count_rust_reflecturl_cb3e2b48b5818253"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cb3e2b48b5818253)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cb3e2b48b5818253)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cb3e2b48b5818253)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cb3e2b48b5818253)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cb3e2b48b5818253)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cb3e2b48b5818253)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cb3e2b48b5818253)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cb3e2b48b5818253)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cb3e2b48b5818253)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cb3e2b48b5818253)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cb3e2b48b5818253)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cb3e2b48b5818253)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cb3e2b48b5818253)]
    fn reference_cb3e2b48b5818253(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cb3e2b48b5818253"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cba7cc1a178bad6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CBA7CC1A178BAD6A, GROUP_NAME, "count_rust_yyy_cba7cc1a178bad6a")]
    #[bench::empty(args = (0usize), setup = setup_rust_cba7cc1a178bad6a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cba7cc1a178bad6a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cba7cc1a178bad6a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cba7cc1a178bad6a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cba7cc1a178bad6a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cba7cc1a178bad6a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cba7cc1a178bad6a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cba7cc1a178bad6a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cba7cc1a178bad6a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cba7cc1a178bad6a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cba7cc1a178bad6a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cba7cc1a178bad6a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cba7cc1a178bad6a)]
    fn rust_cba7cc1a178bad6a(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cba7cc1a178bad6a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cba7cc1a178bad6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CBA7CC1A178BAD6A,
        GROUP_NAME,
        "count_rust_yyy_cba7cc1a178bad6a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cba7cc1a178bad6a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cba7cc1a178bad6a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cba7cc1a178bad6a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cba7cc1a178bad6a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cba7cc1a178bad6a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cba7cc1a178bad6a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cba7cc1a178bad6a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cba7cc1a178bad6a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cba7cc1a178bad6a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cba7cc1a178bad6a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cba7cc1a178bad6a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cba7cc1a178bad6a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cba7cc1a178bad6a)]
    fn reference_cba7cc1a178bad6a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cba7cc1a178bad6a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ccb37d7fb3898e59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CCB37D7FB3898E59,
        GROUP_NAME,
        "count_rust_num_dir_lights_ccb37d7fb3898e59"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ccb37d7fb3898e59)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ccb37d7fb3898e59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ccb37d7fb3898e59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ccb37d7fb3898e59)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ccb37d7fb3898e59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ccb37d7fb3898e59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ccb37d7fb3898e59)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ccb37d7fb3898e59)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ccb37d7fb3898e59)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ccb37d7fb3898e59)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ccb37d7fb3898e59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ccb37d7fb3898e59)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ccb37d7fb3898e59)]
    fn rust_ccb37d7fb3898e59(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ccb37d7fb3898e59"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ccb37d7fb3898e59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CCB37D7FB3898E59,
        GROUP_NAME,
        "count_rust_num_dir_lights_ccb37d7fb3898e59"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ccb37d7fb3898e59)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ccb37d7fb3898e59)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ccb37d7fb3898e59)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ccb37d7fb3898e59)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ccb37d7fb3898e59)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ccb37d7fb3898e59)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ccb37d7fb3898e59)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ccb37d7fb3898e59)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ccb37d7fb3898e59)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ccb37d7fb3898e59)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ccb37d7fb3898e59)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ccb37d7fb3898e59)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ccb37d7fb3898e59)]
    fn reference_ccb37d7fb3898e59(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ccb37d7fb3898e59"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cccc1bebce6ea87c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CCCC1BEBCE6EA87C,
        GROUP_NAME,
        "count_rust_hmrmoduledata_cccc1bebce6ea87c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cccc1bebce6ea87c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cccc1bebce6ea87c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cccc1bebce6ea87c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cccc1bebce6ea87c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cccc1bebce6ea87c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cccc1bebce6ea87c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cccc1bebce6ea87c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cccc1bebce6ea87c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cccc1bebce6ea87c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cccc1bebce6ea87c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cccc1bebce6ea87c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cccc1bebce6ea87c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cccc1bebce6ea87c)]
    fn rust_cccc1bebce6ea87c(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cccc1bebce6ea87c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cccc1bebce6ea87c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CCCC1BEBCE6EA87C,
        GROUP_NAME,
        "count_rust_hmrmoduledata_cccc1bebce6ea87c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cccc1bebce6ea87c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cccc1bebce6ea87c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cccc1bebce6ea87c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cccc1bebce6ea87c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cccc1bebce6ea87c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cccc1bebce6ea87c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cccc1bebce6ea87c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cccc1bebce6ea87c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cccc1bebce6ea87c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cccc1bebce6ea87c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cccc1bebce6ea87c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cccc1bebce6ea87c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cccc1bebce6ea87c)]
    fn reference_cccc1bebce6ea87c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cccc1bebce6ea87c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ce1b0c5486aed1e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CE1B0C5486AED1E9,
        GROUP_NAME,
        "count_rust_ensurechunkhandlers_ce1b0c5486aed1e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ce1b0c5486aed1e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ce1b0c5486aed1e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ce1b0c5486aed1e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ce1b0c5486aed1e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ce1b0c5486aed1e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ce1b0c5486aed1e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ce1b0c5486aed1e9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ce1b0c5486aed1e9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ce1b0c5486aed1e9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ce1b0c5486aed1e9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ce1b0c5486aed1e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ce1b0c5486aed1e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ce1b0c5486aed1e9)]
    fn rust_ce1b0c5486aed1e9(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ce1b0c5486aed1e9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ce1b0c5486aed1e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CE1B0C5486AED1E9,
        GROUP_NAME,
        "count_rust_ensurechunkhandlers_ce1b0c5486aed1e9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ce1b0c5486aed1e9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ce1b0c5486aed1e9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ce1b0c5486aed1e9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ce1b0c5486aed1e9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ce1b0c5486aed1e9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ce1b0c5486aed1e9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ce1b0c5486aed1e9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ce1b0c5486aed1e9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ce1b0c5486aed1e9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ce1b0c5486aed1e9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ce1b0c5486aed1e9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ce1b0c5486aed1e9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ce1b0c5486aed1e9)]
    fn reference_ce1b0c5486aed1e9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ce1b0c5486aed1e9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf720261acc293ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CF720261ACC293ED,
        GROUP_NAME,
        "count_rust_doctype_html_cf720261acc293ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cf720261acc293ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf720261acc293ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf720261acc293ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf720261acc293ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf720261acc293ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf720261acc293ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf720261acc293ed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf720261acc293ed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf720261acc293ed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf720261acc293ed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf720261acc293ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf720261acc293ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf720261acc293ed)]
    fn rust_cf720261acc293ed(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf720261acc293ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf720261acc293ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF720261ACC293ED,
        GROUP_NAME,
        "count_rust_doctype_html_cf720261acc293ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf720261acc293ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf720261acc293ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf720261acc293ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf720261acc293ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf720261acc293ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf720261acc293ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf720261acc293ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf720261acc293ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf720261acc293ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf720261acc293ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf720261acc293ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf720261acc293ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf720261acc293ed)]
    fn reference_cf720261acc293ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf720261acc293ed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d1b1b8fefb2ffd29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D1B1B8FEFB2FFD29,
        GROUP_NAME,
        "count_rust_hmrdownloadmanifest_d1b1b8fefb2ffd29"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d1b1b8fefb2ffd29)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d1b1b8fefb2ffd29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d1b1b8fefb2ffd29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d1b1b8fefb2ffd29)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d1b1b8fefb2ffd29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d1b1b8fefb2ffd29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d1b1b8fefb2ffd29)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d1b1b8fefb2ffd29)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d1b1b8fefb2ffd29)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d1b1b8fefb2ffd29)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d1b1b8fefb2ffd29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d1b1b8fefb2ffd29)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d1b1b8fefb2ffd29)]
    fn rust_d1b1b8fefb2ffd29(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d1b1b8fefb2ffd29"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d1b1b8fefb2ffd29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D1B1B8FEFB2FFD29,
        GROUP_NAME,
        "count_rust_hmrdownloadmanifest_d1b1b8fefb2ffd29"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d1b1b8fefb2ffd29)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d1b1b8fefb2ffd29)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d1b1b8fefb2ffd29)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d1b1b8fefb2ffd29)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d1b1b8fefb2ffd29)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d1b1b8fefb2ffd29)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d1b1b8fefb2ffd29)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d1b1b8fefb2ffd29)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d1b1b8fefb2ffd29)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d1b1b8fefb2ffd29)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d1b1b8fefb2ffd29)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d1b1b8fefb2ffd29)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d1b1b8fefb2ffd29)]
    fn reference_d1b1b8fefb2ffd29(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d1b1b8fefb2ffd29"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d2d43f2cbd6ae81c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D2D43F2CBD6AE81C,
        GROUP_NAME,
        "count_rust_num_clipping_planes_d2d43f2cbd6ae81c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d2d43f2cbd6ae81c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d2d43f2cbd6ae81c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d2d43f2cbd6ae81c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d2d43f2cbd6ae81c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d2d43f2cbd6ae81c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d2d43f2cbd6ae81c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d2d43f2cbd6ae81c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d2d43f2cbd6ae81c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d2d43f2cbd6ae81c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d2d43f2cbd6ae81c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d2d43f2cbd6ae81c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d2d43f2cbd6ae81c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d2d43f2cbd6ae81c)]
    fn rust_d2d43f2cbd6ae81c(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d2d43f2cbd6ae81c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d2d43f2cbd6ae81c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D2D43F2CBD6AE81C,
        GROUP_NAME,
        "count_rust_num_clipping_planes_d2d43f2cbd6ae81c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d2d43f2cbd6ae81c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d2d43f2cbd6ae81c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d2d43f2cbd6ae81c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d2d43f2cbd6ae81c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d2d43f2cbd6ae81c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d2d43f2cbd6ae81c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d2d43f2cbd6ae81c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d2d43f2cbd6ae81c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d2d43f2cbd6ae81c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d2d43f2cbd6ae81c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d2d43f2cbd6ae81c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d2d43f2cbd6ae81c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d2d43f2cbd6ae81c)]
    fn reference_d2d43f2cbd6ae81c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d2d43f2cbd6ae81c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d307b21a1b5bb66f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D307B21A1B5BB66F, GROUP_NAME, "count_rust_xxx_d307b21a1b5bb66f")]
    #[bench::empty(args = (0usize), setup = setup_rust_d307b21a1b5bb66f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d307b21a1b5bb66f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d307b21a1b5bb66f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d307b21a1b5bb66f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d307b21a1b5bb66f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d307b21a1b5bb66f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d307b21a1b5bb66f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d307b21a1b5bb66f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d307b21a1b5bb66f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d307b21a1b5bb66f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d307b21a1b5bb66f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d307b21a1b5bb66f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d307b21a1b5bb66f)]
    fn rust_d307b21a1b5bb66f(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d307b21a1b5bb66f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d307b21a1b5bb66f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D307B21A1B5BB66F,
        GROUP_NAME,
        "count_rust_xxx_d307b21a1b5bb66f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d307b21a1b5bb66f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d307b21a1b5bb66f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d307b21a1b5bb66f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d307b21a1b5bb66f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d307b21a1b5bb66f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d307b21a1b5bb66f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d307b21a1b5bb66f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d307b21a1b5bb66f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d307b21a1b5bb66f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d307b21a1b5bb66f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d307b21a1b5bb66f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d307b21a1b5bb66f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d307b21a1b5bb66f)]
    fn reference_d307b21a1b5bb66f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d307b21a1b5bb66f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d39203d11b30050e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D39203D11B30050E,
        GROUP_NAME,
        "count_rust_num_rect_area_lights_d39203d11b30050e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d39203d11b30050e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d39203d11b30050e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d39203d11b30050e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d39203d11b30050e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d39203d11b30050e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d39203d11b30050e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d39203d11b30050e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d39203d11b30050e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d39203d11b30050e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d39203d11b30050e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d39203d11b30050e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d39203d11b30050e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d39203d11b30050e)]
    fn rust_d39203d11b30050e(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d39203d11b30050e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d39203d11b30050e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D39203D11B30050E,
        GROUP_NAME,
        "count_rust_num_rect_area_lights_d39203d11b30050e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d39203d11b30050e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d39203d11b30050e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d39203d11b30050e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d39203d11b30050e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d39203d11b30050e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d39203d11b30050e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d39203d11b30050e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d39203d11b30050e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d39203d11b30050e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d39203d11b30050e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d39203d11b30050e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d39203d11b30050e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d39203d11b30050e)]
    fn reference_d39203d11b30050e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d39203d11b30050e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d40a5f8a0de9d45f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D40A5F8A0DE9D45F,
        GROUP_NAME,
        "count_rust_installedchunks_d40a5f8a0de9d45f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d40a5f8a0de9d45f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d40a5f8a0de9d45f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d40a5f8a0de9d45f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d40a5f8a0de9d45f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d40a5f8a0de9d45f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d40a5f8a0de9d45f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d40a5f8a0de9d45f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d40a5f8a0de9d45f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d40a5f8a0de9d45f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d40a5f8a0de9d45f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d40a5f8a0de9d45f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d40a5f8a0de9d45f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d40a5f8a0de9d45f)]
    fn rust_d40a5f8a0de9d45f(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d40a5f8a0de9d45f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d40a5f8a0de9d45f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D40A5F8A0DE9D45F,
        GROUP_NAME,
        "count_rust_installedchunks_d40a5f8a0de9d45f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d40a5f8a0de9d45f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d40a5f8a0de9d45f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d40a5f8a0de9d45f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d40a5f8a0de9d45f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d40a5f8a0de9d45f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d40a5f8a0de9d45f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d40a5f8a0de9d45f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d40a5f8a0de9d45f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d40a5f8a0de9d45f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d40a5f8a0de9d45f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d40a5f8a0de9d45f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d40a5f8a0de9d45f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d40a5f8a0de9d45f)]
    fn reference_d40a5f8a0de9d45f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d40a5f8a0de9d45f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d4e18cdefabe7d06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D4E18CDEFABE7D06,
        GROUP_NAME,
        "count_rust_jest_environment_node_d4e18cdefabe7d06"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d4e18cdefabe7d06)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d4e18cdefabe7d06)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d4e18cdefabe7d06)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d4e18cdefabe7d06)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d4e18cdefabe7d06)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d4e18cdefabe7d06)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d4e18cdefabe7d06)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d4e18cdefabe7d06)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d4e18cdefabe7d06)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d4e18cdefabe7d06)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d4e18cdefabe7d06)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d4e18cdefabe7d06)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d4e18cdefabe7d06)]
    fn rust_d4e18cdefabe7d06(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d4e18cdefabe7d06"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d4e18cdefabe7d06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D4E18CDEFABE7D06,
        GROUP_NAME,
        "count_rust_jest_environment_node_d4e18cdefabe7d06"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d4e18cdefabe7d06)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d4e18cdefabe7d06)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d4e18cdefabe7d06)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d4e18cdefabe7d06)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d4e18cdefabe7d06)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d4e18cdefabe7d06)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d4e18cdefabe7d06)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d4e18cdefabe7d06)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d4e18cdefabe7d06)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d4e18cdefabe7d06)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d4e18cdefabe7d06)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d4e18cdefabe7d06)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d4e18cdefabe7d06)]
    fn reference_d4e18cdefabe7d06(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d4e18cdefabe7d06"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d4e8f98928bd6d7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D4E8F98928BD6D7A,
        GROUP_NAME,
        "count_rust_node_version_d4e8f98928bd6d7a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d4e8f98928bd6d7a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d4e8f98928bd6d7a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d4e8f98928bd6d7a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d4e8f98928bd6d7a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d4e8f98928bd6d7a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d4e8f98928bd6d7a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d4e8f98928bd6d7a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d4e8f98928bd6d7a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d4e8f98928bd6d7a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d4e8f98928bd6d7a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d4e8f98928bd6d7a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d4e8f98928bd6d7a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d4e8f98928bd6d7a)]
    fn rust_d4e8f98928bd6d7a(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d4e8f98928bd6d7a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d4e8f98928bd6d7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D4E8F98928BD6D7A,
        GROUP_NAME,
        "count_rust_node_version_d4e8f98928bd6d7a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d4e8f98928bd6d7a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d4e8f98928bd6d7a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d4e8f98928bd6d7a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d4e8f98928bd6d7a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d4e8f98928bd6d7a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d4e8f98928bd6d7a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d4e8f98928bd6d7a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d4e8f98928bd6d7a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d4e8f98928bd6d7a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d4e8f98928bd6d7a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d4e8f98928bd6d7a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d4e8f98928bd6d7a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d4e8f98928bd6d7a)]
    fn reference_d4e8f98928bd6d7a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d4e8f98928bd6d7a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d50a9617d88885e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D50A9617D88885E5,
        GROUP_NAME,
        "count_rust_pattern_d50a9617d88885e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d50a9617d88885e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d50a9617d88885e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d50a9617d88885e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d50a9617d88885e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d50a9617d88885e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d50a9617d88885e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d50a9617d88885e5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d50a9617d88885e5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d50a9617d88885e5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d50a9617d88885e5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d50a9617d88885e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d50a9617d88885e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d50a9617d88885e5)]
    fn rust_d50a9617d88885e5(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d50a9617d88885e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d50a9617d88885e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D50A9617D88885E5,
        GROUP_NAME,
        "count_rust_pattern_d50a9617d88885e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d50a9617d88885e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d50a9617d88885e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d50a9617d88885e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d50a9617d88885e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d50a9617d88885e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d50a9617d88885e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d50a9617d88885e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d50a9617d88885e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d50a9617d88885e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d50a9617d88885e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d50a9617d88885e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d50a9617d88885e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d50a9617d88885e5)]
    fn reference_d50a9617d88885e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d50a9617d88885e5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d51c808274cfb639(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D51C808274CFB639, GROUP_NAME, "count_rust_map_d51c808274cfb639")]
    #[bench::empty(args = (0usize), setup = setup_rust_d51c808274cfb639)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d51c808274cfb639)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d51c808274cfb639)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d51c808274cfb639)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d51c808274cfb639)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d51c808274cfb639)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d51c808274cfb639)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d51c808274cfb639)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d51c808274cfb639)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d51c808274cfb639)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d51c808274cfb639)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d51c808274cfb639)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d51c808274cfb639)]
    fn rust_d51c808274cfb639(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d51c808274cfb639"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d51c808274cfb639(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D51C808274CFB639,
        GROUP_NAME,
        "count_rust_map_d51c808274cfb639"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d51c808274cfb639)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d51c808274cfb639)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d51c808274cfb639)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d51c808274cfb639)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d51c808274cfb639)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d51c808274cfb639)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d51c808274cfb639)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d51c808274cfb639)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d51c808274cfb639)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d51c808274cfb639)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d51c808274cfb639)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d51c808274cfb639)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d51c808274cfb639)]
    fn reference_d51c808274cfb639(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d51c808274cfb639"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d5b83128296411dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D5B83128296411DD,
        GROUP_NAME,
        "count_rust_css_import_global_module_d5b83128296411dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d5b83128296411dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d5b83128296411dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d5b83128296411dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d5b83128296411dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d5b83128296411dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d5b83128296411dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d5b83128296411dd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d5b83128296411dd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d5b83128296411dd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d5b83128296411dd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d5b83128296411dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d5b83128296411dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d5b83128296411dd)]
    fn rust_d5b83128296411dd(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d5b83128296411dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d5b83128296411dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D5B83128296411DD,
        GROUP_NAME,
        "count_rust_css_import_global_module_d5b83128296411dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d5b83128296411dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d5b83128296411dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d5b83128296411dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d5b83128296411dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d5b83128296411dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d5b83128296411dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d5b83128296411dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d5b83128296411dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d5b83128296411dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d5b83128296411dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d5b83128296411dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d5b83128296411dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d5b83128296411dd)]
    fn reference_d5b83128296411dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d5b83128296411dd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d60636e16a853ce2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D60636E16A853CE2, GROUP_NAME, "count_rust_fs_d60636e16a853ce2")]
    #[bench::empty(args = (0usize), setup = setup_rust_d60636e16a853ce2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d60636e16a853ce2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d60636e16a853ce2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d60636e16a853ce2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d60636e16a853ce2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d60636e16a853ce2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d60636e16a853ce2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d60636e16a853ce2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d60636e16a853ce2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d60636e16a853ce2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d60636e16a853ce2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d60636e16a853ce2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d60636e16a853ce2)]
    fn rust_d60636e16a853ce2(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d60636e16a853ce2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d60636e16a853ce2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D60636E16A853CE2,
        GROUP_NAME,
        "count_rust_fs_d60636e16a853ce2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d60636e16a853ce2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d60636e16a853ce2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d60636e16a853ce2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d60636e16a853ce2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d60636e16a853ce2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d60636e16a853ce2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d60636e16a853ce2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d60636e16a853ce2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d60636e16a853ce2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d60636e16a853ce2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d60636e16a853ce2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d60636e16a853ce2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d60636e16a853ce2)]
    fn reference_d60636e16a853ce2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d60636e16a853ce2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d6a50ae5c26199a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D6A50AE5C26199A3,
        GROUP_NAME,
        "count_rust_braces_d6a50ae5c26199a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d6a50ae5c26199a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d6a50ae5c26199a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d6a50ae5c26199a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d6a50ae5c26199a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d6a50ae5c26199a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d6a50ae5c26199a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d6a50ae5c26199a3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d6a50ae5c26199a3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d6a50ae5c26199a3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d6a50ae5c26199a3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d6a50ae5c26199a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d6a50ae5c26199a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d6a50ae5c26199a3)]
    fn rust_d6a50ae5c26199a3(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d6a50ae5c26199a3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d6a50ae5c26199a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D6A50AE5C26199A3,
        GROUP_NAME,
        "count_rust_braces_d6a50ae5c26199a3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d6a50ae5c26199a3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d6a50ae5c26199a3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d6a50ae5c26199a3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d6a50ae5c26199a3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d6a50ae5c26199a3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d6a50ae5c26199a3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d6a50ae5c26199a3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d6a50ae5c26199a3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d6a50ae5c26199a3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d6a50ae5c26199a3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d6a50ae5c26199a3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d6a50ae5c26199a3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d6a50ae5c26199a3)]
    fn reference_d6a50ae5c26199a3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d6a50ae5c26199a3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d7b9bae37a50effe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D7B9BAE37A50EFFE,
        GROUP_NAME,
        "count_rust_num_point_lights_d7b9bae37a50effe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d7b9bae37a50effe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d7b9bae37a50effe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d7b9bae37a50effe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d7b9bae37a50effe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d7b9bae37a50effe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d7b9bae37a50effe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d7b9bae37a50effe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d7b9bae37a50effe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d7b9bae37a50effe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d7b9bae37a50effe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d7b9bae37a50effe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d7b9bae37a50effe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d7b9bae37a50effe)]
    fn rust_d7b9bae37a50effe(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d7b9bae37a50effe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d7b9bae37a50effe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D7B9BAE37A50EFFE,
        GROUP_NAME,
        "count_rust_num_point_lights_d7b9bae37a50effe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d7b9bae37a50effe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d7b9bae37a50effe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d7b9bae37a50effe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d7b9bae37a50effe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d7b9bae37a50effe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d7b9bae37a50effe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d7b9bae37a50effe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d7b9bae37a50effe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d7b9bae37a50effe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d7b9bae37a50effe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d7b9bae37a50effe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d7b9bae37a50effe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d7b9bae37a50effe)]
    fn reference_d7b9bae37a50effe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d7b9bae37a50effe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d8311f3bb15f15bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D8311F3BB15F15BB,
        GROUP_NAME,
        "count_rust_num_spot_light_maps_d8311f3bb15f15bb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d8311f3bb15f15bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d8311f3bb15f15bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d8311f3bb15f15bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d8311f3bb15f15bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d8311f3bb15f15bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d8311f3bb15f15bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d8311f3bb15f15bb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d8311f3bb15f15bb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d8311f3bb15f15bb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d8311f3bb15f15bb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d8311f3bb15f15bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d8311f3bb15f15bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d8311f3bb15f15bb)]
    fn rust_d8311f3bb15f15bb(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d8311f3bb15f15bb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d8311f3bb15f15bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D8311F3BB15F15BB,
        GROUP_NAME,
        "count_rust_num_spot_light_maps_d8311f3bb15f15bb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d8311f3bb15f15bb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d8311f3bb15f15bb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d8311f3bb15f15bb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d8311f3bb15f15bb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d8311f3bb15f15bb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d8311f3bb15f15bb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d8311f3bb15f15bb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d8311f3bb15f15bb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d8311f3bb15f15bb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d8311f3bb15f15bb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d8311f3bb15f15bb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d8311f3bb15f15bb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d8311f3bb15f15bb)]
    fn reference_d8311f3bb15f15bb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d8311f3bb15f15bb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d93cb6c916eaa53a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D93CB6C916EAA53A,
        GROUP_NAME,
        "count_rust_deprecated_in_eslint_d93cb6c916eaa53a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d93cb6c916eaa53a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d93cb6c916eaa53a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d93cb6c916eaa53a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d93cb6c916eaa53a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d93cb6c916eaa53a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d93cb6c916eaa53a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d93cb6c916eaa53a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d93cb6c916eaa53a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d93cb6c916eaa53a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d93cb6c916eaa53a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d93cb6c916eaa53a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d93cb6c916eaa53a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d93cb6c916eaa53a)]
    fn rust_d93cb6c916eaa53a(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d93cb6c916eaa53a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d93cb6c916eaa53a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D93CB6C916EAA53A,
        GROUP_NAME,
        "count_rust_deprecated_in_eslint_d93cb6c916eaa53a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d93cb6c916eaa53a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d93cb6c916eaa53a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d93cb6c916eaa53a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d93cb6c916eaa53a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d93cb6c916eaa53a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d93cb6c916eaa53a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d93cb6c916eaa53a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d93cb6c916eaa53a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d93cb6c916eaa53a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d93cb6c916eaa53a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d93cb6c916eaa53a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d93cb6c916eaa53a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d93cb6c916eaa53a)]
    fn reference_d93cb6c916eaa53a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d93cb6c916eaa53a"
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
                criterion::BenchmarkId::new(RUST_B788EF85327FAC70.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b788ef85327fac70(regime);
                    bencher.iter(|| rust_b788ef85327fac70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B788EF85327FAC70.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b788ef85327fac70(regime);
                    bencher.iter(|| reference_b788ef85327fac70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B7CC1D6B98B842EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b7cc1d6b98b842ee(regime);
                    bencher.iter(|| rust_b7cc1d6b98b842ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B7CC1D6B98B842EE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b7cc1d6b98b842ee(regime);
                    bencher.iter(|| reference_b7cc1d6b98b842ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B84F998FCA4CC7D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b84f998fca4cc7d6(regime);
                    bencher.iter(|| rust_b84f998fca4cc7d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B84F998FCA4CC7D6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b84f998fca4cc7d6(regime);
                    bencher.iter(|| reference_b84f998fca4cc7d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BB95D22875BB140D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bb95d22875bb140d(regime);
                    bencher.iter(|| rust_bb95d22875bb140d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BB95D22875BB140D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bb95d22875bb140d(regime);
                    bencher.iter(|| reference_bb95d22875bb140d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C1188832778DA1E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c1188832778da1e3(regime);
                    bencher.iter(|| rust_c1188832778da1e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C1188832778DA1E3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c1188832778da1e3(regime);
                    bencher.iter(|| reference_c1188832778da1e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C14A62E62D4EF809.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c14a62e62d4ef809(regime);
                    bencher.iter(|| rust_c14a62e62d4ef809(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C14A62E62D4EF809.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c14a62e62d4ef809(regime);
                    bencher.iter(|| reference_c14a62e62d4ef809(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C19F526BE515D98A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c19f526be515d98a(regime);
                    bencher.iter(|| rust_c19f526be515d98a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C19F526BE515D98A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c19f526be515d98a(regime);
                    bencher.iter(|| reference_c19f526be515d98a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C218943D62BB2C0A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c218943d62bb2c0a(regime);
                    bencher.iter(|| rust_c218943d62bb2c0a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C218943D62BB2C0A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c218943d62bb2c0a(regime);
                    bencher.iter(|| reference_c218943d62bb2c0a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C27E813D6311BEF3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c27e813d6311bef3(regime);
                    bencher.iter(|| rust_c27e813d6311bef3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C27E813D6311BEF3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c27e813d6311bef3(regime);
                    bencher.iter(|| reference_c27e813d6311bef3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C341553C3556D2B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c341553c3556d2b4(regime);
                    bencher.iter(|| rust_c341553c3556d2b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C341553C3556D2B4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c341553c3556d2b4(regime);
                    bencher.iter(|| reference_c341553c3556d2b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C697AFBD3FBB999C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c697afbd3fbb999c(regime);
                    bencher.iter(|| rust_c697afbd3fbb999c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C697AFBD3FBB999C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c697afbd3fbb999c(regime);
                    bencher.iter(|| reference_c697afbd3fbb999c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CB3E2B48B5818253.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cb3e2b48b5818253(regime);
                    bencher.iter(|| rust_cb3e2b48b5818253(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CB3E2B48B5818253.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cb3e2b48b5818253(regime);
                    bencher.iter(|| reference_cb3e2b48b5818253(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CBA7CC1A178BAD6A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cba7cc1a178bad6a(regime);
                    bencher.iter(|| rust_cba7cc1a178bad6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CBA7CC1A178BAD6A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cba7cc1a178bad6a(regime);
                    bencher.iter(|| reference_cba7cc1a178bad6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CCB37D7FB3898E59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ccb37d7fb3898e59(regime);
                    bencher.iter(|| rust_ccb37d7fb3898e59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CCB37D7FB3898E59.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ccb37d7fb3898e59(regime);
                    bencher.iter(|| reference_ccb37d7fb3898e59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CCCC1BEBCE6EA87C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cccc1bebce6ea87c(regime);
                    bencher.iter(|| rust_cccc1bebce6ea87c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CCCC1BEBCE6EA87C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cccc1bebce6ea87c(regime);
                    bencher.iter(|| reference_cccc1bebce6ea87c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CE1B0C5486AED1E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ce1b0c5486aed1e9(regime);
                    bencher.iter(|| rust_ce1b0c5486aed1e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CE1B0C5486AED1E9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ce1b0c5486aed1e9(regime);
                    bencher.iter(|| reference_ce1b0c5486aed1e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF720261ACC293ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf720261acc293ed(regime);
                    bencher.iter(|| rust_cf720261acc293ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF720261ACC293ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf720261acc293ed(regime);
                    bencher.iter(|| reference_cf720261acc293ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D1B1B8FEFB2FFD29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d1b1b8fefb2ffd29(regime);
                    bencher.iter(|| rust_d1b1b8fefb2ffd29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D1B1B8FEFB2FFD29.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d1b1b8fefb2ffd29(regime);
                    bencher.iter(|| reference_d1b1b8fefb2ffd29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D2D43F2CBD6AE81C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d2d43f2cbd6ae81c(regime);
                    bencher.iter(|| rust_d2d43f2cbd6ae81c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D2D43F2CBD6AE81C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d2d43f2cbd6ae81c(regime);
                    bencher.iter(|| reference_d2d43f2cbd6ae81c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D307B21A1B5BB66F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d307b21a1b5bb66f(regime);
                    bencher.iter(|| rust_d307b21a1b5bb66f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D307B21A1B5BB66F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d307b21a1b5bb66f(regime);
                    bencher.iter(|| reference_d307b21a1b5bb66f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D39203D11B30050E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d39203d11b30050e(regime);
                    bencher.iter(|| rust_d39203d11b30050e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D39203D11B30050E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d39203d11b30050e(regime);
                    bencher.iter(|| reference_d39203d11b30050e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D40A5F8A0DE9D45F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d40a5f8a0de9d45f(regime);
                    bencher.iter(|| rust_d40a5f8a0de9d45f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D40A5F8A0DE9D45F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d40a5f8a0de9d45f(regime);
                    bencher.iter(|| reference_d40a5f8a0de9d45f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D4E18CDEFABE7D06.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d4e18cdefabe7d06(regime);
                    bencher.iter(|| rust_d4e18cdefabe7d06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D4E18CDEFABE7D06.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d4e18cdefabe7d06(regime);
                    bencher.iter(|| reference_d4e18cdefabe7d06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D4E8F98928BD6D7A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d4e8f98928bd6d7a(regime);
                    bencher.iter(|| rust_d4e8f98928bd6d7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D4E8F98928BD6D7A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d4e8f98928bd6d7a(regime);
                    bencher.iter(|| reference_d4e8f98928bd6d7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D50A9617D88885E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d50a9617d88885e5(regime);
                    bencher.iter(|| rust_d50a9617d88885e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D50A9617D88885E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d50a9617d88885e5(regime);
                    bencher.iter(|| reference_d50a9617d88885e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D51C808274CFB639.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d51c808274cfb639(regime);
                    bencher.iter(|| rust_d51c808274cfb639(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D51C808274CFB639.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d51c808274cfb639(regime);
                    bencher.iter(|| reference_d51c808274cfb639(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D5B83128296411DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d5b83128296411dd(regime);
                    bencher.iter(|| rust_d5b83128296411dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D5B83128296411DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d5b83128296411dd(regime);
                    bencher.iter(|| reference_d5b83128296411dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D60636E16A853CE2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d60636e16a853ce2(regime);
                    bencher.iter(|| rust_d60636e16a853ce2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D60636E16A853CE2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d60636e16a853ce2(regime);
                    bencher.iter(|| reference_d60636e16a853ce2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D6A50AE5C26199A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d6a50ae5c26199a3(regime);
                    bencher.iter(|| rust_d6a50ae5c26199a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D6A50AE5C26199A3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d6a50ae5c26199a3(regime);
                    bencher.iter(|| reference_d6a50ae5c26199a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D7B9BAE37A50EFFE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d7b9bae37a50effe(regime);
                    bencher.iter(|| rust_d7b9bae37a50effe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D7B9BAE37A50EFFE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d7b9bae37a50effe(regime);
                    bencher.iter(|| reference_d7b9bae37a50effe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D8311F3BB15F15BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d8311f3bb15f15bb(regime);
                    bencher.iter(|| rust_d8311f3bb15f15bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D8311F3BB15F15BB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d8311f3bb15f15bb(regime);
                    bencher.iter(|| reference_d8311f3bb15f15bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D93CB6C916EAA53A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d93cb6c916eaa53a(regime);
                    bencher.iter(|| rust_d93cb6c916eaa53a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D93CB6C916EAA53A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d93cb6c916eaa53a(regime);
                    bencher.iter(|| reference_d93cb6c916eaa53a(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_B788EF85327FAC70 , REFERENCE_B788EF85327FAC70 , RUST_B7CC1D6B98B842EE , REFERENCE_B7CC1D6B98B842EE , RUST_B84F998FCA4CC7D6 , REFERENCE_B84F998FCA4CC7D6 , RUST_BB95D22875BB140D , REFERENCE_BB95D22875BB140D , RUST_C1188832778DA1E3 , REFERENCE_C1188832778DA1E3 , RUST_C14A62E62D4EF809 , REFERENCE_C14A62E62D4EF809 , RUST_C19F526BE515D98A , REFERENCE_C19F526BE515D98A , RUST_C218943D62BB2C0A , REFERENCE_C218943D62BB2C0A , RUST_C27E813D6311BEF3 , REFERENCE_C27E813D6311BEF3 , RUST_C341553C3556D2B4 , REFERENCE_C341553C3556D2B4 , RUST_C697AFBD3FBB999C , REFERENCE_C697AFBD3FBB999C , RUST_CB3E2B48B5818253 , REFERENCE_CB3E2B48B5818253 , RUST_CBA7CC1A178BAD6A , REFERENCE_CBA7CC1A178BAD6A , RUST_CCB37D7FB3898E59 , REFERENCE_CCB37D7FB3898E59 , RUST_CCCC1BEBCE6EA87C , REFERENCE_CCCC1BEBCE6EA87C , RUST_CE1B0C5486AED1E9 , REFERENCE_CE1B0C5486AED1E9 , RUST_CF720261ACC293ED , REFERENCE_CF720261ACC293ED , RUST_D1B1B8FEFB2FFD29 , REFERENCE_D1B1B8FEFB2FFD29 , RUST_D2D43F2CBD6AE81C , REFERENCE_D2D43F2CBD6AE81C , RUST_D307B21A1B5BB66F , REFERENCE_D307B21A1B5BB66F , RUST_D39203D11B30050E , REFERENCE_D39203D11B30050E , RUST_D40A5F8A0DE9D45F , REFERENCE_D40A5F8A0DE9D45F , RUST_D4E18CDEFABE7D06 , REFERENCE_D4E18CDEFABE7D06 , RUST_D4E8F98928BD6D7A , REFERENCE_D4E8F98928BD6D7A , RUST_D50A9617D88885E5 , REFERENCE_D50A9617D88885E5 , RUST_D51C808274CFB639 , REFERENCE_D51C808274CFB639 , RUST_D5B83128296411DD , REFERENCE_D5B83128296411DD , RUST_D60636E16A853CE2 , REFERENCE_D60636E16A853CE2 , RUST_D6A50AE5C26199A3 , REFERENCE_D6A50AE5C26199A3 , RUST_D7B9BAE37A50EFFE , REFERENCE_D7B9BAE37A50EFFE , RUST_D8311F3BB15F15BB , REFERENCE_D8311F3BB15F15BB , RUST_D93CB6C916EAA53A , REFERENCE_D93CB6C916EAA53A] , } , } ,);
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
