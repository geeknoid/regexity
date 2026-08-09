//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_literal_ascii_001";
regexity::regex!(Native0, "mat3", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "mat3", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "mat2", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "mat2", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "\\/\\.well-known", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\/\\.well-known", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\{ci\\}", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\{ci\\}", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\{\\}", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\{\\}", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\.astro\\?", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\.astro\\?", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\$ReadOnlyMap", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\$ReadOnlyMap", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "shiki", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "shiki", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "url\\(", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "url\\(", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "int", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "int", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "prettier master", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "prettier master", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\[url\\]", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\[url\\]", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\/master\\/", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\/master\\/", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "NUM_DIR_LIGHT_SHADOWS", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "NUM_DIR_LIGHT_SHADOWS", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\[index\\]", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\[index\\]", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "Firefox", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "Firefox", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "jest-circus", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "jest-circus", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\$key\\$", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\$key\\$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\[namespace\\]", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\[namespace\\]", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "uint", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "uint", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "Python", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "Python", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "__BASE__", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "__BASE__", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "has_text", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "has_text", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "import\\.meta\\.env", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "import\\.meta\\.env", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\"__proto__\":", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\"__proto__\":", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "\\{npm-version\\}", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\{npm-version\\}", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\$loadUpdateChunk\\$", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\$loadUpdateChunk\\$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "<!doctype html>", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "<!doctype html>", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "ISC", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "ISC", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "\\[local\\]", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\[local\\]", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\.or_\\(", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\.or_\\(", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "NUM_SPOT_LIGHTS", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "NUM_SPOT_LIGHTS", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 13540usize,
        id: "1f4f9fa2ce9016ea",
        pattern: "mat3",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/nodes/core/NodeBuilder.js",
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
        index: 13539usize,
        id: "1f4fa0a2ce90189d",
        pattern: "mat2",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/nodes/core/NodeBuilder.js",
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
        index: 6866usize,
        id: "2089d36d240cff40",
        pattern: "\\/\\.well-known",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/partytown/src/sirv.ts",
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
        index: 8534usize,
        id: "214e07470438bebb",
        pattern: "\\{ci\\}",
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
        index: 8532usize,
        id: "224ccd3d3b015e0b",
        pattern: "\\{\\}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-essentials/sources/commands/set/version.ts",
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
        index: 6711usize,
        id: "22c3308d22d859b3",
        pattern: "\\.astro\\?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/vite-plugin-astro/index.ts",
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
        index: 6269usize,
        id: "250d29cfdfbf727f",
        pattern: "\\$ReadOnlyMap",
        engine: "ECMAScript RegExp",
        url: "https://github.com/parcel-bundler/parcel/blob/59484858a1a0bcbb71f74088956bb437a2db6505/packages/core/types-internal/scripts/build-ts.js",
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
        index: 13742usize,
        id: "299f5e491429f0a9",
        pattern: "shiki",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/internal-helpers/src/shiki.ts",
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
        index: 13847usize,
        id: "2a45d8656202dd6a",
        pattern: "url\\(",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/html/HtmlParser.js",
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
        index: 13480usize,
        id: "2b9fff192bd4c83e",
        pattern: "int",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/nodes/core/NodeUtils.js",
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
        index: 13660usize,
        id: "2ddff27dfcc101f8",
        pattern: "prettier master",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/scripts/lint-changelog.js",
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
        index: 7460usize,
        id: "2e6e2e93d9f5c39e",
        pattern: "\\[url\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/EvalDevToolModulePlugin.js",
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
        index: 6888usize,
        id: "2e9dc6803f7d6127",
        pattern: "\\/master\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-essentials/sources/commands/plugin/import.ts",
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
        index: 5006usize,
        id: "2f7c4cd2d2fcaabe",
        pattern: "NUM_DIR_LIGHT_SHADOWS",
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
        index: 7443usize,
        id: "33bee7c7c9346547",
        pattern: "\\[index\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/ContextModule.js",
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
        index: 4842usize,
        id: "34e6baaead98eada",
        pattern: "Firefox",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/internal/client/dom/operations.js",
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
        index: 13496usize,
        id: "364e934276d62045",
        pattern: "jest-circus",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/e2e/transform/babel-jest-ignored/babel.config.js",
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
        index: 6338usize,
        id: "370578837b52e4e4",
        pattern: "\\$key\\$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/hmr/JavascriptHotModuleReplacementHelper.js",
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
        index: 7452usize,
        id: "38a94ca98f28df5c",
        pattern: "\\[namespace\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/ModuleFilenameHelpers.js",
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
        index: 13835usize,
        id: "394d16e46cd6fca1",
        pattern: "uint",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/nodes/core/NodeUtils.js",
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
        index: 5095usize,
        id: "39938159c7a334f7",
        pattern: "Python",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/Makefile.js",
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
        index: 12998usize,
        id: "3a8e25ec2f846934",
        pattern: "__BASE__",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/clientInjections.ts",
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
        index: 13351usize,
        id: "3ab91766ba9b6fa3",
        pattern: "has_text",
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
        index: 13469usize,
        id: "3ae247c78c8fb614",
        pattern: "import\\.meta\\.env",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/env/vite-plugin-import-meta-env.ts",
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
        index: 286usize,
        id: "3bdfbaff67de2fd5",
        pattern: "\"__proto__\":",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/json/JsonGenerator.js",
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
        index: 8537usize,
        id: "3c60def80c87053b",
        pattern: "\\{npm-version\\}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/config/lib/definitions/definitions.js",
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
        index: 6339usize,
        id: "4140d398e62709e5",
        pattern: "\\$loadUpdateChunk\\$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/hmr/JavascriptHotModuleReplacementHelper.js",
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
        index: 4224usize,
        id: "414ddef88ea12f89",
        pattern: "<!doctype html>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/html.ts",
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
        index: 4905usize,
        id: "41680219c9560c62",
        pattern: "ISC",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/Makefile.js",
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
        index: 7449usize,
        id: "43f300a1e887b7a8",
        pattern: "\\[local\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/dependencies/CssIcssExportDependency.js",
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
        index: 6758usize,
        id: "4482bbb4bcd8c027",
        pattern: "\\.or_\\(",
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
        index: 5011usize,
        id: "4523cc8792bdbc80",
        pattern: "NUM_SPOT_LIGHTS",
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
    fn setup_rust_1f4f9fa2ce9016ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1F4F9FA2CE9016EA, GROUP_NAME, "count_rust_mat3_1f4f9fa2ce9016ea")]
    #[bench::empty(args = (0usize), setup = setup_rust_1f4f9fa2ce9016ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1f4f9fa2ce9016ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1f4f9fa2ce9016ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1f4f9fa2ce9016ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1f4f9fa2ce9016ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1f4f9fa2ce9016ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1f4f9fa2ce9016ea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1f4f9fa2ce9016ea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1f4f9fa2ce9016ea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1f4f9fa2ce9016ea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1f4f9fa2ce9016ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1f4f9fa2ce9016ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1f4f9fa2ce9016ea)]
    fn rust_1f4f9fa2ce9016ea(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1f4f9fa2ce9016ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1f4f9fa2ce9016ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1F4F9FA2CE9016EA,
        GROUP_NAME,
        "count_rust_mat3_1f4f9fa2ce9016ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1f4f9fa2ce9016ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1f4f9fa2ce9016ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1f4f9fa2ce9016ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1f4f9fa2ce9016ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1f4f9fa2ce9016ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1f4f9fa2ce9016ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1f4f9fa2ce9016ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1f4f9fa2ce9016ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1f4f9fa2ce9016ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1f4f9fa2ce9016ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1f4f9fa2ce9016ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1f4f9fa2ce9016ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1f4f9fa2ce9016ea)]
    fn reference_1f4f9fa2ce9016ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1f4f9fa2ce9016ea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1f4fa0a2ce90189d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1F4FA0A2CE90189D, GROUP_NAME, "count_rust_mat2_1f4fa0a2ce90189d")]
    #[bench::empty(args = (0usize), setup = setup_rust_1f4fa0a2ce90189d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1f4fa0a2ce90189d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1f4fa0a2ce90189d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1f4fa0a2ce90189d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1f4fa0a2ce90189d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1f4fa0a2ce90189d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1f4fa0a2ce90189d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1f4fa0a2ce90189d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1f4fa0a2ce90189d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1f4fa0a2ce90189d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1f4fa0a2ce90189d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1f4fa0a2ce90189d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1f4fa0a2ce90189d)]
    fn rust_1f4fa0a2ce90189d(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1f4fa0a2ce90189d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1f4fa0a2ce90189d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1F4FA0A2CE90189D,
        GROUP_NAME,
        "count_rust_mat2_1f4fa0a2ce90189d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1f4fa0a2ce90189d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1f4fa0a2ce90189d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1f4fa0a2ce90189d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1f4fa0a2ce90189d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1f4fa0a2ce90189d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1f4fa0a2ce90189d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1f4fa0a2ce90189d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1f4fa0a2ce90189d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1f4fa0a2ce90189d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1f4fa0a2ce90189d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1f4fa0a2ce90189d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1f4fa0a2ce90189d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1f4fa0a2ce90189d)]
    fn reference_1f4fa0a2ce90189d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1f4fa0a2ce90189d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2089d36d240cff40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2089D36D240CFF40,
        GROUP_NAME,
        "count_rust_well_known_2089d36d240cff40"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2089d36d240cff40)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2089d36d240cff40)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2089d36d240cff40)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2089d36d240cff40)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2089d36d240cff40)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2089d36d240cff40)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2089d36d240cff40)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2089d36d240cff40)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2089d36d240cff40)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2089d36d240cff40)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2089d36d240cff40)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2089d36d240cff40)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2089d36d240cff40)]
    fn rust_2089d36d240cff40(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2089d36d240cff40"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2089d36d240cff40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2089D36D240CFF40,
        GROUP_NAME,
        "count_rust_well_known_2089d36d240cff40"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2089d36d240cff40)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2089d36d240cff40)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2089d36d240cff40)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2089d36d240cff40)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2089d36d240cff40)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2089d36d240cff40)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2089d36d240cff40)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2089d36d240cff40)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2089d36d240cff40)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2089d36d240cff40)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2089d36d240cff40)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2089d36d240cff40)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2089d36d240cff40)]
    fn reference_2089d36d240cff40(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2089d36d240cff40"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_214e07470438bebb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_214E07470438BEBB, GROUP_NAME, "count_rust_ci_214e07470438bebb")]
    #[bench::empty(args = (0usize), setup = setup_rust_214e07470438bebb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_214e07470438bebb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_214e07470438bebb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_214e07470438bebb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_214e07470438bebb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_214e07470438bebb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_214e07470438bebb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_214e07470438bebb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_214e07470438bebb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_214e07470438bebb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_214e07470438bebb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_214e07470438bebb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_214e07470438bebb)]
    fn rust_214e07470438bebb(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_214e07470438bebb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_214e07470438bebb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_214E07470438BEBB,
        GROUP_NAME,
        "count_rust_ci_214e07470438bebb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_214e07470438bebb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_214e07470438bebb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_214e07470438bebb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_214e07470438bebb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_214e07470438bebb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_214e07470438bebb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_214e07470438bebb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_214e07470438bebb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_214e07470438bebb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_214e07470438bebb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_214e07470438bebb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_214e07470438bebb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_214e07470438bebb)]
    fn reference_214e07470438bebb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_214e07470438bebb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_224ccd3d3b015e0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_224CCD3D3B015E0B,
        GROUP_NAME,
        "count_rust_pattern_224ccd3d3b015e0b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_224ccd3d3b015e0b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_224ccd3d3b015e0b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_224ccd3d3b015e0b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_224ccd3d3b015e0b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_224ccd3d3b015e0b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_224ccd3d3b015e0b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_224ccd3d3b015e0b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_224ccd3d3b015e0b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_224ccd3d3b015e0b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_224ccd3d3b015e0b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_224ccd3d3b015e0b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_224ccd3d3b015e0b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_224ccd3d3b015e0b)]
    fn rust_224ccd3d3b015e0b(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_224ccd3d3b015e0b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_224ccd3d3b015e0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_224CCD3D3B015E0B,
        GROUP_NAME,
        "count_rust_pattern_224ccd3d3b015e0b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_224ccd3d3b015e0b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_224ccd3d3b015e0b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_224ccd3d3b015e0b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_224ccd3d3b015e0b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_224ccd3d3b015e0b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_224ccd3d3b015e0b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_224ccd3d3b015e0b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_224ccd3d3b015e0b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_224ccd3d3b015e0b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_224ccd3d3b015e0b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_224ccd3d3b015e0b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_224ccd3d3b015e0b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_224ccd3d3b015e0b)]
    fn reference_224ccd3d3b015e0b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_224ccd3d3b015e0b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_22c3308d22d859b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_22C3308D22D859B3, GROUP_NAME, "count_rust_astro_22c3308d22d859b3")]
    #[bench::empty(args = (0usize), setup = setup_rust_22c3308d22d859b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_22c3308d22d859b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_22c3308d22d859b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_22c3308d22d859b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_22c3308d22d859b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_22c3308d22d859b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_22c3308d22d859b3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_22c3308d22d859b3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_22c3308d22d859b3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_22c3308d22d859b3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_22c3308d22d859b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_22c3308d22d859b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_22c3308d22d859b3)]
    fn rust_22c3308d22d859b3(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_22c3308d22d859b3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_22c3308d22d859b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_22C3308D22D859B3,
        GROUP_NAME,
        "count_rust_astro_22c3308d22d859b3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_22c3308d22d859b3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_22c3308d22d859b3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_22c3308d22d859b3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_22c3308d22d859b3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_22c3308d22d859b3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_22c3308d22d859b3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_22c3308d22d859b3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_22c3308d22d859b3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_22c3308d22d859b3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_22c3308d22d859b3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_22c3308d22d859b3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_22c3308d22d859b3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_22c3308d22d859b3)]
    fn reference_22c3308d22d859b3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_22c3308d22d859b3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_250d29cfdfbf727f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_250D29CFDFBF727F,
        GROUP_NAME,
        "count_rust_readonlymap_250d29cfdfbf727f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_250d29cfdfbf727f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_250d29cfdfbf727f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_250d29cfdfbf727f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_250d29cfdfbf727f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_250d29cfdfbf727f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_250d29cfdfbf727f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_250d29cfdfbf727f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_250d29cfdfbf727f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_250d29cfdfbf727f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_250d29cfdfbf727f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_250d29cfdfbf727f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_250d29cfdfbf727f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_250d29cfdfbf727f)]
    fn rust_250d29cfdfbf727f(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_250d29cfdfbf727f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_250d29cfdfbf727f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_250D29CFDFBF727F,
        GROUP_NAME,
        "count_rust_readonlymap_250d29cfdfbf727f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_250d29cfdfbf727f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_250d29cfdfbf727f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_250d29cfdfbf727f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_250d29cfdfbf727f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_250d29cfdfbf727f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_250d29cfdfbf727f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_250d29cfdfbf727f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_250d29cfdfbf727f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_250d29cfdfbf727f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_250d29cfdfbf727f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_250d29cfdfbf727f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_250d29cfdfbf727f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_250d29cfdfbf727f)]
    fn reference_250d29cfdfbf727f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_250d29cfdfbf727f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_299f5e491429f0a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_299F5E491429F0A9, GROUP_NAME, "count_rust_shiki_299f5e491429f0a9")]
    #[bench::empty(args = (0usize), setup = setup_rust_299f5e491429f0a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_299f5e491429f0a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_299f5e491429f0a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_299f5e491429f0a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_299f5e491429f0a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_299f5e491429f0a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_299f5e491429f0a9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_299f5e491429f0a9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_299f5e491429f0a9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_299f5e491429f0a9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_299f5e491429f0a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_299f5e491429f0a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_299f5e491429f0a9)]
    fn rust_299f5e491429f0a9(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_299f5e491429f0a9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_299f5e491429f0a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_299F5E491429F0A9,
        GROUP_NAME,
        "count_rust_shiki_299f5e491429f0a9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_299f5e491429f0a9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_299f5e491429f0a9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_299f5e491429f0a9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_299f5e491429f0a9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_299f5e491429f0a9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_299f5e491429f0a9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_299f5e491429f0a9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_299f5e491429f0a9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_299f5e491429f0a9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_299f5e491429f0a9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_299f5e491429f0a9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_299f5e491429f0a9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_299f5e491429f0a9)]
    fn reference_299f5e491429f0a9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_299f5e491429f0a9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2a45d8656202dd6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2A45D8656202DD6A, GROUP_NAME, "count_rust_url_2a45d8656202dd6a")]
    #[bench::empty(args = (0usize), setup = setup_rust_2a45d8656202dd6a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2a45d8656202dd6a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2a45d8656202dd6a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2a45d8656202dd6a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2a45d8656202dd6a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2a45d8656202dd6a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2a45d8656202dd6a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2a45d8656202dd6a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2a45d8656202dd6a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2a45d8656202dd6a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2a45d8656202dd6a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2a45d8656202dd6a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2a45d8656202dd6a)]
    fn rust_2a45d8656202dd6a(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2a45d8656202dd6a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2a45d8656202dd6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2A45D8656202DD6A,
        GROUP_NAME,
        "count_rust_url_2a45d8656202dd6a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2a45d8656202dd6a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2a45d8656202dd6a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2a45d8656202dd6a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2a45d8656202dd6a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2a45d8656202dd6a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2a45d8656202dd6a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2a45d8656202dd6a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2a45d8656202dd6a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2a45d8656202dd6a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2a45d8656202dd6a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2a45d8656202dd6a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2a45d8656202dd6a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2a45d8656202dd6a)]
    fn reference_2a45d8656202dd6a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2a45d8656202dd6a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2b9fff192bd4c83e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2B9FFF192BD4C83E, GROUP_NAME, "count_rust_int_2b9fff192bd4c83e")]
    #[bench::empty(args = (0usize), setup = setup_rust_2b9fff192bd4c83e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2b9fff192bd4c83e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2b9fff192bd4c83e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2b9fff192bd4c83e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2b9fff192bd4c83e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2b9fff192bd4c83e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2b9fff192bd4c83e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2b9fff192bd4c83e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2b9fff192bd4c83e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2b9fff192bd4c83e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2b9fff192bd4c83e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2b9fff192bd4c83e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2b9fff192bd4c83e)]
    fn rust_2b9fff192bd4c83e(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2b9fff192bd4c83e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2b9fff192bd4c83e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2B9FFF192BD4C83E,
        GROUP_NAME,
        "count_rust_int_2b9fff192bd4c83e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2b9fff192bd4c83e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2b9fff192bd4c83e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2b9fff192bd4c83e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2b9fff192bd4c83e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2b9fff192bd4c83e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2b9fff192bd4c83e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2b9fff192bd4c83e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2b9fff192bd4c83e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2b9fff192bd4c83e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2b9fff192bd4c83e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2b9fff192bd4c83e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2b9fff192bd4c83e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2b9fff192bd4c83e)]
    fn reference_2b9fff192bd4c83e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2b9fff192bd4c83e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2ddff27dfcc101f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2DDFF27DFCC101F8,
        GROUP_NAME,
        "count_rust_prettier_master_2ddff27dfcc101f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2ddff27dfcc101f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2ddff27dfcc101f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2ddff27dfcc101f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2ddff27dfcc101f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2ddff27dfcc101f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2ddff27dfcc101f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2ddff27dfcc101f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2ddff27dfcc101f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2ddff27dfcc101f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2ddff27dfcc101f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2ddff27dfcc101f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2ddff27dfcc101f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2ddff27dfcc101f8)]
    fn rust_2ddff27dfcc101f8(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2ddff27dfcc101f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2ddff27dfcc101f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2DDFF27DFCC101F8,
        GROUP_NAME,
        "count_rust_prettier_master_2ddff27dfcc101f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2ddff27dfcc101f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2ddff27dfcc101f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2ddff27dfcc101f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2ddff27dfcc101f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2ddff27dfcc101f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2ddff27dfcc101f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2ddff27dfcc101f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2ddff27dfcc101f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2ddff27dfcc101f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2ddff27dfcc101f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2ddff27dfcc101f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2ddff27dfcc101f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2ddff27dfcc101f8)]
    fn reference_2ddff27dfcc101f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2ddff27dfcc101f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2e6e2e93d9f5c39e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2E6E2E93D9F5C39E, GROUP_NAME, "count_rust_url_2e6e2e93d9f5c39e")]
    #[bench::empty(args = (0usize), setup = setup_rust_2e6e2e93d9f5c39e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2e6e2e93d9f5c39e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2e6e2e93d9f5c39e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2e6e2e93d9f5c39e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2e6e2e93d9f5c39e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2e6e2e93d9f5c39e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2e6e2e93d9f5c39e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2e6e2e93d9f5c39e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2e6e2e93d9f5c39e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2e6e2e93d9f5c39e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2e6e2e93d9f5c39e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2e6e2e93d9f5c39e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2e6e2e93d9f5c39e)]
    fn rust_2e6e2e93d9f5c39e(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2e6e2e93d9f5c39e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2e6e2e93d9f5c39e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2E6E2E93D9F5C39E,
        GROUP_NAME,
        "count_rust_url_2e6e2e93d9f5c39e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2e6e2e93d9f5c39e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2e6e2e93d9f5c39e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2e6e2e93d9f5c39e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2e6e2e93d9f5c39e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2e6e2e93d9f5c39e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2e6e2e93d9f5c39e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2e6e2e93d9f5c39e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2e6e2e93d9f5c39e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2e6e2e93d9f5c39e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2e6e2e93d9f5c39e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2e6e2e93d9f5c39e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2e6e2e93d9f5c39e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2e6e2e93d9f5c39e)]
    fn reference_2e6e2e93d9f5c39e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2e6e2e93d9f5c39e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2e9dc6803f7d6127(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2E9DC6803F7D6127,
        GROUP_NAME,
        "count_rust_master_2e9dc6803f7d6127"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2e9dc6803f7d6127)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2e9dc6803f7d6127)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2e9dc6803f7d6127)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2e9dc6803f7d6127)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2e9dc6803f7d6127)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2e9dc6803f7d6127)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2e9dc6803f7d6127)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2e9dc6803f7d6127)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2e9dc6803f7d6127)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2e9dc6803f7d6127)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2e9dc6803f7d6127)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2e9dc6803f7d6127)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2e9dc6803f7d6127)]
    fn rust_2e9dc6803f7d6127(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2e9dc6803f7d6127"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2e9dc6803f7d6127(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2E9DC6803F7D6127,
        GROUP_NAME,
        "count_rust_master_2e9dc6803f7d6127"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2e9dc6803f7d6127)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2e9dc6803f7d6127)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2e9dc6803f7d6127)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2e9dc6803f7d6127)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2e9dc6803f7d6127)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2e9dc6803f7d6127)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2e9dc6803f7d6127)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2e9dc6803f7d6127)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2e9dc6803f7d6127)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2e9dc6803f7d6127)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2e9dc6803f7d6127)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2e9dc6803f7d6127)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2e9dc6803f7d6127)]
    fn reference_2e9dc6803f7d6127(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2e9dc6803f7d6127"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2f7c4cd2d2fcaabe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2F7C4CD2D2FCAABE,
        GROUP_NAME,
        "count_rust_num_dir_light_shadows_2f7c4cd2d2fcaabe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2f7c4cd2d2fcaabe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2f7c4cd2d2fcaabe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2f7c4cd2d2fcaabe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2f7c4cd2d2fcaabe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2f7c4cd2d2fcaabe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2f7c4cd2d2fcaabe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2f7c4cd2d2fcaabe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2f7c4cd2d2fcaabe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2f7c4cd2d2fcaabe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2f7c4cd2d2fcaabe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2f7c4cd2d2fcaabe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2f7c4cd2d2fcaabe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2f7c4cd2d2fcaabe)]
    fn rust_2f7c4cd2d2fcaabe(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2f7c4cd2d2fcaabe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f7c4cd2d2fcaabe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F7C4CD2D2FCAABE,
        GROUP_NAME,
        "count_rust_num_dir_light_shadows_2f7c4cd2d2fcaabe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f7c4cd2d2fcaabe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f7c4cd2d2fcaabe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f7c4cd2d2fcaabe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f7c4cd2d2fcaabe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f7c4cd2d2fcaabe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f7c4cd2d2fcaabe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f7c4cd2d2fcaabe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f7c4cd2d2fcaabe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f7c4cd2d2fcaabe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f7c4cd2d2fcaabe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f7c4cd2d2fcaabe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f7c4cd2d2fcaabe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f7c4cd2d2fcaabe)]
    fn reference_2f7c4cd2d2fcaabe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f7c4cd2d2fcaabe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_33bee7c7c9346547(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_33BEE7C7C9346547, GROUP_NAME, "count_rust_index_33bee7c7c9346547")]
    #[bench::empty(args = (0usize), setup = setup_rust_33bee7c7c9346547)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_33bee7c7c9346547)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_33bee7c7c9346547)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_33bee7c7c9346547)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_33bee7c7c9346547)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_33bee7c7c9346547)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_33bee7c7c9346547)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_33bee7c7c9346547)]
    #[bench::space_run(args = (8usize), setup = setup_rust_33bee7c7c9346547)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_33bee7c7c9346547)]
    #[bench::alternating(args = (10usize), setup = setup_rust_33bee7c7c9346547)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_33bee7c7c9346547)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_33bee7c7c9346547)]
    fn rust_33bee7c7c9346547(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_33bee7c7c9346547"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_33bee7c7c9346547(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_33BEE7C7C9346547,
        GROUP_NAME,
        "count_rust_index_33bee7c7c9346547"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_33bee7c7c9346547)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_33bee7c7c9346547)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_33bee7c7c9346547)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_33bee7c7c9346547)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_33bee7c7c9346547)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_33bee7c7c9346547)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_33bee7c7c9346547)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_33bee7c7c9346547)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_33bee7c7c9346547)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_33bee7c7c9346547)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_33bee7c7c9346547)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_33bee7c7c9346547)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_33bee7c7c9346547)]
    fn reference_33bee7c7c9346547(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_33bee7c7c9346547"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_34e6baaead98eada(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_34E6BAAEAD98EADA,
        GROUP_NAME,
        "count_rust_firefox_34e6baaead98eada"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_34e6baaead98eada)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_34e6baaead98eada)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_34e6baaead98eada)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_34e6baaead98eada)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_34e6baaead98eada)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_34e6baaead98eada)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_34e6baaead98eada)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_34e6baaead98eada)]
    #[bench::space_run(args = (8usize), setup = setup_rust_34e6baaead98eada)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_34e6baaead98eada)]
    #[bench::alternating(args = (10usize), setup = setup_rust_34e6baaead98eada)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_34e6baaead98eada)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_34e6baaead98eada)]
    fn rust_34e6baaead98eada(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_34e6baaead98eada"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_34e6baaead98eada(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_34E6BAAEAD98EADA,
        GROUP_NAME,
        "count_rust_firefox_34e6baaead98eada"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_34e6baaead98eada)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_34e6baaead98eada)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_34e6baaead98eada)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_34e6baaead98eada)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_34e6baaead98eada)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_34e6baaead98eada)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_34e6baaead98eada)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_34e6baaead98eada)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_34e6baaead98eada)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_34e6baaead98eada)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_34e6baaead98eada)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_34e6baaead98eada)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_34e6baaead98eada)]
    fn reference_34e6baaead98eada(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_34e6baaead98eada"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_364e934276d62045(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_364E934276D62045,
        GROUP_NAME,
        "count_rust_jest_circus_364e934276d62045"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_364e934276d62045)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_364e934276d62045)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_364e934276d62045)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_364e934276d62045)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_364e934276d62045)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_364e934276d62045)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_364e934276d62045)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_364e934276d62045)]
    #[bench::space_run(args = (8usize), setup = setup_rust_364e934276d62045)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_364e934276d62045)]
    #[bench::alternating(args = (10usize), setup = setup_rust_364e934276d62045)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_364e934276d62045)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_364e934276d62045)]
    fn rust_364e934276d62045(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_364e934276d62045"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_364e934276d62045(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_364E934276D62045,
        GROUP_NAME,
        "count_rust_jest_circus_364e934276d62045"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_364e934276d62045)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_364e934276d62045)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_364e934276d62045)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_364e934276d62045)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_364e934276d62045)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_364e934276d62045)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_364e934276d62045)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_364e934276d62045)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_364e934276d62045)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_364e934276d62045)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_364e934276d62045)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_364e934276d62045)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_364e934276d62045)]
    fn reference_364e934276d62045(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_364e934276d62045"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_370578837b52e4e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_370578837B52E4E4, GROUP_NAME, "count_rust_key_370578837b52e4e4")]
    #[bench::empty(args = (0usize), setup = setup_rust_370578837b52e4e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_370578837b52e4e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_370578837b52e4e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_370578837b52e4e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_370578837b52e4e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_370578837b52e4e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_370578837b52e4e4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_370578837b52e4e4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_370578837b52e4e4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_370578837b52e4e4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_370578837b52e4e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_370578837b52e4e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_370578837b52e4e4)]
    fn rust_370578837b52e4e4(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_370578837b52e4e4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_370578837b52e4e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_370578837B52E4E4,
        GROUP_NAME,
        "count_rust_key_370578837b52e4e4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_370578837b52e4e4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_370578837b52e4e4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_370578837b52e4e4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_370578837b52e4e4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_370578837b52e4e4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_370578837b52e4e4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_370578837b52e4e4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_370578837b52e4e4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_370578837b52e4e4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_370578837b52e4e4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_370578837b52e4e4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_370578837b52e4e4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_370578837b52e4e4)]
    fn reference_370578837b52e4e4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_370578837b52e4e4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_38a94ca98f28df5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_38A94CA98F28DF5C,
        GROUP_NAME,
        "count_rust_namespace_38a94ca98f28df5c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_38a94ca98f28df5c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_38a94ca98f28df5c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_38a94ca98f28df5c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_38a94ca98f28df5c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_38a94ca98f28df5c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_38a94ca98f28df5c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_38a94ca98f28df5c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_38a94ca98f28df5c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_38a94ca98f28df5c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_38a94ca98f28df5c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_38a94ca98f28df5c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_38a94ca98f28df5c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_38a94ca98f28df5c)]
    fn rust_38a94ca98f28df5c(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_38a94ca98f28df5c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_38a94ca98f28df5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_38A94CA98F28DF5C,
        GROUP_NAME,
        "count_rust_namespace_38a94ca98f28df5c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_38a94ca98f28df5c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_38a94ca98f28df5c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_38a94ca98f28df5c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_38a94ca98f28df5c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_38a94ca98f28df5c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_38a94ca98f28df5c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_38a94ca98f28df5c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_38a94ca98f28df5c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_38a94ca98f28df5c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_38a94ca98f28df5c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_38a94ca98f28df5c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_38a94ca98f28df5c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_38a94ca98f28df5c)]
    fn reference_38a94ca98f28df5c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_38a94ca98f28df5c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_394d16e46cd6fca1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_394D16E46CD6FCA1, GROUP_NAME, "count_rust_uint_394d16e46cd6fca1")]
    #[bench::empty(args = (0usize), setup = setup_rust_394d16e46cd6fca1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_394d16e46cd6fca1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_394d16e46cd6fca1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_394d16e46cd6fca1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_394d16e46cd6fca1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_394d16e46cd6fca1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_394d16e46cd6fca1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_394d16e46cd6fca1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_394d16e46cd6fca1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_394d16e46cd6fca1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_394d16e46cd6fca1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_394d16e46cd6fca1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_394d16e46cd6fca1)]
    fn rust_394d16e46cd6fca1(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_394d16e46cd6fca1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_394d16e46cd6fca1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_394D16E46CD6FCA1,
        GROUP_NAME,
        "count_rust_uint_394d16e46cd6fca1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_394d16e46cd6fca1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_394d16e46cd6fca1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_394d16e46cd6fca1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_394d16e46cd6fca1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_394d16e46cd6fca1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_394d16e46cd6fca1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_394d16e46cd6fca1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_394d16e46cd6fca1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_394d16e46cd6fca1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_394d16e46cd6fca1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_394d16e46cd6fca1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_394d16e46cd6fca1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_394d16e46cd6fca1)]
    fn reference_394d16e46cd6fca1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_394d16e46cd6fca1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_39938159c7a334f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_39938159C7A334F7,
        GROUP_NAME,
        "count_rust_python_39938159c7a334f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_39938159c7a334f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_39938159c7a334f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_39938159c7a334f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_39938159c7a334f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_39938159c7a334f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_39938159c7a334f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_39938159c7a334f7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_39938159c7a334f7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_39938159c7a334f7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_39938159c7a334f7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_39938159c7a334f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_39938159c7a334f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_39938159c7a334f7)]
    fn rust_39938159c7a334f7(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_39938159c7a334f7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_39938159c7a334f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_39938159C7A334F7,
        GROUP_NAME,
        "count_rust_python_39938159c7a334f7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_39938159c7a334f7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_39938159c7a334f7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_39938159c7a334f7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_39938159c7a334f7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_39938159c7a334f7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_39938159c7a334f7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_39938159c7a334f7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_39938159c7a334f7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_39938159c7a334f7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_39938159c7a334f7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_39938159c7a334f7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_39938159c7a334f7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_39938159c7a334f7)]
    fn reference_39938159c7a334f7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_39938159c7a334f7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3a8e25ec2f846934(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3A8E25EC2F846934, GROUP_NAME, "count_rust_base_3a8e25ec2f846934")]
    #[bench::empty(args = (0usize), setup = setup_rust_3a8e25ec2f846934)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3a8e25ec2f846934)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3a8e25ec2f846934)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3a8e25ec2f846934)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3a8e25ec2f846934)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3a8e25ec2f846934)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3a8e25ec2f846934)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3a8e25ec2f846934)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3a8e25ec2f846934)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3a8e25ec2f846934)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3a8e25ec2f846934)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3a8e25ec2f846934)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3a8e25ec2f846934)]
    fn rust_3a8e25ec2f846934(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3a8e25ec2f846934"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3a8e25ec2f846934(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3A8E25EC2F846934,
        GROUP_NAME,
        "count_rust_base_3a8e25ec2f846934"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3a8e25ec2f846934)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3a8e25ec2f846934)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3a8e25ec2f846934)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3a8e25ec2f846934)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3a8e25ec2f846934)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3a8e25ec2f846934)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3a8e25ec2f846934)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3a8e25ec2f846934)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3a8e25ec2f846934)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3a8e25ec2f846934)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3a8e25ec2f846934)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3a8e25ec2f846934)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3a8e25ec2f846934)]
    fn reference_3a8e25ec2f846934(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3a8e25ec2f846934"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3ab91766ba9b6fa3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3AB91766BA9B6FA3,
        GROUP_NAME,
        "count_rust_has_text_3ab91766ba9b6fa3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3ab91766ba9b6fa3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3ab91766ba9b6fa3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3ab91766ba9b6fa3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3ab91766ba9b6fa3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3ab91766ba9b6fa3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3ab91766ba9b6fa3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3ab91766ba9b6fa3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3ab91766ba9b6fa3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3ab91766ba9b6fa3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3ab91766ba9b6fa3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3ab91766ba9b6fa3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3ab91766ba9b6fa3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3ab91766ba9b6fa3)]
    fn rust_3ab91766ba9b6fa3(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3ab91766ba9b6fa3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3ab91766ba9b6fa3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3AB91766BA9B6FA3,
        GROUP_NAME,
        "count_rust_has_text_3ab91766ba9b6fa3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3ab91766ba9b6fa3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3ab91766ba9b6fa3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3ab91766ba9b6fa3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3ab91766ba9b6fa3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3ab91766ba9b6fa3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3ab91766ba9b6fa3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3ab91766ba9b6fa3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3ab91766ba9b6fa3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3ab91766ba9b6fa3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3ab91766ba9b6fa3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3ab91766ba9b6fa3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3ab91766ba9b6fa3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3ab91766ba9b6fa3)]
    fn reference_3ab91766ba9b6fa3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3ab91766ba9b6fa3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3ae247c78c8fb614(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3AE247C78C8FB614,
        GROUP_NAME,
        "count_rust_import_meta_env_3ae247c78c8fb614"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3ae247c78c8fb614)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3ae247c78c8fb614)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3ae247c78c8fb614)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3ae247c78c8fb614)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3ae247c78c8fb614)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3ae247c78c8fb614)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3ae247c78c8fb614)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3ae247c78c8fb614)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3ae247c78c8fb614)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3ae247c78c8fb614)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3ae247c78c8fb614)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3ae247c78c8fb614)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3ae247c78c8fb614)]
    fn rust_3ae247c78c8fb614(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3ae247c78c8fb614"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3ae247c78c8fb614(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3AE247C78C8FB614,
        GROUP_NAME,
        "count_rust_import_meta_env_3ae247c78c8fb614"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3ae247c78c8fb614)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3ae247c78c8fb614)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3ae247c78c8fb614)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3ae247c78c8fb614)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3ae247c78c8fb614)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3ae247c78c8fb614)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3ae247c78c8fb614)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3ae247c78c8fb614)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3ae247c78c8fb614)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3ae247c78c8fb614)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3ae247c78c8fb614)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3ae247c78c8fb614)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3ae247c78c8fb614)]
    fn reference_3ae247c78c8fb614(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3ae247c78c8fb614"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3bdfbaff67de2fd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3BDFBAFF67DE2FD5, GROUP_NAME, "count_rust_proto_3bdfbaff67de2fd5")]
    #[bench::empty(args = (0usize), setup = setup_rust_3bdfbaff67de2fd5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3bdfbaff67de2fd5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3bdfbaff67de2fd5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3bdfbaff67de2fd5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3bdfbaff67de2fd5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3bdfbaff67de2fd5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3bdfbaff67de2fd5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3bdfbaff67de2fd5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3bdfbaff67de2fd5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3bdfbaff67de2fd5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3bdfbaff67de2fd5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3bdfbaff67de2fd5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3bdfbaff67de2fd5)]
    fn rust_3bdfbaff67de2fd5(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3bdfbaff67de2fd5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3bdfbaff67de2fd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3BDFBAFF67DE2FD5,
        GROUP_NAME,
        "count_rust_proto_3bdfbaff67de2fd5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3bdfbaff67de2fd5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3bdfbaff67de2fd5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3bdfbaff67de2fd5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3bdfbaff67de2fd5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3bdfbaff67de2fd5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3bdfbaff67de2fd5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3bdfbaff67de2fd5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3bdfbaff67de2fd5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3bdfbaff67de2fd5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3bdfbaff67de2fd5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3bdfbaff67de2fd5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3bdfbaff67de2fd5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3bdfbaff67de2fd5)]
    fn reference_3bdfbaff67de2fd5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3bdfbaff67de2fd5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3c60def80c87053b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3C60DEF80C87053B,
        GROUP_NAME,
        "count_rust_npm_version_3c60def80c87053b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3c60def80c87053b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3c60def80c87053b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3c60def80c87053b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3c60def80c87053b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3c60def80c87053b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3c60def80c87053b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3c60def80c87053b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3c60def80c87053b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3c60def80c87053b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3c60def80c87053b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3c60def80c87053b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3c60def80c87053b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3c60def80c87053b)]
    fn rust_3c60def80c87053b(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3c60def80c87053b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3c60def80c87053b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3C60DEF80C87053B,
        GROUP_NAME,
        "count_rust_npm_version_3c60def80c87053b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3c60def80c87053b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3c60def80c87053b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3c60def80c87053b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3c60def80c87053b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3c60def80c87053b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3c60def80c87053b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3c60def80c87053b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3c60def80c87053b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3c60def80c87053b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3c60def80c87053b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3c60def80c87053b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3c60def80c87053b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3c60def80c87053b)]
    fn reference_3c60def80c87053b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3c60def80c87053b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4140d398e62709e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4140D398E62709E5,
        GROUP_NAME,
        "count_rust_loadupdatechunk_4140d398e62709e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4140d398e62709e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4140d398e62709e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4140d398e62709e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4140d398e62709e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4140d398e62709e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4140d398e62709e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4140d398e62709e5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4140d398e62709e5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4140d398e62709e5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4140d398e62709e5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4140d398e62709e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4140d398e62709e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4140d398e62709e5)]
    fn rust_4140d398e62709e5(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4140d398e62709e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4140d398e62709e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4140D398E62709E5,
        GROUP_NAME,
        "count_rust_loadupdatechunk_4140d398e62709e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4140d398e62709e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4140d398e62709e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4140d398e62709e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4140d398e62709e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4140d398e62709e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4140d398e62709e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4140d398e62709e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4140d398e62709e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4140d398e62709e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4140d398e62709e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4140d398e62709e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4140d398e62709e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4140d398e62709e5)]
    fn reference_4140d398e62709e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4140d398e62709e5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_414ddef88ea12f89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_414DDEF88EA12F89,
        GROUP_NAME,
        "count_rust_doctype_html_414ddef88ea12f89"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_414ddef88ea12f89)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_414ddef88ea12f89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_414ddef88ea12f89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_414ddef88ea12f89)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_414ddef88ea12f89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_414ddef88ea12f89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_414ddef88ea12f89)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_414ddef88ea12f89)]
    #[bench::space_run(args = (8usize), setup = setup_rust_414ddef88ea12f89)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_414ddef88ea12f89)]
    #[bench::alternating(args = (10usize), setup = setup_rust_414ddef88ea12f89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_414ddef88ea12f89)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_414ddef88ea12f89)]
    fn rust_414ddef88ea12f89(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_414ddef88ea12f89"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_414ddef88ea12f89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_414DDEF88EA12F89,
        GROUP_NAME,
        "count_rust_doctype_html_414ddef88ea12f89"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_414ddef88ea12f89)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_414ddef88ea12f89)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_414ddef88ea12f89)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_414ddef88ea12f89)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_414ddef88ea12f89)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_414ddef88ea12f89)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_414ddef88ea12f89)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_414ddef88ea12f89)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_414ddef88ea12f89)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_414ddef88ea12f89)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_414ddef88ea12f89)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_414ddef88ea12f89)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_414ddef88ea12f89)]
    fn reference_414ddef88ea12f89(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_414ddef88ea12f89"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_41680219c9560c62(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_41680219C9560C62, GROUP_NAME, "count_rust_isc_41680219c9560c62")]
    #[bench::empty(args = (0usize), setup = setup_rust_41680219c9560c62)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_41680219c9560c62)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_41680219c9560c62)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_41680219c9560c62)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_41680219c9560c62)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_41680219c9560c62)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_41680219c9560c62)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_41680219c9560c62)]
    #[bench::space_run(args = (8usize), setup = setup_rust_41680219c9560c62)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_41680219c9560c62)]
    #[bench::alternating(args = (10usize), setup = setup_rust_41680219c9560c62)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_41680219c9560c62)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_41680219c9560c62)]
    fn rust_41680219c9560c62(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_41680219c9560c62"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_41680219c9560c62(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_41680219C9560C62,
        GROUP_NAME,
        "count_rust_isc_41680219c9560c62"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_41680219c9560c62)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_41680219c9560c62)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_41680219c9560c62)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_41680219c9560c62)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_41680219c9560c62)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_41680219c9560c62)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_41680219c9560c62)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_41680219c9560c62)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_41680219c9560c62)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_41680219c9560c62)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_41680219c9560c62)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_41680219c9560c62)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_41680219c9560c62)]
    fn reference_41680219c9560c62(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_41680219c9560c62"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_43f300a1e887b7a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_43F300A1E887B7A8, GROUP_NAME, "count_rust_local_43f300a1e887b7a8")]
    #[bench::empty(args = (0usize), setup = setup_rust_43f300a1e887b7a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_43f300a1e887b7a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_43f300a1e887b7a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_43f300a1e887b7a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_43f300a1e887b7a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_43f300a1e887b7a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_43f300a1e887b7a8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_43f300a1e887b7a8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_43f300a1e887b7a8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_43f300a1e887b7a8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_43f300a1e887b7a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_43f300a1e887b7a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_43f300a1e887b7a8)]
    fn rust_43f300a1e887b7a8(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_43f300a1e887b7a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_43f300a1e887b7a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_43F300A1E887B7A8,
        GROUP_NAME,
        "count_rust_local_43f300a1e887b7a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_43f300a1e887b7a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_43f300a1e887b7a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_43f300a1e887b7a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_43f300a1e887b7a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_43f300a1e887b7a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_43f300a1e887b7a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_43f300a1e887b7a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_43f300a1e887b7a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_43f300a1e887b7a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_43f300a1e887b7a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_43f300a1e887b7a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_43f300a1e887b7a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_43f300a1e887b7a8)]
    fn reference_43f300a1e887b7a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_43f300a1e887b7a8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4482bbb4bcd8c027(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4482BBB4BCD8C027, GROUP_NAME, "count_rust_or_4482bbb4bcd8c027")]
    #[bench::empty(args = (0usize), setup = setup_rust_4482bbb4bcd8c027)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4482bbb4bcd8c027)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4482bbb4bcd8c027)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4482bbb4bcd8c027)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4482bbb4bcd8c027)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4482bbb4bcd8c027)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4482bbb4bcd8c027)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4482bbb4bcd8c027)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4482bbb4bcd8c027)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4482bbb4bcd8c027)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4482bbb4bcd8c027)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4482bbb4bcd8c027)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4482bbb4bcd8c027)]
    fn rust_4482bbb4bcd8c027(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4482bbb4bcd8c027"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4482bbb4bcd8c027(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4482BBB4BCD8C027,
        GROUP_NAME,
        "count_rust_or_4482bbb4bcd8c027"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4482bbb4bcd8c027)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4482bbb4bcd8c027)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4482bbb4bcd8c027)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4482bbb4bcd8c027)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4482bbb4bcd8c027)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4482bbb4bcd8c027)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4482bbb4bcd8c027)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4482bbb4bcd8c027)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4482bbb4bcd8c027)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4482bbb4bcd8c027)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4482bbb4bcd8c027)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4482bbb4bcd8c027)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4482bbb4bcd8c027)]
    fn reference_4482bbb4bcd8c027(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4482bbb4bcd8c027"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4523cc8792bdbc80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4523CC8792BDBC80,
        GROUP_NAME,
        "count_rust_num_spot_lights_4523cc8792bdbc80"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4523cc8792bdbc80)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4523cc8792bdbc80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4523cc8792bdbc80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4523cc8792bdbc80)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4523cc8792bdbc80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4523cc8792bdbc80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4523cc8792bdbc80)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4523cc8792bdbc80)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4523cc8792bdbc80)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4523cc8792bdbc80)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4523cc8792bdbc80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4523cc8792bdbc80)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4523cc8792bdbc80)]
    fn rust_4523cc8792bdbc80(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4523cc8792bdbc80"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4523cc8792bdbc80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4523CC8792BDBC80,
        GROUP_NAME,
        "count_rust_num_spot_lights_4523cc8792bdbc80"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4523cc8792bdbc80)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4523cc8792bdbc80)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4523cc8792bdbc80)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4523cc8792bdbc80)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4523cc8792bdbc80)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4523cc8792bdbc80)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4523cc8792bdbc80)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4523cc8792bdbc80)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4523cc8792bdbc80)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4523cc8792bdbc80)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4523cc8792bdbc80)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4523cc8792bdbc80)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4523cc8792bdbc80)]
    fn reference_4523cc8792bdbc80(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4523cc8792bdbc80"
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
                criterion::BenchmarkId::new(RUST_1F4F9FA2CE9016EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1f4f9fa2ce9016ea(regime);
                    bencher.iter(|| rust_1f4f9fa2ce9016ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1F4F9FA2CE9016EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1f4f9fa2ce9016ea(regime);
                    bencher.iter(|| reference_1f4f9fa2ce9016ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1F4FA0A2CE90189D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1f4fa0a2ce90189d(regime);
                    bencher.iter(|| rust_1f4fa0a2ce90189d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1F4FA0A2CE90189D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1f4fa0a2ce90189d(regime);
                    bencher.iter(|| reference_1f4fa0a2ce90189d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2089D36D240CFF40.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2089d36d240cff40(regime);
                    bencher.iter(|| rust_2089d36d240cff40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2089D36D240CFF40.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2089d36d240cff40(regime);
                    bencher.iter(|| reference_2089d36d240cff40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_214E07470438BEBB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_214e07470438bebb(regime);
                    bencher.iter(|| rust_214e07470438bebb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_214E07470438BEBB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_214e07470438bebb(regime);
                    bencher.iter(|| reference_214e07470438bebb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_224CCD3D3B015E0B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_224ccd3d3b015e0b(regime);
                    bencher.iter(|| rust_224ccd3d3b015e0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_224CCD3D3B015E0B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_224ccd3d3b015e0b(regime);
                    bencher.iter(|| reference_224ccd3d3b015e0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_22C3308D22D859B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_22c3308d22d859b3(regime);
                    bencher.iter(|| rust_22c3308d22d859b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_22C3308D22D859B3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_22c3308d22d859b3(regime);
                    bencher.iter(|| reference_22c3308d22d859b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_250D29CFDFBF727F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_250d29cfdfbf727f(regime);
                    bencher.iter(|| rust_250d29cfdfbf727f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_250D29CFDFBF727F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_250d29cfdfbf727f(regime);
                    bencher.iter(|| reference_250d29cfdfbf727f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_299F5E491429F0A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_299f5e491429f0a9(regime);
                    bencher.iter(|| rust_299f5e491429f0a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_299F5E491429F0A9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_299f5e491429f0a9(regime);
                    bencher.iter(|| reference_299f5e491429f0a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2A45D8656202DD6A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2a45d8656202dd6a(regime);
                    bencher.iter(|| rust_2a45d8656202dd6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2A45D8656202DD6A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2a45d8656202dd6a(regime);
                    bencher.iter(|| reference_2a45d8656202dd6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2B9FFF192BD4C83E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2b9fff192bd4c83e(regime);
                    bencher.iter(|| rust_2b9fff192bd4c83e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2B9FFF192BD4C83E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2b9fff192bd4c83e(regime);
                    bencher.iter(|| reference_2b9fff192bd4c83e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2DDFF27DFCC101F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2ddff27dfcc101f8(regime);
                    bencher.iter(|| rust_2ddff27dfcc101f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2DDFF27DFCC101F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2ddff27dfcc101f8(regime);
                    bencher.iter(|| reference_2ddff27dfcc101f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2E6E2E93D9F5C39E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2e6e2e93d9f5c39e(regime);
                    bencher.iter(|| rust_2e6e2e93d9f5c39e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2E6E2E93D9F5C39E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2e6e2e93d9f5c39e(regime);
                    bencher.iter(|| reference_2e6e2e93d9f5c39e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2E9DC6803F7D6127.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2e9dc6803f7d6127(regime);
                    bencher.iter(|| rust_2e9dc6803f7d6127(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2E9DC6803F7D6127.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2e9dc6803f7d6127(regime);
                    bencher.iter(|| reference_2e9dc6803f7d6127(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2F7C4CD2D2FCAABE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2f7c4cd2d2fcaabe(regime);
                    bencher.iter(|| rust_2f7c4cd2d2fcaabe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F7C4CD2D2FCAABE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f7c4cd2d2fcaabe(regime);
                    bencher.iter(|| reference_2f7c4cd2d2fcaabe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_33BEE7C7C9346547.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_33bee7c7c9346547(regime);
                    bencher.iter(|| rust_33bee7c7c9346547(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_33BEE7C7C9346547.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_33bee7c7c9346547(regime);
                    bencher.iter(|| reference_33bee7c7c9346547(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_34E6BAAEAD98EADA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_34e6baaead98eada(regime);
                    bencher.iter(|| rust_34e6baaead98eada(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_34E6BAAEAD98EADA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_34e6baaead98eada(regime);
                    bencher.iter(|| reference_34e6baaead98eada(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_364E934276D62045.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_364e934276d62045(regime);
                    bencher.iter(|| rust_364e934276d62045(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_364E934276D62045.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_364e934276d62045(regime);
                    bencher.iter(|| reference_364e934276d62045(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_370578837B52E4E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_370578837b52e4e4(regime);
                    bencher.iter(|| rust_370578837b52e4e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_370578837B52E4E4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_370578837b52e4e4(regime);
                    bencher.iter(|| reference_370578837b52e4e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_38A94CA98F28DF5C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_38a94ca98f28df5c(regime);
                    bencher.iter(|| rust_38a94ca98f28df5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_38A94CA98F28DF5C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_38a94ca98f28df5c(regime);
                    bencher.iter(|| reference_38a94ca98f28df5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_394D16E46CD6FCA1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_394d16e46cd6fca1(regime);
                    bencher.iter(|| rust_394d16e46cd6fca1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_394D16E46CD6FCA1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_394d16e46cd6fca1(regime);
                    bencher.iter(|| reference_394d16e46cd6fca1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_39938159C7A334F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_39938159c7a334f7(regime);
                    bencher.iter(|| rust_39938159c7a334f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_39938159C7A334F7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_39938159c7a334f7(regime);
                    bencher.iter(|| reference_39938159c7a334f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3A8E25EC2F846934.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3a8e25ec2f846934(regime);
                    bencher.iter(|| rust_3a8e25ec2f846934(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3A8E25EC2F846934.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3a8e25ec2f846934(regime);
                    bencher.iter(|| reference_3a8e25ec2f846934(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3AB91766BA9B6FA3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3ab91766ba9b6fa3(regime);
                    bencher.iter(|| rust_3ab91766ba9b6fa3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3AB91766BA9B6FA3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3ab91766ba9b6fa3(regime);
                    bencher.iter(|| reference_3ab91766ba9b6fa3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3AE247C78C8FB614.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3ae247c78c8fb614(regime);
                    bencher.iter(|| rust_3ae247c78c8fb614(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3AE247C78C8FB614.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3ae247c78c8fb614(regime);
                    bencher.iter(|| reference_3ae247c78c8fb614(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3BDFBAFF67DE2FD5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3bdfbaff67de2fd5(regime);
                    bencher.iter(|| rust_3bdfbaff67de2fd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3BDFBAFF67DE2FD5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3bdfbaff67de2fd5(regime);
                    bencher.iter(|| reference_3bdfbaff67de2fd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3C60DEF80C87053B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3c60def80c87053b(regime);
                    bencher.iter(|| rust_3c60def80c87053b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3C60DEF80C87053B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3c60def80c87053b(regime);
                    bencher.iter(|| reference_3c60def80c87053b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4140D398E62709E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4140d398e62709e5(regime);
                    bencher.iter(|| rust_4140d398e62709e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4140D398E62709E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4140d398e62709e5(regime);
                    bencher.iter(|| reference_4140d398e62709e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_414DDEF88EA12F89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_414ddef88ea12f89(regime);
                    bencher.iter(|| rust_414ddef88ea12f89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_414DDEF88EA12F89.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_414ddef88ea12f89(regime);
                    bencher.iter(|| reference_414ddef88ea12f89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_41680219C9560C62.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_41680219c9560c62(regime);
                    bencher.iter(|| rust_41680219c9560c62(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_41680219C9560C62.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_41680219c9560c62(regime);
                    bencher.iter(|| reference_41680219c9560c62(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_43F300A1E887B7A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_43f300a1e887b7a8(regime);
                    bencher.iter(|| rust_43f300a1e887b7a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_43F300A1E887B7A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_43f300a1e887b7a8(regime);
                    bencher.iter(|| reference_43f300a1e887b7a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4482BBB4BCD8C027.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4482bbb4bcd8c027(regime);
                    bencher.iter(|| rust_4482bbb4bcd8c027(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4482BBB4BCD8C027.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4482bbb4bcd8c027(regime);
                    bencher.iter(|| reference_4482bbb4bcd8c027(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4523CC8792BDBC80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4523cc8792bdbc80(regime);
                    bencher.iter(|| rust_4523cc8792bdbc80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4523CC8792BDBC80.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4523cc8792bdbc80(regime);
                    bencher.iter(|| reference_4523cc8792bdbc80(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_1F4F9FA2CE9016EA , REFERENCE_1F4F9FA2CE9016EA , RUST_1F4FA0A2CE90189D , REFERENCE_1F4FA0A2CE90189D , RUST_2089D36D240CFF40 , REFERENCE_2089D36D240CFF40 , RUST_214E07470438BEBB , REFERENCE_214E07470438BEBB , RUST_224CCD3D3B015E0B , REFERENCE_224CCD3D3B015E0B , RUST_22C3308D22D859B3 , REFERENCE_22C3308D22D859B3 , RUST_250D29CFDFBF727F , REFERENCE_250D29CFDFBF727F , RUST_299F5E491429F0A9 , REFERENCE_299F5E491429F0A9 , RUST_2A45D8656202DD6A , REFERENCE_2A45D8656202DD6A , RUST_2B9FFF192BD4C83E , REFERENCE_2B9FFF192BD4C83E , RUST_2DDFF27DFCC101F8 , REFERENCE_2DDFF27DFCC101F8 , RUST_2E6E2E93D9F5C39E , REFERENCE_2E6E2E93D9F5C39E , RUST_2E9DC6803F7D6127 , REFERENCE_2E9DC6803F7D6127 , RUST_2F7C4CD2D2FCAABE , REFERENCE_2F7C4CD2D2FCAABE , RUST_33BEE7C7C9346547 , REFERENCE_33BEE7C7C9346547 , RUST_34E6BAAEAD98EADA , REFERENCE_34E6BAAEAD98EADA , RUST_364E934276D62045 , REFERENCE_364E934276D62045 , RUST_370578837B52E4E4 , REFERENCE_370578837B52E4E4 , RUST_38A94CA98F28DF5C , REFERENCE_38A94CA98F28DF5C , RUST_394D16E46CD6FCA1 , REFERENCE_394D16E46CD6FCA1 , RUST_39938159C7A334F7 , REFERENCE_39938159C7A334F7 , RUST_3A8E25EC2F846934 , REFERENCE_3A8E25EC2F846934 , RUST_3AB91766BA9B6FA3 , REFERENCE_3AB91766BA9B6FA3 , RUST_3AE247C78C8FB614 , REFERENCE_3AE247C78C8FB614 , RUST_3BDFBAFF67DE2FD5 , REFERENCE_3BDFBAFF67DE2FD5 , RUST_3C60DEF80C87053B , REFERENCE_3C60DEF80C87053B , RUST_4140D398E62709E5 , REFERENCE_4140D398E62709E5 , RUST_414DDEF88EA12F89 , REFERENCE_414DDEF88EA12F89 , RUST_41680219C9560C62 , REFERENCE_41680219C9560C62 , RUST_43F300A1E887B7A8 , REFERENCE_43F300A1E887B7A8 , RUST_4482BBB4BCD8C027 , REFERENCE_4482BBB4BCD8C027 , RUST_4523CC8792BDBC80 , REFERENCE_4523CC8792BDBC80] , } , } ,);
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
