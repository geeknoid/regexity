//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_literal_ascii_006";
regexity::regex!(
    Native0,
    "\\$hmrDownloadUpdateHandlers\\$",
    dialect = JavaScript
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\$hmrDownloadUpdateHandlers\\$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "---", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "---", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "-->", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "-->", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "react-native", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "react-native", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "<\\/html>", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "<\\/html>", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "calc\\(", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "calc\\(", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "esm-browser", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "esm-browser", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, ",\\)", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, ",\\)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\[id\\]", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\[id\\]", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "=<BRACES>", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "=<BRACES>", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "OculusBrowser", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "OculusBrowser", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "__PURE__", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "__PURE__", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "css-import-local-module", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "css-import-local-module", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "Android", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "Android", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\{arch\\}", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\{arch\\}", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\$ReadOnlySet", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\$ReadOnlySet", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "previously published", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "previously published", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "Public Domain", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "Public Domain", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\[publicpath\\]", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\[publicpath\\]", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "get_by_test_id", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "get_by_test_id", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\.set", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\.set", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
static ENTRIES: [support::Entry; 21usize] = [
    support::Entry {
        local: 0usize,
        index: 6333usize,
        id: "dc37ecbf29a94d60",
        pattern: "\\$hmrDownloadUpdateHandlers\\$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/hmr/HotModuleReplacementRuntimeModule.js",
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
        index: 3327usize,
        id: "de7cc417de1b3246",
        pattern: "---",
        engine: "ECMAScript RegExp",
        url: "https://github.com/puppeteer/puppeteer/blob/18d58ff50af8075115c1c15916c97c16fac45796/tools/docgen/src/custom_markdown_documenter.ts",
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
        index: 3335usize,
        id: "de7cd317de1b4bc3",
        pattern: "-->",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/1-parse/read/style.js",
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
        index: 13687usize,
        id: "dfff99aeea3237e0",
        pattern: "react-native",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/babel.config.js",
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
        index: 4328usize,
        id: "e2adb1236ab39527",
        pattern: "<\\/html>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/html.ts",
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
        index: 13134usize,
        id: "e2f32899892d79f0",
        pattern: "calc\\(",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 13240usize,
        id: "e4e3232bf73ab719",
        pattern: "esm-browser",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/rollup.config.js",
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
        index: 3276usize,
        id: "e6130d17e21972f4",
        pattern: ",\\)",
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
        index: 7442usize,
        id: "e74e9d154ba037ca",
        pattern: "\\[id\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/ModuleFilenameHelpers.js",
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
        index: 4491usize,
        id: "eab9239f01709336",
        pattern: "=<BRACES>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro-prism/src/plugin.ts",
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
        index: 5035usize,
        id: "ed8cfd8fd45725ea",
        pattern: "OculusBrowser",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/renderers/webgl-fallback/WebGLBackend.js",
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
        index: 13001usize,
        id: "ee7ffd17031f51d3",
        pattern: "__PURE__",
        engine: "ECMAScript RegExp",
        url: "https://github.com/chartjs/Chart.js/blob/cb02e1d207bd4c4c40b20c259017f85f26f1e30a/rollup.config.js",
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
        index: 13174usize,
        id: "ef9ed8938b0a7e77",
        pattern: "css-import-local-module",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/config/defaults.js",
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
        index: 4603usize,
        id: "efe707c1bfb1d3cc",
        pattern: "Android",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/renderers/webgpu/WebGPUBackend.js",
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
        index: 8533usize,
        id: "f0405706bf436b33",
        pattern: "\\{arch\\}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/config/lib/definitions/definitions.js",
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
        index: 6270usize,
        id: "f1e033cfc2fcbee5",
        pattern: "\\$ReadOnlySet",
        engine: "ECMAScript RegExp",
        url: "https://github.com/parcel-bundler/parcel/blob/59484858a1a0bcbb71f74088956bb437a2db6505/packages/core/types-internal/scripts/build-ts.js",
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
        index: 13662usize,
        id: "f8b0a4af2478bf21",
        pattern: "previously published",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/scripts/release.js",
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
        index: 5090usize,
        id: "f9815ab1935a7e2c",
        pattern: "Public Domain",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/Makefile.js",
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
        index: 7453usize,
        id: "fbdff3364676444d",
        pattern: "\\[publicpath\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/ManifestPlugin.js",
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
        index: 13315usize,
        id: "fd6eb12522fb54f6",
        pattern: "get_by_test_id",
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
        index: 6768usize,
        id: "fe2073a51bcb7b55",
        pattern: "\\.set",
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
];
mod measurements {
    use super::*;
    fn setup_rust_dc37ecbf29a94d60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DC37ECBF29A94D60,
        GROUP_NAME,
        "count_rust_hmrdownloadupdatehandlers_dc37ecbf29a94d60"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dc37ecbf29a94d60)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dc37ecbf29a94d60)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dc37ecbf29a94d60)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dc37ecbf29a94d60)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dc37ecbf29a94d60)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dc37ecbf29a94d60)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dc37ecbf29a94d60)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dc37ecbf29a94d60)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dc37ecbf29a94d60)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dc37ecbf29a94d60)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dc37ecbf29a94d60)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dc37ecbf29a94d60)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dc37ecbf29a94d60)]
    fn rust_dc37ecbf29a94d60(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dc37ecbf29a94d60"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dc37ecbf29a94d60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DC37ECBF29A94D60,
        GROUP_NAME,
        "count_rust_hmrdownloadupdatehandlers_dc37ecbf29a94d60"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dc37ecbf29a94d60)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dc37ecbf29a94d60)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dc37ecbf29a94d60)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dc37ecbf29a94d60)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dc37ecbf29a94d60)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dc37ecbf29a94d60)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dc37ecbf29a94d60)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dc37ecbf29a94d60)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dc37ecbf29a94d60)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dc37ecbf29a94d60)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dc37ecbf29a94d60)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dc37ecbf29a94d60)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dc37ecbf29a94d60)]
    fn reference_dc37ecbf29a94d60(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dc37ecbf29a94d60"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_de7cc417de1b3246(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DE7CC417DE1B3246,
        GROUP_NAME,
        "count_rust_pattern_de7cc417de1b3246"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_de7cc417de1b3246)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_de7cc417de1b3246)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_de7cc417de1b3246)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_de7cc417de1b3246)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_de7cc417de1b3246)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_de7cc417de1b3246)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_de7cc417de1b3246)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_de7cc417de1b3246)]
    #[bench::space_run(args = (8usize), setup = setup_rust_de7cc417de1b3246)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_de7cc417de1b3246)]
    #[bench::alternating(args = (10usize), setup = setup_rust_de7cc417de1b3246)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_de7cc417de1b3246)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_de7cc417de1b3246)]
    fn rust_de7cc417de1b3246(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_de7cc417de1b3246"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_de7cc417de1b3246(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DE7CC417DE1B3246,
        GROUP_NAME,
        "count_rust_pattern_de7cc417de1b3246"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_de7cc417de1b3246)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_de7cc417de1b3246)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_de7cc417de1b3246)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_de7cc417de1b3246)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_de7cc417de1b3246)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_de7cc417de1b3246)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_de7cc417de1b3246)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_de7cc417de1b3246)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_de7cc417de1b3246)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_de7cc417de1b3246)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_de7cc417de1b3246)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_de7cc417de1b3246)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_de7cc417de1b3246)]
    fn reference_de7cc417de1b3246(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_de7cc417de1b3246"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_de7cd317de1b4bc3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DE7CD317DE1B4BC3,
        GROUP_NAME,
        "count_rust_pattern_de7cd317de1b4bc3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_de7cd317de1b4bc3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_de7cd317de1b4bc3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_de7cd317de1b4bc3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_de7cd317de1b4bc3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_de7cd317de1b4bc3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_de7cd317de1b4bc3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_de7cd317de1b4bc3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_de7cd317de1b4bc3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_de7cd317de1b4bc3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_de7cd317de1b4bc3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_de7cd317de1b4bc3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_de7cd317de1b4bc3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_de7cd317de1b4bc3)]
    fn rust_de7cd317de1b4bc3(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_de7cd317de1b4bc3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_de7cd317de1b4bc3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DE7CD317DE1B4BC3,
        GROUP_NAME,
        "count_rust_pattern_de7cd317de1b4bc3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_de7cd317de1b4bc3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_de7cd317de1b4bc3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_de7cd317de1b4bc3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_de7cd317de1b4bc3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_de7cd317de1b4bc3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_de7cd317de1b4bc3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_de7cd317de1b4bc3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_de7cd317de1b4bc3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_de7cd317de1b4bc3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_de7cd317de1b4bc3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_de7cd317de1b4bc3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_de7cd317de1b4bc3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_de7cd317de1b4bc3)]
    fn reference_de7cd317de1b4bc3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_de7cd317de1b4bc3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dfff99aeea3237e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DFFF99AEEA3237E0,
        GROUP_NAME,
        "count_rust_react_native_dfff99aeea3237e0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dfff99aeea3237e0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dfff99aeea3237e0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dfff99aeea3237e0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dfff99aeea3237e0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dfff99aeea3237e0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dfff99aeea3237e0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dfff99aeea3237e0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dfff99aeea3237e0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dfff99aeea3237e0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dfff99aeea3237e0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dfff99aeea3237e0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dfff99aeea3237e0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dfff99aeea3237e0)]
    fn rust_dfff99aeea3237e0(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dfff99aeea3237e0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dfff99aeea3237e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DFFF99AEEA3237E0,
        GROUP_NAME,
        "count_rust_react_native_dfff99aeea3237e0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dfff99aeea3237e0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dfff99aeea3237e0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dfff99aeea3237e0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dfff99aeea3237e0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dfff99aeea3237e0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dfff99aeea3237e0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dfff99aeea3237e0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dfff99aeea3237e0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dfff99aeea3237e0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dfff99aeea3237e0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dfff99aeea3237e0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dfff99aeea3237e0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dfff99aeea3237e0)]
    fn reference_dfff99aeea3237e0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dfff99aeea3237e0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e2adb1236ab39527(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E2ADB1236AB39527, GROUP_NAME, "count_rust_html_e2adb1236ab39527")]
    #[bench::empty(args = (0usize), setup = setup_rust_e2adb1236ab39527)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e2adb1236ab39527)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e2adb1236ab39527)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e2adb1236ab39527)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e2adb1236ab39527)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e2adb1236ab39527)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e2adb1236ab39527)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e2adb1236ab39527)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e2adb1236ab39527)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e2adb1236ab39527)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e2adb1236ab39527)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e2adb1236ab39527)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e2adb1236ab39527)]
    fn rust_e2adb1236ab39527(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e2adb1236ab39527"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e2adb1236ab39527(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E2ADB1236AB39527,
        GROUP_NAME,
        "count_rust_html_e2adb1236ab39527"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e2adb1236ab39527)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e2adb1236ab39527)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e2adb1236ab39527)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e2adb1236ab39527)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e2adb1236ab39527)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e2adb1236ab39527)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e2adb1236ab39527)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e2adb1236ab39527)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e2adb1236ab39527)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e2adb1236ab39527)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e2adb1236ab39527)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e2adb1236ab39527)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e2adb1236ab39527)]
    fn reference_e2adb1236ab39527(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e2adb1236ab39527"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e2f32899892d79f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E2F32899892D79F0, GROUP_NAME, "count_rust_calc_e2f32899892d79f0")]
    #[bench::empty(args = (0usize), setup = setup_rust_e2f32899892d79f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e2f32899892d79f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e2f32899892d79f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e2f32899892d79f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e2f32899892d79f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e2f32899892d79f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e2f32899892d79f0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e2f32899892d79f0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e2f32899892d79f0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e2f32899892d79f0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e2f32899892d79f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e2f32899892d79f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e2f32899892d79f0)]
    fn rust_e2f32899892d79f0(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e2f32899892d79f0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e2f32899892d79f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E2F32899892D79F0,
        GROUP_NAME,
        "count_rust_calc_e2f32899892d79f0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e2f32899892d79f0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e2f32899892d79f0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e2f32899892d79f0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e2f32899892d79f0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e2f32899892d79f0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e2f32899892d79f0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e2f32899892d79f0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e2f32899892d79f0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e2f32899892d79f0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e2f32899892d79f0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e2f32899892d79f0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e2f32899892d79f0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e2f32899892d79f0)]
    fn reference_e2f32899892d79f0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e2f32899892d79f0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e4e3232bf73ab719(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E4E3232BF73AB719,
        GROUP_NAME,
        "count_rust_esm_browser_e4e3232bf73ab719"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e4e3232bf73ab719)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e4e3232bf73ab719)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e4e3232bf73ab719)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e4e3232bf73ab719)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e4e3232bf73ab719)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e4e3232bf73ab719)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e4e3232bf73ab719)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e4e3232bf73ab719)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e4e3232bf73ab719)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e4e3232bf73ab719)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e4e3232bf73ab719)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e4e3232bf73ab719)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e4e3232bf73ab719)]
    fn rust_e4e3232bf73ab719(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e4e3232bf73ab719"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e4e3232bf73ab719(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E4E3232BF73AB719,
        GROUP_NAME,
        "count_rust_esm_browser_e4e3232bf73ab719"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e4e3232bf73ab719)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e4e3232bf73ab719)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e4e3232bf73ab719)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e4e3232bf73ab719)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e4e3232bf73ab719)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e4e3232bf73ab719)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e4e3232bf73ab719)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e4e3232bf73ab719)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e4e3232bf73ab719)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e4e3232bf73ab719)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e4e3232bf73ab719)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e4e3232bf73ab719)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e4e3232bf73ab719)]
    fn reference_e4e3232bf73ab719(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e4e3232bf73ab719"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e6130d17e21972f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E6130D17E21972F4,
        GROUP_NAME,
        "count_rust_pattern_e6130d17e21972f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e6130d17e21972f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e6130d17e21972f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e6130d17e21972f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e6130d17e21972f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e6130d17e21972f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e6130d17e21972f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e6130d17e21972f4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e6130d17e21972f4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e6130d17e21972f4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e6130d17e21972f4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e6130d17e21972f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e6130d17e21972f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e6130d17e21972f4)]
    fn rust_e6130d17e21972f4(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e6130d17e21972f4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e6130d17e21972f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E6130D17E21972F4,
        GROUP_NAME,
        "count_rust_pattern_e6130d17e21972f4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e6130d17e21972f4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e6130d17e21972f4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e6130d17e21972f4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e6130d17e21972f4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e6130d17e21972f4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e6130d17e21972f4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e6130d17e21972f4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e6130d17e21972f4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e6130d17e21972f4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e6130d17e21972f4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e6130d17e21972f4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e6130d17e21972f4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e6130d17e21972f4)]
    fn reference_e6130d17e21972f4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e6130d17e21972f4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e74e9d154ba037ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E74E9D154BA037CA, GROUP_NAME, "count_rust_id_e74e9d154ba037ca")]
    #[bench::empty(args = (0usize), setup = setup_rust_e74e9d154ba037ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e74e9d154ba037ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e74e9d154ba037ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e74e9d154ba037ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e74e9d154ba037ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e74e9d154ba037ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e74e9d154ba037ca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e74e9d154ba037ca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e74e9d154ba037ca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e74e9d154ba037ca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e74e9d154ba037ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e74e9d154ba037ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e74e9d154ba037ca)]
    fn rust_e74e9d154ba037ca(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e74e9d154ba037ca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e74e9d154ba037ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E74E9D154BA037CA,
        GROUP_NAME,
        "count_rust_id_e74e9d154ba037ca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e74e9d154ba037ca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e74e9d154ba037ca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e74e9d154ba037ca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e74e9d154ba037ca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e74e9d154ba037ca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e74e9d154ba037ca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e74e9d154ba037ca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e74e9d154ba037ca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e74e9d154ba037ca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e74e9d154ba037ca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e74e9d154ba037ca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e74e9d154ba037ca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e74e9d154ba037ca)]
    fn reference_e74e9d154ba037ca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e74e9d154ba037ca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eab9239f01709336(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EAB9239F01709336,
        GROUP_NAME,
        "count_rust_braces_eab9239f01709336"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eab9239f01709336)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eab9239f01709336)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eab9239f01709336)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eab9239f01709336)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eab9239f01709336)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eab9239f01709336)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eab9239f01709336)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eab9239f01709336)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eab9239f01709336)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eab9239f01709336)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eab9239f01709336)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eab9239f01709336)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eab9239f01709336)]
    fn rust_eab9239f01709336(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eab9239f01709336"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eab9239f01709336(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EAB9239F01709336,
        GROUP_NAME,
        "count_rust_braces_eab9239f01709336"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eab9239f01709336)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eab9239f01709336)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eab9239f01709336)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eab9239f01709336)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eab9239f01709336)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eab9239f01709336)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eab9239f01709336)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eab9239f01709336)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eab9239f01709336)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eab9239f01709336)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eab9239f01709336)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eab9239f01709336)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eab9239f01709336)]
    fn reference_eab9239f01709336(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eab9239f01709336"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ed8cfd8fd45725ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ED8CFD8FD45725EA,
        GROUP_NAME,
        "count_rust_oculusbrowser_ed8cfd8fd45725ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ed8cfd8fd45725ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ed8cfd8fd45725ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ed8cfd8fd45725ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ed8cfd8fd45725ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ed8cfd8fd45725ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ed8cfd8fd45725ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ed8cfd8fd45725ea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ed8cfd8fd45725ea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ed8cfd8fd45725ea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ed8cfd8fd45725ea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ed8cfd8fd45725ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ed8cfd8fd45725ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ed8cfd8fd45725ea)]
    fn rust_ed8cfd8fd45725ea(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ed8cfd8fd45725ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ed8cfd8fd45725ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ED8CFD8FD45725EA,
        GROUP_NAME,
        "count_rust_oculusbrowser_ed8cfd8fd45725ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ed8cfd8fd45725ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ed8cfd8fd45725ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ed8cfd8fd45725ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ed8cfd8fd45725ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ed8cfd8fd45725ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ed8cfd8fd45725ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ed8cfd8fd45725ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ed8cfd8fd45725ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ed8cfd8fd45725ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ed8cfd8fd45725ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ed8cfd8fd45725ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ed8cfd8fd45725ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ed8cfd8fd45725ea)]
    fn reference_ed8cfd8fd45725ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ed8cfd8fd45725ea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ee7ffd17031f51d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EE7FFD17031F51D3, GROUP_NAME, "count_rust_pure_ee7ffd17031f51d3")]
    #[bench::empty(args = (0usize), setup = setup_rust_ee7ffd17031f51d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ee7ffd17031f51d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ee7ffd17031f51d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ee7ffd17031f51d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ee7ffd17031f51d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ee7ffd17031f51d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ee7ffd17031f51d3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ee7ffd17031f51d3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ee7ffd17031f51d3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ee7ffd17031f51d3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ee7ffd17031f51d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ee7ffd17031f51d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ee7ffd17031f51d3)]
    fn rust_ee7ffd17031f51d3(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ee7ffd17031f51d3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ee7ffd17031f51d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EE7FFD17031F51D3,
        GROUP_NAME,
        "count_rust_pure_ee7ffd17031f51d3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ee7ffd17031f51d3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ee7ffd17031f51d3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ee7ffd17031f51d3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ee7ffd17031f51d3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ee7ffd17031f51d3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ee7ffd17031f51d3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ee7ffd17031f51d3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ee7ffd17031f51d3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ee7ffd17031f51d3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ee7ffd17031f51d3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ee7ffd17031f51d3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ee7ffd17031f51d3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ee7ffd17031f51d3)]
    fn reference_ee7ffd17031f51d3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ee7ffd17031f51d3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ef9ed8938b0a7e77(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EF9ED8938B0A7E77,
        GROUP_NAME,
        "count_rust_css_import_local_module_ef9ed8938b0a7e77"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ef9ed8938b0a7e77)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ef9ed8938b0a7e77)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ef9ed8938b0a7e77)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ef9ed8938b0a7e77)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ef9ed8938b0a7e77)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ef9ed8938b0a7e77)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ef9ed8938b0a7e77)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ef9ed8938b0a7e77)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ef9ed8938b0a7e77)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ef9ed8938b0a7e77)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ef9ed8938b0a7e77)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ef9ed8938b0a7e77)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ef9ed8938b0a7e77)]
    fn rust_ef9ed8938b0a7e77(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ef9ed8938b0a7e77"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ef9ed8938b0a7e77(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EF9ED8938B0A7E77,
        GROUP_NAME,
        "count_rust_css_import_local_module_ef9ed8938b0a7e77"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ef9ed8938b0a7e77)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ef9ed8938b0a7e77)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ef9ed8938b0a7e77)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ef9ed8938b0a7e77)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ef9ed8938b0a7e77)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ef9ed8938b0a7e77)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ef9ed8938b0a7e77)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ef9ed8938b0a7e77)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ef9ed8938b0a7e77)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ef9ed8938b0a7e77)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ef9ed8938b0a7e77)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ef9ed8938b0a7e77)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ef9ed8938b0a7e77)]
    fn reference_ef9ed8938b0a7e77(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ef9ed8938b0a7e77"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_efe707c1bfb1d3cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EFE707C1BFB1D3CC,
        GROUP_NAME,
        "count_rust_android_efe707c1bfb1d3cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_efe707c1bfb1d3cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_efe707c1bfb1d3cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_efe707c1bfb1d3cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_efe707c1bfb1d3cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_efe707c1bfb1d3cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_efe707c1bfb1d3cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_efe707c1bfb1d3cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_efe707c1bfb1d3cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_efe707c1bfb1d3cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_efe707c1bfb1d3cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_efe707c1bfb1d3cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_efe707c1bfb1d3cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_efe707c1bfb1d3cc)]
    fn rust_efe707c1bfb1d3cc(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_efe707c1bfb1d3cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_efe707c1bfb1d3cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EFE707C1BFB1D3CC,
        GROUP_NAME,
        "count_rust_android_efe707c1bfb1d3cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_efe707c1bfb1d3cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_efe707c1bfb1d3cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_efe707c1bfb1d3cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_efe707c1bfb1d3cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_efe707c1bfb1d3cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_efe707c1bfb1d3cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_efe707c1bfb1d3cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_efe707c1bfb1d3cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_efe707c1bfb1d3cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_efe707c1bfb1d3cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_efe707c1bfb1d3cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_efe707c1bfb1d3cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_efe707c1bfb1d3cc)]
    fn reference_efe707c1bfb1d3cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_efe707c1bfb1d3cc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f0405706bf436b33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F0405706BF436B33, GROUP_NAME, "count_rust_arch_f0405706bf436b33")]
    #[bench::empty(args = (0usize), setup = setup_rust_f0405706bf436b33)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f0405706bf436b33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f0405706bf436b33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f0405706bf436b33)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f0405706bf436b33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f0405706bf436b33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f0405706bf436b33)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f0405706bf436b33)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f0405706bf436b33)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f0405706bf436b33)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f0405706bf436b33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f0405706bf436b33)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f0405706bf436b33)]
    fn rust_f0405706bf436b33(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f0405706bf436b33"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f0405706bf436b33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F0405706BF436B33,
        GROUP_NAME,
        "count_rust_arch_f0405706bf436b33"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f0405706bf436b33)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f0405706bf436b33)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f0405706bf436b33)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f0405706bf436b33)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f0405706bf436b33)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f0405706bf436b33)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f0405706bf436b33)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f0405706bf436b33)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f0405706bf436b33)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f0405706bf436b33)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f0405706bf436b33)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f0405706bf436b33)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f0405706bf436b33)]
    fn reference_f0405706bf436b33(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f0405706bf436b33"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f1e033cfc2fcbee5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F1E033CFC2FCBEE5,
        GROUP_NAME,
        "count_rust_readonlyset_f1e033cfc2fcbee5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f1e033cfc2fcbee5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f1e033cfc2fcbee5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f1e033cfc2fcbee5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f1e033cfc2fcbee5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f1e033cfc2fcbee5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f1e033cfc2fcbee5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f1e033cfc2fcbee5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f1e033cfc2fcbee5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f1e033cfc2fcbee5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f1e033cfc2fcbee5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f1e033cfc2fcbee5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f1e033cfc2fcbee5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f1e033cfc2fcbee5)]
    fn rust_f1e033cfc2fcbee5(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f1e033cfc2fcbee5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f1e033cfc2fcbee5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F1E033CFC2FCBEE5,
        GROUP_NAME,
        "count_rust_readonlyset_f1e033cfc2fcbee5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f1e033cfc2fcbee5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f1e033cfc2fcbee5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f1e033cfc2fcbee5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f1e033cfc2fcbee5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f1e033cfc2fcbee5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f1e033cfc2fcbee5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f1e033cfc2fcbee5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f1e033cfc2fcbee5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f1e033cfc2fcbee5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f1e033cfc2fcbee5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f1e033cfc2fcbee5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f1e033cfc2fcbee5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f1e033cfc2fcbee5)]
    fn reference_f1e033cfc2fcbee5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f1e033cfc2fcbee5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f8b0a4af2478bf21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F8B0A4AF2478BF21,
        GROUP_NAME,
        "count_rust_previously_published_f8b0a4af2478bf21"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f8b0a4af2478bf21)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f8b0a4af2478bf21)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f8b0a4af2478bf21)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f8b0a4af2478bf21)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f8b0a4af2478bf21)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f8b0a4af2478bf21)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f8b0a4af2478bf21)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f8b0a4af2478bf21)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f8b0a4af2478bf21)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f8b0a4af2478bf21)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f8b0a4af2478bf21)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f8b0a4af2478bf21)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f8b0a4af2478bf21)]
    fn rust_f8b0a4af2478bf21(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f8b0a4af2478bf21"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f8b0a4af2478bf21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F8B0A4AF2478BF21,
        GROUP_NAME,
        "count_rust_previously_published_f8b0a4af2478bf21"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f8b0a4af2478bf21)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f8b0a4af2478bf21)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f8b0a4af2478bf21)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f8b0a4af2478bf21)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f8b0a4af2478bf21)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f8b0a4af2478bf21)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f8b0a4af2478bf21)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f8b0a4af2478bf21)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f8b0a4af2478bf21)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f8b0a4af2478bf21)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f8b0a4af2478bf21)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f8b0a4af2478bf21)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f8b0a4af2478bf21)]
    fn reference_f8b0a4af2478bf21(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f8b0a4af2478bf21"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f9815ab1935a7e2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F9815AB1935A7E2C,
        GROUP_NAME,
        "count_rust_public_domain_f9815ab1935a7e2c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f9815ab1935a7e2c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f9815ab1935a7e2c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f9815ab1935a7e2c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f9815ab1935a7e2c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f9815ab1935a7e2c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f9815ab1935a7e2c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f9815ab1935a7e2c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f9815ab1935a7e2c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f9815ab1935a7e2c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f9815ab1935a7e2c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f9815ab1935a7e2c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f9815ab1935a7e2c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f9815ab1935a7e2c)]
    fn rust_f9815ab1935a7e2c(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f9815ab1935a7e2c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f9815ab1935a7e2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F9815AB1935A7E2C,
        GROUP_NAME,
        "count_rust_public_domain_f9815ab1935a7e2c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f9815ab1935a7e2c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f9815ab1935a7e2c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f9815ab1935a7e2c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f9815ab1935a7e2c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f9815ab1935a7e2c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f9815ab1935a7e2c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f9815ab1935a7e2c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f9815ab1935a7e2c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f9815ab1935a7e2c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f9815ab1935a7e2c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f9815ab1935a7e2c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f9815ab1935a7e2c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f9815ab1935a7e2c)]
    fn reference_f9815ab1935a7e2c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f9815ab1935a7e2c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fbdff3364676444d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FBDFF3364676444D,
        GROUP_NAME,
        "count_rust_publicpath_fbdff3364676444d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fbdff3364676444d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fbdff3364676444d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fbdff3364676444d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fbdff3364676444d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fbdff3364676444d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fbdff3364676444d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fbdff3364676444d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fbdff3364676444d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fbdff3364676444d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fbdff3364676444d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fbdff3364676444d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fbdff3364676444d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fbdff3364676444d)]
    fn rust_fbdff3364676444d(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fbdff3364676444d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fbdff3364676444d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FBDFF3364676444D,
        GROUP_NAME,
        "count_rust_publicpath_fbdff3364676444d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fbdff3364676444d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fbdff3364676444d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fbdff3364676444d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fbdff3364676444d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fbdff3364676444d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fbdff3364676444d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fbdff3364676444d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fbdff3364676444d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fbdff3364676444d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fbdff3364676444d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fbdff3364676444d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fbdff3364676444d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fbdff3364676444d)]
    fn reference_fbdff3364676444d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fbdff3364676444d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fd6eb12522fb54f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FD6EB12522FB54F6,
        GROUP_NAME,
        "count_rust_get_by_test_id_fd6eb12522fb54f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fd6eb12522fb54f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fd6eb12522fb54f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fd6eb12522fb54f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fd6eb12522fb54f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fd6eb12522fb54f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fd6eb12522fb54f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fd6eb12522fb54f6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fd6eb12522fb54f6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fd6eb12522fb54f6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fd6eb12522fb54f6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fd6eb12522fb54f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fd6eb12522fb54f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fd6eb12522fb54f6)]
    fn rust_fd6eb12522fb54f6(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fd6eb12522fb54f6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fd6eb12522fb54f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FD6EB12522FB54F6,
        GROUP_NAME,
        "count_rust_get_by_test_id_fd6eb12522fb54f6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fd6eb12522fb54f6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fd6eb12522fb54f6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fd6eb12522fb54f6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fd6eb12522fb54f6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fd6eb12522fb54f6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fd6eb12522fb54f6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fd6eb12522fb54f6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fd6eb12522fb54f6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fd6eb12522fb54f6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fd6eb12522fb54f6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fd6eb12522fb54f6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fd6eb12522fb54f6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fd6eb12522fb54f6)]
    fn reference_fd6eb12522fb54f6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fd6eb12522fb54f6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fe2073a51bcb7b55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FE2073A51BCB7B55, GROUP_NAME, "count_rust_set_fe2073a51bcb7b55")]
    #[bench::empty(args = (0usize), setup = setup_rust_fe2073a51bcb7b55)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fe2073a51bcb7b55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fe2073a51bcb7b55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fe2073a51bcb7b55)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fe2073a51bcb7b55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fe2073a51bcb7b55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fe2073a51bcb7b55)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fe2073a51bcb7b55)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fe2073a51bcb7b55)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fe2073a51bcb7b55)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fe2073a51bcb7b55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fe2073a51bcb7b55)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fe2073a51bcb7b55)]
    fn rust_fe2073a51bcb7b55(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fe2073a51bcb7b55"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fe2073a51bcb7b55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FE2073A51BCB7B55,
        GROUP_NAME,
        "count_rust_set_fe2073a51bcb7b55"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fe2073a51bcb7b55)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fe2073a51bcb7b55)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fe2073a51bcb7b55)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fe2073a51bcb7b55)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fe2073a51bcb7b55)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fe2073a51bcb7b55)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fe2073a51bcb7b55)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fe2073a51bcb7b55)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fe2073a51bcb7b55)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fe2073a51bcb7b55)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fe2073a51bcb7b55)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fe2073a51bcb7b55)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fe2073a51bcb7b55)]
    fn reference_fe2073a51bcb7b55(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fe2073a51bcb7b55"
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
                criterion::BenchmarkId::new(RUST_DC37ECBF29A94D60.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dc37ecbf29a94d60(regime);
                    bencher.iter(|| rust_dc37ecbf29a94d60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DC37ECBF29A94D60.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dc37ecbf29a94d60(regime);
                    bencher.iter(|| reference_dc37ecbf29a94d60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DE7CC417DE1B3246.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_de7cc417de1b3246(regime);
                    bencher.iter(|| rust_de7cc417de1b3246(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DE7CC417DE1B3246.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_de7cc417de1b3246(regime);
                    bencher.iter(|| reference_de7cc417de1b3246(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DE7CD317DE1B4BC3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_de7cd317de1b4bc3(regime);
                    bencher.iter(|| rust_de7cd317de1b4bc3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DE7CD317DE1B4BC3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_de7cd317de1b4bc3(regime);
                    bencher.iter(|| reference_de7cd317de1b4bc3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DFFF99AEEA3237E0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dfff99aeea3237e0(regime);
                    bencher.iter(|| rust_dfff99aeea3237e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DFFF99AEEA3237E0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dfff99aeea3237e0(regime);
                    bencher.iter(|| reference_dfff99aeea3237e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E2ADB1236AB39527.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e2adb1236ab39527(regime);
                    bencher.iter(|| rust_e2adb1236ab39527(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E2ADB1236AB39527.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e2adb1236ab39527(regime);
                    bencher.iter(|| reference_e2adb1236ab39527(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E2F32899892D79F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e2f32899892d79f0(regime);
                    bencher.iter(|| rust_e2f32899892d79f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E2F32899892D79F0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e2f32899892d79f0(regime);
                    bencher.iter(|| reference_e2f32899892d79f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E4E3232BF73AB719.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e4e3232bf73ab719(regime);
                    bencher.iter(|| rust_e4e3232bf73ab719(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E4E3232BF73AB719.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e4e3232bf73ab719(regime);
                    bencher.iter(|| reference_e4e3232bf73ab719(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E6130D17E21972F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e6130d17e21972f4(regime);
                    bencher.iter(|| rust_e6130d17e21972f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E6130D17E21972F4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e6130d17e21972f4(regime);
                    bencher.iter(|| reference_e6130d17e21972f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E74E9D154BA037CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e74e9d154ba037ca(regime);
                    bencher.iter(|| rust_e74e9d154ba037ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E74E9D154BA037CA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e74e9d154ba037ca(regime);
                    bencher.iter(|| reference_e74e9d154ba037ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EAB9239F01709336.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eab9239f01709336(regime);
                    bencher.iter(|| rust_eab9239f01709336(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EAB9239F01709336.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eab9239f01709336(regime);
                    bencher.iter(|| reference_eab9239f01709336(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ED8CFD8FD45725EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ed8cfd8fd45725ea(regime);
                    bencher.iter(|| rust_ed8cfd8fd45725ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ED8CFD8FD45725EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ed8cfd8fd45725ea(regime);
                    bencher.iter(|| reference_ed8cfd8fd45725ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EE7FFD17031F51D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ee7ffd17031f51d3(regime);
                    bencher.iter(|| rust_ee7ffd17031f51d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EE7FFD17031F51D3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ee7ffd17031f51d3(regime);
                    bencher.iter(|| reference_ee7ffd17031f51d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EF9ED8938B0A7E77.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ef9ed8938b0a7e77(regime);
                    bencher.iter(|| rust_ef9ed8938b0a7e77(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EF9ED8938B0A7E77.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ef9ed8938b0a7e77(regime);
                    bencher.iter(|| reference_ef9ed8938b0a7e77(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EFE707C1BFB1D3CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_efe707c1bfb1d3cc(regime);
                    bencher.iter(|| rust_efe707c1bfb1d3cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EFE707C1BFB1D3CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_efe707c1bfb1d3cc(regime);
                    bencher.iter(|| reference_efe707c1bfb1d3cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F0405706BF436B33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f0405706bf436b33(regime);
                    bencher.iter(|| rust_f0405706bf436b33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F0405706BF436B33.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f0405706bf436b33(regime);
                    bencher.iter(|| reference_f0405706bf436b33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F1E033CFC2FCBEE5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f1e033cfc2fcbee5(regime);
                    bencher.iter(|| rust_f1e033cfc2fcbee5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F1E033CFC2FCBEE5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f1e033cfc2fcbee5(regime);
                    bencher.iter(|| reference_f1e033cfc2fcbee5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F8B0A4AF2478BF21.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f8b0a4af2478bf21(regime);
                    bencher.iter(|| rust_f8b0a4af2478bf21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F8B0A4AF2478BF21.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f8b0a4af2478bf21(regime);
                    bencher.iter(|| reference_f8b0a4af2478bf21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F9815AB1935A7E2C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f9815ab1935a7e2c(regime);
                    bencher.iter(|| rust_f9815ab1935a7e2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F9815AB1935A7E2C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f9815ab1935a7e2c(regime);
                    bencher.iter(|| reference_f9815ab1935a7e2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FBDFF3364676444D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fbdff3364676444d(regime);
                    bencher.iter(|| rust_fbdff3364676444d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FBDFF3364676444D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fbdff3364676444d(regime);
                    bencher.iter(|| reference_fbdff3364676444d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FD6EB12522FB54F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fd6eb12522fb54f6(regime);
                    bencher.iter(|| rust_fd6eb12522fb54f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FD6EB12522FB54F6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fd6eb12522fb54f6(regime);
                    bencher.iter(|| reference_fd6eb12522fb54f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FE2073A51BCB7B55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fe2073a51bcb7b55(regime);
                    bencher.iter(|| rust_fe2073a51bcb7b55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FE2073A51BCB7B55.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fe2073a51bcb7b55(regime);
                    bencher.iter(|| reference_fe2073a51bcb7b55(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_DC37ECBF29A94D60 , REFERENCE_DC37ECBF29A94D60 , RUST_DE7CC417DE1B3246 , REFERENCE_DE7CC417DE1B3246 , RUST_DE7CD317DE1B4BC3 , REFERENCE_DE7CD317DE1B4BC3 , RUST_DFFF99AEEA3237E0 , REFERENCE_DFFF99AEEA3237E0 , RUST_E2ADB1236AB39527 , REFERENCE_E2ADB1236AB39527 , RUST_E2F32899892D79F0 , REFERENCE_E2F32899892D79F0 , RUST_E4E3232BF73AB719 , REFERENCE_E4E3232BF73AB719 , RUST_E6130D17E21972F4 , REFERENCE_E6130D17E21972F4 , RUST_E74E9D154BA037CA , REFERENCE_E74E9D154BA037CA , RUST_EAB9239F01709336 , REFERENCE_EAB9239F01709336 , RUST_ED8CFD8FD45725EA , REFERENCE_ED8CFD8FD45725EA , RUST_EE7FFD17031F51D3 , REFERENCE_EE7FFD17031F51D3 , RUST_EF9ED8938B0A7E77 , REFERENCE_EF9ED8938B0A7E77 , RUST_EFE707C1BFB1D3CC , REFERENCE_EFE707C1BFB1D3CC , RUST_F0405706BF436B33 , REFERENCE_F0405706BF436B33 , RUST_F1E033CFC2FCBEE5 , REFERENCE_F1E033CFC2FCBEE5 , RUST_F8B0A4AF2478BF21 , REFERENCE_F8B0A4AF2478BF21 , RUST_F9815AB1935A7E2C , REFERENCE_F9815AB1935A7E2C , RUST_FBDFF3364676444D , REFERENCE_FBDFF3364676444D , RUST_FD6EB12522FB54F6 , REFERENCE_FD6EB12522FB54F6 , RUST_FE2073A51BCB7B55 , REFERENCE_FE2073A51BCB7B55] , } , } ,);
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
