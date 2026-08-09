//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_assertion_ascii_anchored_001";
regexity::regex!(Native0, "^license", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^license", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^licence", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^licence", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^function MDXContent\\(", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^function MDXContent\\(", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^%40", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^%40", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^devServer in WebpackOptions ",
    dialect = JavaScript
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^devServer in WebpackOptions ", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^copying", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^copying", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^sampler", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^sampler", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^--- ", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^--- ", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^ssh:", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^ssh:", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^module-", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^module-", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^Update copyright year", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^Update copyright year", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^virtual:", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^virtual:", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^tsx\\/", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^tsx\\/", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^~\\/", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^~\\/", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^\\/virtual:", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^\\/virtual:", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^@vitejs\\/devtools\\/", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^@vitejs\\/devtools\\/", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^Update actions\\/", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^Update actions\\/", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^ssh:\\/\\/", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^ssh:\\/\\/", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^workspace:", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^workspace:", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^multipart\\/form-data", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^multipart\\/form-data", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^find", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^find", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^test", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^test", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^yarn-error\\.log", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^yarn-error\\.log", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^dev", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^dev", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^\\)\\]\\}'", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^\\)\\]\\}'", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^node:", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^node:", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^https:\\/\\/", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^https:\\/\\/", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^npm_config_", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^npm_config_", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^require\\(", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^require\\(", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^refs\\/tags\\/", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^refs\\/tags\\/", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^\\\\\\\\", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^\\\\\\\\", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^git\\+https:", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^git\\+https:", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 12700usize,
        id: "34a669a20f6cd908",
        pattern: "^license",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/license.ts",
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
        index: 12699usize,
        id: "34dc49a20f9a3218",
        pattern: "^licence",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/license.ts",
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
        index: 12525usize,
        id: "38a4bfac0fbe6c7f",
        pattern: "^function MDXContent\\(",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/mdx/src/satteri/index.ts",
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
        index: 8710usize,
        id: "3a434a4d3f59d068",
        pattern: "^%40",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/registry-access/commands/src/access.ts",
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
        index: 12472usize,
        id: "3a4955a2dea00273",
        pattern: "^devServer in WebpackOptions ",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/generate-types-config.js",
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
        index: 12425usize,
        id: "3de470ae5df53d80",
        pattern: "^copying",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/license.ts",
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
        index: 12838usize,
        id: "449a7d9c597d9cdb",
        pattern: "^sampler",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/nodes/accessors/TextureNode.js",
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
        index: 10312usize,
        id: "46986e866dfd1656",
        pattern: "^--- ",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-compat/extra/typescript/gen-typescript-patch.js",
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
        index: 12855usize,
        id: "47626ecd956f469d",
        pattern: "^ssh:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-git/sources/gitUtils.ts",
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
        index: 12716usize,
        id: "480f9c5f3fce1e3c",
        pattern: "^module-",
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
        index: 10879usize,
        id: "4ba7cee0a2636c92",
        pattern: "^Update copyright year",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/utils/changelog.js",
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
        index: 12941usize,
        id: "4c92ba4ad2190a4e",
        pattern: "^virtual:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/resolve.ts",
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
        index: 12882usize,
        id: "4c9f2fb67c1685e5",
        pattern: "^tsx\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/rolldown.config.ts",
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
        index: 12973usize,
        id: "4df9cc4efd5d6024",
        pattern: "^~\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/config/lib/parse-field.js",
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
        index: 11846usize,
        id: "50ac178563876acb",
        pattern: "^\\/virtual:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/resolve.ts",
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
        index: 10664usize,
        id: "517f160479a2c940",
        pattern: "^@vitejs\\/devtools\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/rolldown.config.ts",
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
        index: 10878usize,
        id: "564f41a48b93bdce",
        pattern: "^Update actions\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/utils/changelog.js",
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
        index: 12856usize,
        id: "5724ba05663eb275",
        pattern: "^ssh:\\/\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/rollupLicensePlugin.ts",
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
        index: 12953usize,
        id: "5770c22257d789a8",
        pattern: "^workspace:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/deps/peer-range/src/index.ts",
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
        index: 12725usize,
        id: "5f9809b4ab097b63",
        pattern: "^multipart\\/form-data",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/adapters/fetch.js",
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
        index: 12515usize,
        id: "62e8a87391c15dce",
        pattern: "^find",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lodash.js",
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
        index: 12870usize,
        id: "63ecd2e5981d0999",
        pattern: "^test",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/libnpmversion/map.js",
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
        index: 12959usize,
        id: "6e8b9f61c31af2b4",
        pattern: "^yarn-error\\.log",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/create-astro/src/actions/shared.ts",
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
        index: 12471usize,
        id: "6ec4794e7f8181a8",
        pattern: "^dev",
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
        index: 11740usize,
        id: "6fc6bf56db1d4be7",
        pattern: "^\\)\\]\\}'",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/util/extractSourceMap.js",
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
        index: 12734usize,
        id: "75ddcd1d19c801c9",
        pattern: "^node:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/cypress.config.js",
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
        index: 12612usize,
        id: "77a0c7d84f0f164c",
        pattern: "^https:\\/\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/libnpmpublish/lib/publish.js",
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
        index: 12745usize,
        id: "78cf749bb661757a",
        pattern: "^npm_config_",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/config/lib/index.js",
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
        index: 12830usize,
        id: "78f4419b379419a4",
        pattern: "^require\\(",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/padding-line-between-statements.js",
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
        index: 12824usize,
        id: "7b1e7bc91a0a219e",
        pattern: "^refs\\/tags\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/resolving/git-resolver/src/index.ts",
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
        index: 11939usize,
        id: "7e674b1fd65252c1",
        pattern: "^\\\\\\\\",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-resolve/src/nodeModulesPaths.ts",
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
        index: 12546usize,
        id: "8100b756dcc42f47",
        pattern: "^git\\+https:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-git/sources/utils/normalizeRepoUrl.ts",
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
    fn setup_rust_34a669a20f6cd908(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_34A669A20F6CD908,
        GROUP_NAME,
        "count_rust_license_34a669a20f6cd908"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_34a669a20f6cd908)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_34a669a20f6cd908)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_34a669a20f6cd908)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_34a669a20f6cd908)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_34a669a20f6cd908)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_34a669a20f6cd908)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_34a669a20f6cd908)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_34a669a20f6cd908)]
    #[bench::space_run(args = (8usize), setup = setup_rust_34a669a20f6cd908)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_34a669a20f6cd908)]
    #[bench::alternating(args = (10usize), setup = setup_rust_34a669a20f6cd908)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_34a669a20f6cd908)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_34a669a20f6cd908)]
    fn rust_34a669a20f6cd908(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_34a669a20f6cd908"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_34a669a20f6cd908(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_34A669A20F6CD908,
        GROUP_NAME,
        "count_rust_license_34a669a20f6cd908"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_34a669a20f6cd908)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_34a669a20f6cd908)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_34a669a20f6cd908)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_34a669a20f6cd908)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_34a669a20f6cd908)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_34a669a20f6cd908)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_34a669a20f6cd908)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_34a669a20f6cd908)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_34a669a20f6cd908)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_34a669a20f6cd908)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_34a669a20f6cd908)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_34a669a20f6cd908)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_34a669a20f6cd908)]
    fn reference_34a669a20f6cd908(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_34a669a20f6cd908"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_34dc49a20f9a3218(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_34DC49A20F9A3218,
        GROUP_NAME,
        "count_rust_licence_34dc49a20f9a3218"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_34dc49a20f9a3218)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_34dc49a20f9a3218)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_34dc49a20f9a3218)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_34dc49a20f9a3218)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_34dc49a20f9a3218)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_34dc49a20f9a3218)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_34dc49a20f9a3218)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_34dc49a20f9a3218)]
    #[bench::space_run(args = (8usize), setup = setup_rust_34dc49a20f9a3218)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_34dc49a20f9a3218)]
    #[bench::alternating(args = (10usize), setup = setup_rust_34dc49a20f9a3218)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_34dc49a20f9a3218)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_34dc49a20f9a3218)]
    fn rust_34dc49a20f9a3218(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_34dc49a20f9a3218"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_34dc49a20f9a3218(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_34DC49A20F9A3218,
        GROUP_NAME,
        "count_rust_licence_34dc49a20f9a3218"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_34dc49a20f9a3218)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_34dc49a20f9a3218)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_34dc49a20f9a3218)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_34dc49a20f9a3218)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_34dc49a20f9a3218)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_34dc49a20f9a3218)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_34dc49a20f9a3218)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_34dc49a20f9a3218)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_34dc49a20f9a3218)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_34dc49a20f9a3218)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_34dc49a20f9a3218)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_34dc49a20f9a3218)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_34dc49a20f9a3218)]
    fn reference_34dc49a20f9a3218(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_34dc49a20f9a3218"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_38a4bfac0fbe6c7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_38A4BFAC0FBE6C7F,
        GROUP_NAME,
        "count_rust_function_mdxcontent_38a4bfac0fbe6c7f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_38a4bfac0fbe6c7f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_38a4bfac0fbe6c7f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_38a4bfac0fbe6c7f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_38a4bfac0fbe6c7f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_38a4bfac0fbe6c7f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_38a4bfac0fbe6c7f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_38a4bfac0fbe6c7f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_38a4bfac0fbe6c7f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_38a4bfac0fbe6c7f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_38a4bfac0fbe6c7f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_38a4bfac0fbe6c7f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_38a4bfac0fbe6c7f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_38a4bfac0fbe6c7f)]
    fn rust_38a4bfac0fbe6c7f(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_38a4bfac0fbe6c7f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_38a4bfac0fbe6c7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_38A4BFAC0FBE6C7F,
        GROUP_NAME,
        "count_rust_function_mdxcontent_38a4bfac0fbe6c7f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_38a4bfac0fbe6c7f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_38a4bfac0fbe6c7f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_38a4bfac0fbe6c7f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_38a4bfac0fbe6c7f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_38a4bfac0fbe6c7f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_38a4bfac0fbe6c7f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_38a4bfac0fbe6c7f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_38a4bfac0fbe6c7f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_38a4bfac0fbe6c7f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_38a4bfac0fbe6c7f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_38a4bfac0fbe6c7f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_38a4bfac0fbe6c7f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_38a4bfac0fbe6c7f)]
    fn reference_38a4bfac0fbe6c7f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_38a4bfac0fbe6c7f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3a434a4d3f59d068(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3A434A4D3F59D068, GROUP_NAME, "count_rust_40_3a434a4d3f59d068")]
    #[bench::empty(args = (0usize), setup = setup_rust_3a434a4d3f59d068)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3a434a4d3f59d068)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3a434a4d3f59d068)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3a434a4d3f59d068)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3a434a4d3f59d068)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3a434a4d3f59d068)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3a434a4d3f59d068)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3a434a4d3f59d068)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3a434a4d3f59d068)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3a434a4d3f59d068)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3a434a4d3f59d068)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3a434a4d3f59d068)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3a434a4d3f59d068)]
    fn rust_3a434a4d3f59d068(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3a434a4d3f59d068"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3a434a4d3f59d068(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3A434A4D3F59D068,
        GROUP_NAME,
        "count_rust_40_3a434a4d3f59d068"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3a434a4d3f59d068)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3a434a4d3f59d068)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3a434a4d3f59d068)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3a434a4d3f59d068)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3a434a4d3f59d068)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3a434a4d3f59d068)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3a434a4d3f59d068)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3a434a4d3f59d068)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3a434a4d3f59d068)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3a434a4d3f59d068)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3a434a4d3f59d068)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3a434a4d3f59d068)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3a434a4d3f59d068)]
    fn reference_3a434a4d3f59d068(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3a434a4d3f59d068"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3a4955a2dea00273(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3A4955A2DEA00273,
        GROUP_NAME,
        "count_rust_devserver_in_webpackoptions_3a4955a2dea00273"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3a4955a2dea00273)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3a4955a2dea00273)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3a4955a2dea00273)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3a4955a2dea00273)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3a4955a2dea00273)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3a4955a2dea00273)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3a4955a2dea00273)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3a4955a2dea00273)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3a4955a2dea00273)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3a4955a2dea00273)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3a4955a2dea00273)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3a4955a2dea00273)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3a4955a2dea00273)]
    fn rust_3a4955a2dea00273(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3a4955a2dea00273"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3a4955a2dea00273(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3A4955A2DEA00273,
        GROUP_NAME,
        "count_rust_devserver_in_webpackoptions_3a4955a2dea00273"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3a4955a2dea00273)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3a4955a2dea00273)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3a4955a2dea00273)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3a4955a2dea00273)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3a4955a2dea00273)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3a4955a2dea00273)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3a4955a2dea00273)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3a4955a2dea00273)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3a4955a2dea00273)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3a4955a2dea00273)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3a4955a2dea00273)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3a4955a2dea00273)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3a4955a2dea00273)]
    fn reference_3a4955a2dea00273(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3a4955a2dea00273"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3de470ae5df53d80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3DE470AE5DF53D80,
        GROUP_NAME,
        "count_rust_copying_3de470ae5df53d80"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3de470ae5df53d80)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3de470ae5df53d80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3de470ae5df53d80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3de470ae5df53d80)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3de470ae5df53d80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3de470ae5df53d80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3de470ae5df53d80)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3de470ae5df53d80)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3de470ae5df53d80)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3de470ae5df53d80)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3de470ae5df53d80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3de470ae5df53d80)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3de470ae5df53d80)]
    fn rust_3de470ae5df53d80(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3de470ae5df53d80"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3de470ae5df53d80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3DE470AE5DF53D80,
        GROUP_NAME,
        "count_rust_copying_3de470ae5df53d80"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3de470ae5df53d80)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3de470ae5df53d80)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3de470ae5df53d80)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3de470ae5df53d80)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3de470ae5df53d80)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3de470ae5df53d80)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3de470ae5df53d80)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3de470ae5df53d80)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3de470ae5df53d80)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3de470ae5df53d80)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3de470ae5df53d80)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3de470ae5df53d80)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3de470ae5df53d80)]
    fn reference_3de470ae5df53d80(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3de470ae5df53d80"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_449a7d9c597d9cdb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_449A7D9C597D9CDB,
        GROUP_NAME,
        "count_rust_sampler_449a7d9c597d9cdb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_449a7d9c597d9cdb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_449a7d9c597d9cdb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_449a7d9c597d9cdb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_449a7d9c597d9cdb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_449a7d9c597d9cdb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_449a7d9c597d9cdb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_449a7d9c597d9cdb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_449a7d9c597d9cdb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_449a7d9c597d9cdb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_449a7d9c597d9cdb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_449a7d9c597d9cdb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_449a7d9c597d9cdb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_449a7d9c597d9cdb)]
    fn rust_449a7d9c597d9cdb(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_449a7d9c597d9cdb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_449a7d9c597d9cdb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_449A7D9C597D9CDB,
        GROUP_NAME,
        "count_rust_sampler_449a7d9c597d9cdb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_449a7d9c597d9cdb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_449a7d9c597d9cdb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_449a7d9c597d9cdb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_449a7d9c597d9cdb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_449a7d9c597d9cdb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_449a7d9c597d9cdb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_449a7d9c597d9cdb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_449a7d9c597d9cdb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_449a7d9c597d9cdb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_449a7d9c597d9cdb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_449a7d9c597d9cdb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_449a7d9c597d9cdb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_449a7d9c597d9cdb)]
    fn reference_449a7d9c597d9cdb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_449a7d9c597d9cdb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_46986e866dfd1656(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_46986E866DFD1656,
        GROUP_NAME,
        "count_rust_pattern_46986e866dfd1656"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_46986e866dfd1656)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_46986e866dfd1656)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_46986e866dfd1656)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_46986e866dfd1656)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_46986e866dfd1656)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_46986e866dfd1656)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_46986e866dfd1656)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_46986e866dfd1656)]
    #[bench::space_run(args = (8usize), setup = setup_rust_46986e866dfd1656)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_46986e866dfd1656)]
    #[bench::alternating(args = (10usize), setup = setup_rust_46986e866dfd1656)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_46986e866dfd1656)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_46986e866dfd1656)]
    fn rust_46986e866dfd1656(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_46986e866dfd1656"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_46986e866dfd1656(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_46986E866DFD1656,
        GROUP_NAME,
        "count_rust_pattern_46986e866dfd1656"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_46986e866dfd1656)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_46986e866dfd1656)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_46986e866dfd1656)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_46986e866dfd1656)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_46986e866dfd1656)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_46986e866dfd1656)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_46986e866dfd1656)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_46986e866dfd1656)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_46986e866dfd1656)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_46986e866dfd1656)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_46986e866dfd1656)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_46986e866dfd1656)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_46986e866dfd1656)]
    fn reference_46986e866dfd1656(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_46986e866dfd1656"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_47626ecd956f469d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_47626ECD956F469D, GROUP_NAME, "count_rust_ssh_47626ecd956f469d")]
    #[bench::empty(args = (0usize), setup = setup_rust_47626ecd956f469d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_47626ecd956f469d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_47626ecd956f469d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_47626ecd956f469d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_47626ecd956f469d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_47626ecd956f469d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_47626ecd956f469d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_47626ecd956f469d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_47626ecd956f469d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_47626ecd956f469d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_47626ecd956f469d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_47626ecd956f469d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_47626ecd956f469d)]
    fn rust_47626ecd956f469d(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_47626ecd956f469d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_47626ecd956f469d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_47626ECD956F469D,
        GROUP_NAME,
        "count_rust_ssh_47626ecd956f469d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_47626ecd956f469d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_47626ecd956f469d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_47626ecd956f469d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_47626ecd956f469d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_47626ecd956f469d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_47626ecd956f469d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_47626ecd956f469d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_47626ecd956f469d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_47626ecd956f469d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_47626ecd956f469d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_47626ecd956f469d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_47626ecd956f469d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_47626ecd956f469d)]
    fn reference_47626ecd956f469d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_47626ecd956f469d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_480f9c5f3fce1e3c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_480F9C5F3FCE1E3C,
        GROUP_NAME,
        "count_rust_module_480f9c5f3fce1e3c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_480f9c5f3fce1e3c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_480f9c5f3fce1e3c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_480f9c5f3fce1e3c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_480f9c5f3fce1e3c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_480f9c5f3fce1e3c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_480f9c5f3fce1e3c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_480f9c5f3fce1e3c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_480f9c5f3fce1e3c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_480f9c5f3fce1e3c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_480f9c5f3fce1e3c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_480f9c5f3fce1e3c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_480f9c5f3fce1e3c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_480f9c5f3fce1e3c)]
    fn rust_480f9c5f3fce1e3c(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_480f9c5f3fce1e3c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_480f9c5f3fce1e3c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_480F9C5F3FCE1E3C,
        GROUP_NAME,
        "count_rust_module_480f9c5f3fce1e3c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_480f9c5f3fce1e3c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_480f9c5f3fce1e3c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_480f9c5f3fce1e3c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_480f9c5f3fce1e3c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_480f9c5f3fce1e3c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_480f9c5f3fce1e3c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_480f9c5f3fce1e3c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_480f9c5f3fce1e3c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_480f9c5f3fce1e3c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_480f9c5f3fce1e3c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_480f9c5f3fce1e3c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_480f9c5f3fce1e3c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_480f9c5f3fce1e3c)]
    fn reference_480f9c5f3fce1e3c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_480f9c5f3fce1e3c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4ba7cee0a2636c92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4BA7CEE0A2636C92,
        GROUP_NAME,
        "count_rust_update_copyright_year_4ba7cee0a2636c92"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4ba7cee0a2636c92)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4ba7cee0a2636c92)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4ba7cee0a2636c92)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4ba7cee0a2636c92)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4ba7cee0a2636c92)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4ba7cee0a2636c92)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4ba7cee0a2636c92)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4ba7cee0a2636c92)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4ba7cee0a2636c92)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4ba7cee0a2636c92)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4ba7cee0a2636c92)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4ba7cee0a2636c92)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4ba7cee0a2636c92)]
    fn rust_4ba7cee0a2636c92(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4ba7cee0a2636c92"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4ba7cee0a2636c92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4BA7CEE0A2636C92,
        GROUP_NAME,
        "count_rust_update_copyright_year_4ba7cee0a2636c92"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4ba7cee0a2636c92)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4ba7cee0a2636c92)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4ba7cee0a2636c92)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4ba7cee0a2636c92)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4ba7cee0a2636c92)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4ba7cee0a2636c92)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4ba7cee0a2636c92)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4ba7cee0a2636c92)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4ba7cee0a2636c92)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4ba7cee0a2636c92)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4ba7cee0a2636c92)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4ba7cee0a2636c92)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4ba7cee0a2636c92)]
    fn reference_4ba7cee0a2636c92(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4ba7cee0a2636c92"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4c92ba4ad2190a4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4C92BA4AD2190A4E,
        GROUP_NAME,
        "count_rust_virtual_4c92ba4ad2190a4e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4c92ba4ad2190a4e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4c92ba4ad2190a4e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4c92ba4ad2190a4e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4c92ba4ad2190a4e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4c92ba4ad2190a4e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4c92ba4ad2190a4e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4c92ba4ad2190a4e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4c92ba4ad2190a4e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4c92ba4ad2190a4e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4c92ba4ad2190a4e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4c92ba4ad2190a4e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4c92ba4ad2190a4e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4c92ba4ad2190a4e)]
    fn rust_4c92ba4ad2190a4e(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4c92ba4ad2190a4e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4c92ba4ad2190a4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4C92BA4AD2190A4E,
        GROUP_NAME,
        "count_rust_virtual_4c92ba4ad2190a4e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4c92ba4ad2190a4e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4c92ba4ad2190a4e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4c92ba4ad2190a4e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4c92ba4ad2190a4e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4c92ba4ad2190a4e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4c92ba4ad2190a4e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4c92ba4ad2190a4e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4c92ba4ad2190a4e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4c92ba4ad2190a4e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4c92ba4ad2190a4e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4c92ba4ad2190a4e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4c92ba4ad2190a4e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4c92ba4ad2190a4e)]
    fn reference_4c92ba4ad2190a4e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4c92ba4ad2190a4e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4c9f2fb67c1685e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4C9F2FB67C1685E5, GROUP_NAME, "count_rust_tsx_4c9f2fb67c1685e5")]
    #[bench::empty(args = (0usize), setup = setup_rust_4c9f2fb67c1685e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4c9f2fb67c1685e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4c9f2fb67c1685e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4c9f2fb67c1685e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4c9f2fb67c1685e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4c9f2fb67c1685e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4c9f2fb67c1685e5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4c9f2fb67c1685e5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4c9f2fb67c1685e5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4c9f2fb67c1685e5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4c9f2fb67c1685e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4c9f2fb67c1685e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4c9f2fb67c1685e5)]
    fn rust_4c9f2fb67c1685e5(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4c9f2fb67c1685e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4c9f2fb67c1685e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4C9F2FB67C1685E5,
        GROUP_NAME,
        "count_rust_tsx_4c9f2fb67c1685e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4c9f2fb67c1685e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4c9f2fb67c1685e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4c9f2fb67c1685e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4c9f2fb67c1685e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4c9f2fb67c1685e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4c9f2fb67c1685e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4c9f2fb67c1685e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4c9f2fb67c1685e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4c9f2fb67c1685e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4c9f2fb67c1685e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4c9f2fb67c1685e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4c9f2fb67c1685e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4c9f2fb67c1685e5)]
    fn reference_4c9f2fb67c1685e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4c9f2fb67c1685e5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4df9cc4efd5d6024(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4DF9CC4EFD5D6024,
        GROUP_NAME,
        "count_rust_pattern_4df9cc4efd5d6024"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4df9cc4efd5d6024)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4df9cc4efd5d6024)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4df9cc4efd5d6024)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4df9cc4efd5d6024)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4df9cc4efd5d6024)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4df9cc4efd5d6024)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4df9cc4efd5d6024)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4df9cc4efd5d6024)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4df9cc4efd5d6024)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4df9cc4efd5d6024)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4df9cc4efd5d6024)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4df9cc4efd5d6024)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4df9cc4efd5d6024)]
    fn rust_4df9cc4efd5d6024(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4df9cc4efd5d6024"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4df9cc4efd5d6024(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4DF9CC4EFD5D6024,
        GROUP_NAME,
        "count_rust_pattern_4df9cc4efd5d6024"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4df9cc4efd5d6024)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4df9cc4efd5d6024)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4df9cc4efd5d6024)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4df9cc4efd5d6024)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4df9cc4efd5d6024)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4df9cc4efd5d6024)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4df9cc4efd5d6024)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4df9cc4efd5d6024)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4df9cc4efd5d6024)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4df9cc4efd5d6024)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4df9cc4efd5d6024)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4df9cc4efd5d6024)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4df9cc4efd5d6024)]
    fn reference_4df9cc4efd5d6024(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4df9cc4efd5d6024"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_50ac178563876acb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_50AC178563876ACB,
        GROUP_NAME,
        "count_rust_virtual_50ac178563876acb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_50ac178563876acb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_50ac178563876acb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_50ac178563876acb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_50ac178563876acb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_50ac178563876acb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_50ac178563876acb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_50ac178563876acb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_50ac178563876acb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_50ac178563876acb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_50ac178563876acb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_50ac178563876acb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_50ac178563876acb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_50ac178563876acb)]
    fn rust_50ac178563876acb(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_50ac178563876acb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_50ac178563876acb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_50AC178563876ACB,
        GROUP_NAME,
        "count_rust_virtual_50ac178563876acb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_50ac178563876acb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_50ac178563876acb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_50ac178563876acb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_50ac178563876acb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_50ac178563876acb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_50ac178563876acb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_50ac178563876acb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_50ac178563876acb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_50ac178563876acb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_50ac178563876acb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_50ac178563876acb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_50ac178563876acb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_50ac178563876acb)]
    fn reference_50ac178563876acb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_50ac178563876acb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_517f160479a2c940(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_517F160479A2C940,
        GROUP_NAME,
        "count_rust_vitejs_devtools_517f160479a2c940"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_517f160479a2c940)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_517f160479a2c940)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_517f160479a2c940)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_517f160479a2c940)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_517f160479a2c940)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_517f160479a2c940)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_517f160479a2c940)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_517f160479a2c940)]
    #[bench::space_run(args = (8usize), setup = setup_rust_517f160479a2c940)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_517f160479a2c940)]
    #[bench::alternating(args = (10usize), setup = setup_rust_517f160479a2c940)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_517f160479a2c940)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_517f160479a2c940)]
    fn rust_517f160479a2c940(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_517f160479a2c940"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_517f160479a2c940(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_517F160479A2C940,
        GROUP_NAME,
        "count_rust_vitejs_devtools_517f160479a2c940"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_517f160479a2c940)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_517f160479a2c940)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_517f160479a2c940)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_517f160479a2c940)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_517f160479a2c940)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_517f160479a2c940)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_517f160479a2c940)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_517f160479a2c940)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_517f160479a2c940)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_517f160479a2c940)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_517f160479a2c940)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_517f160479a2c940)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_517f160479a2c940)]
    fn reference_517f160479a2c940(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_517f160479a2c940"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_564f41a48b93bdce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_564F41A48B93BDCE,
        GROUP_NAME,
        "count_rust_update_actions_564f41a48b93bdce"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_564f41a48b93bdce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_564f41a48b93bdce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_564f41a48b93bdce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_564f41a48b93bdce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_564f41a48b93bdce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_564f41a48b93bdce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_564f41a48b93bdce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_564f41a48b93bdce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_564f41a48b93bdce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_564f41a48b93bdce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_564f41a48b93bdce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_564f41a48b93bdce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_564f41a48b93bdce)]
    fn rust_564f41a48b93bdce(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_564f41a48b93bdce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_564f41a48b93bdce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_564F41A48B93BDCE,
        GROUP_NAME,
        "count_rust_update_actions_564f41a48b93bdce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_564f41a48b93bdce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_564f41a48b93bdce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_564f41a48b93bdce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_564f41a48b93bdce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_564f41a48b93bdce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_564f41a48b93bdce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_564f41a48b93bdce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_564f41a48b93bdce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_564f41a48b93bdce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_564f41a48b93bdce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_564f41a48b93bdce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_564f41a48b93bdce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_564f41a48b93bdce)]
    fn reference_564f41a48b93bdce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_564f41a48b93bdce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5724ba05663eb275(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5724BA05663EB275, GROUP_NAME, "count_rust_ssh_5724ba05663eb275")]
    #[bench::empty(args = (0usize), setup = setup_rust_5724ba05663eb275)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5724ba05663eb275)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5724ba05663eb275)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5724ba05663eb275)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5724ba05663eb275)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5724ba05663eb275)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5724ba05663eb275)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5724ba05663eb275)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5724ba05663eb275)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5724ba05663eb275)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5724ba05663eb275)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5724ba05663eb275)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5724ba05663eb275)]
    fn rust_5724ba05663eb275(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5724ba05663eb275"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5724ba05663eb275(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5724BA05663EB275,
        GROUP_NAME,
        "count_rust_ssh_5724ba05663eb275"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5724ba05663eb275)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5724ba05663eb275)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5724ba05663eb275)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5724ba05663eb275)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5724ba05663eb275)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5724ba05663eb275)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5724ba05663eb275)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5724ba05663eb275)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5724ba05663eb275)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5724ba05663eb275)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5724ba05663eb275)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5724ba05663eb275)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5724ba05663eb275)]
    fn reference_5724ba05663eb275(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5724ba05663eb275"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5770c22257d789a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5770C22257D789A8,
        GROUP_NAME,
        "count_rust_workspace_5770c22257d789a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5770c22257d789a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5770c22257d789a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5770c22257d789a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5770c22257d789a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5770c22257d789a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5770c22257d789a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5770c22257d789a8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5770c22257d789a8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5770c22257d789a8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5770c22257d789a8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5770c22257d789a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5770c22257d789a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5770c22257d789a8)]
    fn rust_5770c22257d789a8(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5770c22257d789a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5770c22257d789a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5770C22257D789A8,
        GROUP_NAME,
        "count_rust_workspace_5770c22257d789a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5770c22257d789a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5770c22257d789a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5770c22257d789a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5770c22257d789a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5770c22257d789a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5770c22257d789a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5770c22257d789a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5770c22257d789a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5770c22257d789a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5770c22257d789a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5770c22257d789a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5770c22257d789a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5770c22257d789a8)]
    fn reference_5770c22257d789a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5770c22257d789a8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5f9809b4ab097b63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5F9809B4AB097B63,
        GROUP_NAME,
        "count_rust_multipart_form_data_5f9809b4ab097b63"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5f9809b4ab097b63)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5f9809b4ab097b63)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5f9809b4ab097b63)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5f9809b4ab097b63)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5f9809b4ab097b63)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5f9809b4ab097b63)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5f9809b4ab097b63)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5f9809b4ab097b63)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5f9809b4ab097b63)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5f9809b4ab097b63)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5f9809b4ab097b63)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5f9809b4ab097b63)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5f9809b4ab097b63)]
    fn rust_5f9809b4ab097b63(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5f9809b4ab097b63"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5f9809b4ab097b63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5F9809B4AB097B63,
        GROUP_NAME,
        "count_rust_multipart_form_data_5f9809b4ab097b63"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5f9809b4ab097b63)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5f9809b4ab097b63)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5f9809b4ab097b63)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5f9809b4ab097b63)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5f9809b4ab097b63)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5f9809b4ab097b63)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5f9809b4ab097b63)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5f9809b4ab097b63)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5f9809b4ab097b63)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5f9809b4ab097b63)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5f9809b4ab097b63)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5f9809b4ab097b63)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5f9809b4ab097b63)]
    fn reference_5f9809b4ab097b63(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5f9809b4ab097b63"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_62e8a87391c15dce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_62E8A87391C15DCE, GROUP_NAME, "count_rust_find_62e8a87391c15dce")]
    #[bench::empty(args = (0usize), setup = setup_rust_62e8a87391c15dce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_62e8a87391c15dce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_62e8a87391c15dce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_62e8a87391c15dce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_62e8a87391c15dce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_62e8a87391c15dce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_62e8a87391c15dce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_62e8a87391c15dce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_62e8a87391c15dce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_62e8a87391c15dce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_62e8a87391c15dce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_62e8a87391c15dce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_62e8a87391c15dce)]
    fn rust_62e8a87391c15dce(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_62e8a87391c15dce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_62e8a87391c15dce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_62E8A87391C15DCE,
        GROUP_NAME,
        "count_rust_find_62e8a87391c15dce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_62e8a87391c15dce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_62e8a87391c15dce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_62e8a87391c15dce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_62e8a87391c15dce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_62e8a87391c15dce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_62e8a87391c15dce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_62e8a87391c15dce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_62e8a87391c15dce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_62e8a87391c15dce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_62e8a87391c15dce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_62e8a87391c15dce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_62e8a87391c15dce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_62e8a87391c15dce)]
    fn reference_62e8a87391c15dce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_62e8a87391c15dce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_63ecd2e5981d0999(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_63ECD2E5981D0999, GROUP_NAME, "count_rust_test_63ecd2e5981d0999")]
    #[bench::empty(args = (0usize), setup = setup_rust_63ecd2e5981d0999)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_63ecd2e5981d0999)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_63ecd2e5981d0999)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_63ecd2e5981d0999)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_63ecd2e5981d0999)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_63ecd2e5981d0999)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_63ecd2e5981d0999)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_63ecd2e5981d0999)]
    #[bench::space_run(args = (8usize), setup = setup_rust_63ecd2e5981d0999)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_63ecd2e5981d0999)]
    #[bench::alternating(args = (10usize), setup = setup_rust_63ecd2e5981d0999)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_63ecd2e5981d0999)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_63ecd2e5981d0999)]
    fn rust_63ecd2e5981d0999(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_63ecd2e5981d0999"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_63ecd2e5981d0999(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_63ECD2E5981D0999,
        GROUP_NAME,
        "count_rust_test_63ecd2e5981d0999"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_63ecd2e5981d0999)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_63ecd2e5981d0999)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_63ecd2e5981d0999)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_63ecd2e5981d0999)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_63ecd2e5981d0999)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_63ecd2e5981d0999)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_63ecd2e5981d0999)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_63ecd2e5981d0999)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_63ecd2e5981d0999)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_63ecd2e5981d0999)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_63ecd2e5981d0999)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_63ecd2e5981d0999)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_63ecd2e5981d0999)]
    fn reference_63ecd2e5981d0999(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_63ecd2e5981d0999"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6e8b9f61c31af2b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6E8B9F61C31AF2B4,
        GROUP_NAME,
        "count_rust_yarn_error_log_6e8b9f61c31af2b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6e8b9f61c31af2b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6e8b9f61c31af2b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6e8b9f61c31af2b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6e8b9f61c31af2b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6e8b9f61c31af2b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6e8b9f61c31af2b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6e8b9f61c31af2b4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6e8b9f61c31af2b4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6e8b9f61c31af2b4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6e8b9f61c31af2b4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6e8b9f61c31af2b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6e8b9f61c31af2b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6e8b9f61c31af2b4)]
    fn rust_6e8b9f61c31af2b4(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6e8b9f61c31af2b4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6e8b9f61c31af2b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6E8B9F61C31AF2B4,
        GROUP_NAME,
        "count_rust_yarn_error_log_6e8b9f61c31af2b4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6e8b9f61c31af2b4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6e8b9f61c31af2b4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6e8b9f61c31af2b4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6e8b9f61c31af2b4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6e8b9f61c31af2b4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6e8b9f61c31af2b4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6e8b9f61c31af2b4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6e8b9f61c31af2b4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6e8b9f61c31af2b4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6e8b9f61c31af2b4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6e8b9f61c31af2b4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6e8b9f61c31af2b4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6e8b9f61c31af2b4)]
    fn reference_6e8b9f61c31af2b4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6e8b9f61c31af2b4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6ec4794e7f8181a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6EC4794E7F8181A8, GROUP_NAME, "count_rust_dev_6ec4794e7f8181a8")]
    #[bench::empty(args = (0usize), setup = setup_rust_6ec4794e7f8181a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6ec4794e7f8181a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6ec4794e7f8181a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6ec4794e7f8181a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6ec4794e7f8181a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6ec4794e7f8181a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6ec4794e7f8181a8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6ec4794e7f8181a8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6ec4794e7f8181a8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6ec4794e7f8181a8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6ec4794e7f8181a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6ec4794e7f8181a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6ec4794e7f8181a8)]
    fn rust_6ec4794e7f8181a8(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6ec4794e7f8181a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6ec4794e7f8181a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6EC4794E7F8181A8,
        GROUP_NAME,
        "count_rust_dev_6ec4794e7f8181a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6ec4794e7f8181a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6ec4794e7f8181a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6ec4794e7f8181a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6ec4794e7f8181a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6ec4794e7f8181a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6ec4794e7f8181a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6ec4794e7f8181a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6ec4794e7f8181a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6ec4794e7f8181a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6ec4794e7f8181a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6ec4794e7f8181a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6ec4794e7f8181a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6ec4794e7f8181a8)]
    fn reference_6ec4794e7f8181a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6ec4794e7f8181a8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6fc6bf56db1d4be7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6FC6BF56DB1D4BE7,
        GROUP_NAME,
        "count_rust_pattern_6fc6bf56db1d4be7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6fc6bf56db1d4be7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6fc6bf56db1d4be7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6fc6bf56db1d4be7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6fc6bf56db1d4be7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6fc6bf56db1d4be7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6fc6bf56db1d4be7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6fc6bf56db1d4be7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6fc6bf56db1d4be7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6fc6bf56db1d4be7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6fc6bf56db1d4be7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6fc6bf56db1d4be7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6fc6bf56db1d4be7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6fc6bf56db1d4be7)]
    fn rust_6fc6bf56db1d4be7(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6fc6bf56db1d4be7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6fc6bf56db1d4be7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6FC6BF56DB1D4BE7,
        GROUP_NAME,
        "count_rust_pattern_6fc6bf56db1d4be7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6fc6bf56db1d4be7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6fc6bf56db1d4be7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6fc6bf56db1d4be7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6fc6bf56db1d4be7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6fc6bf56db1d4be7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6fc6bf56db1d4be7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6fc6bf56db1d4be7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6fc6bf56db1d4be7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6fc6bf56db1d4be7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6fc6bf56db1d4be7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6fc6bf56db1d4be7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6fc6bf56db1d4be7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6fc6bf56db1d4be7)]
    fn reference_6fc6bf56db1d4be7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6fc6bf56db1d4be7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_75ddcd1d19c801c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_75DDCD1D19C801C9, GROUP_NAME, "count_rust_node_75ddcd1d19c801c9")]
    #[bench::empty(args = (0usize), setup = setup_rust_75ddcd1d19c801c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_75ddcd1d19c801c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_75ddcd1d19c801c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_75ddcd1d19c801c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_75ddcd1d19c801c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_75ddcd1d19c801c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_75ddcd1d19c801c9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_75ddcd1d19c801c9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_75ddcd1d19c801c9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_75ddcd1d19c801c9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_75ddcd1d19c801c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_75ddcd1d19c801c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_75ddcd1d19c801c9)]
    fn rust_75ddcd1d19c801c9(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_75ddcd1d19c801c9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_75ddcd1d19c801c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_75DDCD1D19C801C9,
        GROUP_NAME,
        "count_rust_node_75ddcd1d19c801c9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_75ddcd1d19c801c9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_75ddcd1d19c801c9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_75ddcd1d19c801c9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_75ddcd1d19c801c9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_75ddcd1d19c801c9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_75ddcd1d19c801c9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_75ddcd1d19c801c9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_75ddcd1d19c801c9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_75ddcd1d19c801c9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_75ddcd1d19c801c9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_75ddcd1d19c801c9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_75ddcd1d19c801c9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_75ddcd1d19c801c9)]
    fn reference_75ddcd1d19c801c9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_75ddcd1d19c801c9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_77a0c7d84f0f164c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_77A0C7D84F0F164C, GROUP_NAME, "count_rust_https_77a0c7d84f0f164c")]
    #[bench::empty(args = (0usize), setup = setup_rust_77a0c7d84f0f164c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_77a0c7d84f0f164c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_77a0c7d84f0f164c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_77a0c7d84f0f164c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_77a0c7d84f0f164c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_77a0c7d84f0f164c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_77a0c7d84f0f164c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_77a0c7d84f0f164c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_77a0c7d84f0f164c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_77a0c7d84f0f164c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_77a0c7d84f0f164c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_77a0c7d84f0f164c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_77a0c7d84f0f164c)]
    fn rust_77a0c7d84f0f164c(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_77a0c7d84f0f164c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_77a0c7d84f0f164c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_77A0C7D84F0F164C,
        GROUP_NAME,
        "count_rust_https_77a0c7d84f0f164c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_77a0c7d84f0f164c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_77a0c7d84f0f164c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_77a0c7d84f0f164c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_77a0c7d84f0f164c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_77a0c7d84f0f164c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_77a0c7d84f0f164c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_77a0c7d84f0f164c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_77a0c7d84f0f164c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_77a0c7d84f0f164c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_77a0c7d84f0f164c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_77a0c7d84f0f164c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_77a0c7d84f0f164c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_77a0c7d84f0f164c)]
    fn reference_77a0c7d84f0f164c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_77a0c7d84f0f164c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_78cf749bb661757a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_78CF749BB661757A,
        GROUP_NAME,
        "count_rust_npm_config_78cf749bb661757a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_78cf749bb661757a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_78cf749bb661757a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_78cf749bb661757a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_78cf749bb661757a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_78cf749bb661757a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_78cf749bb661757a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_78cf749bb661757a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_78cf749bb661757a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_78cf749bb661757a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_78cf749bb661757a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_78cf749bb661757a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_78cf749bb661757a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_78cf749bb661757a)]
    fn rust_78cf749bb661757a(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_78cf749bb661757a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_78cf749bb661757a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_78CF749BB661757A,
        GROUP_NAME,
        "count_rust_npm_config_78cf749bb661757a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_78cf749bb661757a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_78cf749bb661757a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_78cf749bb661757a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_78cf749bb661757a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_78cf749bb661757a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_78cf749bb661757a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_78cf749bb661757a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_78cf749bb661757a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_78cf749bb661757a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_78cf749bb661757a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_78cf749bb661757a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_78cf749bb661757a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_78cf749bb661757a)]
    fn reference_78cf749bb661757a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_78cf749bb661757a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_78f4419b379419a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_78F4419B379419A4,
        GROUP_NAME,
        "count_rust_require_78f4419b379419a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_78f4419b379419a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_78f4419b379419a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_78f4419b379419a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_78f4419b379419a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_78f4419b379419a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_78f4419b379419a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_78f4419b379419a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_78f4419b379419a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_78f4419b379419a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_78f4419b379419a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_78f4419b379419a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_78f4419b379419a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_78f4419b379419a4)]
    fn rust_78f4419b379419a4(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_78f4419b379419a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_78f4419b379419a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_78F4419B379419A4,
        GROUP_NAME,
        "count_rust_require_78f4419b379419a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_78f4419b379419a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_78f4419b379419a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_78f4419b379419a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_78f4419b379419a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_78f4419b379419a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_78f4419b379419a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_78f4419b379419a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_78f4419b379419a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_78f4419b379419a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_78f4419b379419a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_78f4419b379419a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_78f4419b379419a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_78f4419b379419a4)]
    fn reference_78f4419b379419a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_78f4419b379419a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b1e7bc91a0a219e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7B1E7BC91A0A219E,
        GROUP_NAME,
        "count_rust_refs_tags_7b1e7bc91a0a219e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7b1e7bc91a0a219e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b1e7bc91a0a219e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b1e7bc91a0a219e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b1e7bc91a0a219e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b1e7bc91a0a219e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b1e7bc91a0a219e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b1e7bc91a0a219e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b1e7bc91a0a219e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b1e7bc91a0a219e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b1e7bc91a0a219e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b1e7bc91a0a219e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b1e7bc91a0a219e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b1e7bc91a0a219e)]
    fn rust_7b1e7bc91a0a219e(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b1e7bc91a0a219e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b1e7bc91a0a219e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B1E7BC91A0A219E,
        GROUP_NAME,
        "count_rust_refs_tags_7b1e7bc91a0a219e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b1e7bc91a0a219e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b1e7bc91a0a219e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b1e7bc91a0a219e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b1e7bc91a0a219e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b1e7bc91a0a219e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b1e7bc91a0a219e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b1e7bc91a0a219e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b1e7bc91a0a219e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b1e7bc91a0a219e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b1e7bc91a0a219e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b1e7bc91a0a219e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b1e7bc91a0a219e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b1e7bc91a0a219e)]
    fn reference_7b1e7bc91a0a219e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b1e7bc91a0a219e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7e674b1fd65252c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7E674B1FD65252C1,
        GROUP_NAME,
        "count_rust_pattern_7e674b1fd65252c1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7e674b1fd65252c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7e674b1fd65252c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7e674b1fd65252c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7e674b1fd65252c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7e674b1fd65252c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7e674b1fd65252c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7e674b1fd65252c1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7e674b1fd65252c1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7e674b1fd65252c1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7e674b1fd65252c1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7e674b1fd65252c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7e674b1fd65252c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7e674b1fd65252c1)]
    fn rust_7e674b1fd65252c1(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7e674b1fd65252c1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7e674b1fd65252c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7E674B1FD65252C1,
        GROUP_NAME,
        "count_rust_pattern_7e674b1fd65252c1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7e674b1fd65252c1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7e674b1fd65252c1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7e674b1fd65252c1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7e674b1fd65252c1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7e674b1fd65252c1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7e674b1fd65252c1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7e674b1fd65252c1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7e674b1fd65252c1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7e674b1fd65252c1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7e674b1fd65252c1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7e674b1fd65252c1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7e674b1fd65252c1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7e674b1fd65252c1)]
    fn reference_7e674b1fd65252c1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7e674b1fd65252c1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8100b756dcc42f47(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8100B756DCC42F47,
        GROUP_NAME,
        "count_rust_git_https_8100b756dcc42f47"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8100b756dcc42f47)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8100b756dcc42f47)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8100b756dcc42f47)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8100b756dcc42f47)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8100b756dcc42f47)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8100b756dcc42f47)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8100b756dcc42f47)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8100b756dcc42f47)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8100b756dcc42f47)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8100b756dcc42f47)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8100b756dcc42f47)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8100b756dcc42f47)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8100b756dcc42f47)]
    fn rust_8100b756dcc42f47(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8100b756dcc42f47"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8100b756dcc42f47(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8100B756DCC42F47,
        GROUP_NAME,
        "count_rust_git_https_8100b756dcc42f47"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8100b756dcc42f47)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8100b756dcc42f47)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8100b756dcc42f47)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8100b756dcc42f47)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8100b756dcc42f47)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8100b756dcc42f47)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8100b756dcc42f47)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8100b756dcc42f47)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8100b756dcc42f47)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8100b756dcc42f47)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8100b756dcc42f47)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8100b756dcc42f47)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8100b756dcc42f47)]
    fn reference_8100b756dcc42f47(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8100b756dcc42f47"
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
                criterion::BenchmarkId::new(RUST_34A669A20F6CD908.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_34a669a20f6cd908(regime);
                    bencher.iter(|| rust_34a669a20f6cd908(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_34A669A20F6CD908.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_34a669a20f6cd908(regime);
                    bencher.iter(|| reference_34a669a20f6cd908(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_34DC49A20F9A3218.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_34dc49a20f9a3218(regime);
                    bencher.iter(|| rust_34dc49a20f9a3218(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_34DC49A20F9A3218.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_34dc49a20f9a3218(regime);
                    bencher.iter(|| reference_34dc49a20f9a3218(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_38A4BFAC0FBE6C7F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_38a4bfac0fbe6c7f(regime);
                    bencher.iter(|| rust_38a4bfac0fbe6c7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_38A4BFAC0FBE6C7F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_38a4bfac0fbe6c7f(regime);
                    bencher.iter(|| reference_38a4bfac0fbe6c7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3A434A4D3F59D068.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3a434a4d3f59d068(regime);
                    bencher.iter(|| rust_3a434a4d3f59d068(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3A434A4D3F59D068.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3a434a4d3f59d068(regime);
                    bencher.iter(|| reference_3a434a4d3f59d068(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3A4955A2DEA00273.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3a4955a2dea00273(regime);
                    bencher.iter(|| rust_3a4955a2dea00273(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3A4955A2DEA00273.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3a4955a2dea00273(regime);
                    bencher.iter(|| reference_3a4955a2dea00273(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3DE470AE5DF53D80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3de470ae5df53d80(regime);
                    bencher.iter(|| rust_3de470ae5df53d80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3DE470AE5DF53D80.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3de470ae5df53d80(regime);
                    bencher.iter(|| reference_3de470ae5df53d80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_449A7D9C597D9CDB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_449a7d9c597d9cdb(regime);
                    bencher.iter(|| rust_449a7d9c597d9cdb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_449A7D9C597D9CDB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_449a7d9c597d9cdb(regime);
                    bencher.iter(|| reference_449a7d9c597d9cdb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_46986E866DFD1656.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_46986e866dfd1656(regime);
                    bencher.iter(|| rust_46986e866dfd1656(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_46986E866DFD1656.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_46986e866dfd1656(regime);
                    bencher.iter(|| reference_46986e866dfd1656(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_47626ECD956F469D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_47626ecd956f469d(regime);
                    bencher.iter(|| rust_47626ecd956f469d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_47626ECD956F469D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_47626ecd956f469d(regime);
                    bencher.iter(|| reference_47626ecd956f469d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_480F9C5F3FCE1E3C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_480f9c5f3fce1e3c(regime);
                    bencher.iter(|| rust_480f9c5f3fce1e3c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_480F9C5F3FCE1E3C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_480f9c5f3fce1e3c(regime);
                    bencher.iter(|| reference_480f9c5f3fce1e3c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4BA7CEE0A2636C92.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4ba7cee0a2636c92(regime);
                    bencher.iter(|| rust_4ba7cee0a2636c92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4BA7CEE0A2636C92.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4ba7cee0a2636c92(regime);
                    bencher.iter(|| reference_4ba7cee0a2636c92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4C92BA4AD2190A4E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4c92ba4ad2190a4e(regime);
                    bencher.iter(|| rust_4c92ba4ad2190a4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4C92BA4AD2190A4E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4c92ba4ad2190a4e(regime);
                    bencher.iter(|| reference_4c92ba4ad2190a4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4C9F2FB67C1685E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4c9f2fb67c1685e5(regime);
                    bencher.iter(|| rust_4c9f2fb67c1685e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4C9F2FB67C1685E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4c9f2fb67c1685e5(regime);
                    bencher.iter(|| reference_4c9f2fb67c1685e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4DF9CC4EFD5D6024.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4df9cc4efd5d6024(regime);
                    bencher.iter(|| rust_4df9cc4efd5d6024(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4DF9CC4EFD5D6024.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4df9cc4efd5d6024(regime);
                    bencher.iter(|| reference_4df9cc4efd5d6024(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_50AC178563876ACB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_50ac178563876acb(regime);
                    bencher.iter(|| rust_50ac178563876acb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_50AC178563876ACB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_50ac178563876acb(regime);
                    bencher.iter(|| reference_50ac178563876acb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_517F160479A2C940.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_517f160479a2c940(regime);
                    bencher.iter(|| rust_517f160479a2c940(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_517F160479A2C940.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_517f160479a2c940(regime);
                    bencher.iter(|| reference_517f160479a2c940(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_564F41A48B93BDCE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_564f41a48b93bdce(regime);
                    bencher.iter(|| rust_564f41a48b93bdce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_564F41A48B93BDCE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_564f41a48b93bdce(regime);
                    bencher.iter(|| reference_564f41a48b93bdce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5724BA05663EB275.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5724ba05663eb275(regime);
                    bencher.iter(|| rust_5724ba05663eb275(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5724BA05663EB275.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5724ba05663eb275(regime);
                    bencher.iter(|| reference_5724ba05663eb275(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5770C22257D789A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5770c22257d789a8(regime);
                    bencher.iter(|| rust_5770c22257d789a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5770C22257D789A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5770c22257d789a8(regime);
                    bencher.iter(|| reference_5770c22257d789a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5F9809B4AB097B63.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5f9809b4ab097b63(regime);
                    bencher.iter(|| rust_5f9809b4ab097b63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5F9809B4AB097B63.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5f9809b4ab097b63(regime);
                    bencher.iter(|| reference_5f9809b4ab097b63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_62E8A87391C15DCE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_62e8a87391c15dce(regime);
                    bencher.iter(|| rust_62e8a87391c15dce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_62E8A87391C15DCE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_62e8a87391c15dce(regime);
                    bencher.iter(|| reference_62e8a87391c15dce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_63ECD2E5981D0999.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_63ecd2e5981d0999(regime);
                    bencher.iter(|| rust_63ecd2e5981d0999(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_63ECD2E5981D0999.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_63ecd2e5981d0999(regime);
                    bencher.iter(|| reference_63ecd2e5981d0999(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6E8B9F61C31AF2B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6e8b9f61c31af2b4(regime);
                    bencher.iter(|| rust_6e8b9f61c31af2b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6E8B9F61C31AF2B4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6e8b9f61c31af2b4(regime);
                    bencher.iter(|| reference_6e8b9f61c31af2b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6EC4794E7F8181A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6ec4794e7f8181a8(regime);
                    bencher.iter(|| rust_6ec4794e7f8181a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6EC4794E7F8181A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6ec4794e7f8181a8(regime);
                    bencher.iter(|| reference_6ec4794e7f8181a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6FC6BF56DB1D4BE7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6fc6bf56db1d4be7(regime);
                    bencher.iter(|| rust_6fc6bf56db1d4be7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6FC6BF56DB1D4BE7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6fc6bf56db1d4be7(regime);
                    bencher.iter(|| reference_6fc6bf56db1d4be7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_75DDCD1D19C801C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_75ddcd1d19c801c9(regime);
                    bencher.iter(|| rust_75ddcd1d19c801c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_75DDCD1D19C801C9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_75ddcd1d19c801c9(regime);
                    bencher.iter(|| reference_75ddcd1d19c801c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_77A0C7D84F0F164C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_77a0c7d84f0f164c(regime);
                    bencher.iter(|| rust_77a0c7d84f0f164c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_77A0C7D84F0F164C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_77a0c7d84f0f164c(regime);
                    bencher.iter(|| reference_77a0c7d84f0f164c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_78CF749BB661757A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_78cf749bb661757a(regime);
                    bencher.iter(|| rust_78cf749bb661757a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_78CF749BB661757A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_78cf749bb661757a(regime);
                    bencher.iter(|| reference_78cf749bb661757a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_78F4419B379419A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_78f4419b379419a4(regime);
                    bencher.iter(|| rust_78f4419b379419a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_78F4419B379419A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_78f4419b379419a4(regime);
                    bencher.iter(|| reference_78f4419b379419a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B1E7BC91A0A219E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b1e7bc91a0a219e(regime);
                    bencher.iter(|| rust_7b1e7bc91a0a219e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B1E7BC91A0A219E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b1e7bc91a0a219e(regime);
                    bencher.iter(|| reference_7b1e7bc91a0a219e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7E674B1FD65252C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7e674b1fd65252c1(regime);
                    bencher.iter(|| rust_7e674b1fd65252c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7E674B1FD65252C1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7e674b1fd65252c1(regime);
                    bencher.iter(|| reference_7e674b1fd65252c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8100B756DCC42F47.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8100b756dcc42f47(regime);
                    bencher.iter(|| rust_8100b756dcc42f47(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8100B756DCC42F47.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8100b756dcc42f47(regime);
                    bencher.iter(|| reference_8100b756dcc42f47(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_34A669A20F6CD908 , REFERENCE_34A669A20F6CD908 , RUST_34DC49A20F9A3218 , REFERENCE_34DC49A20F9A3218 , RUST_38A4BFAC0FBE6C7F , REFERENCE_38A4BFAC0FBE6C7F , RUST_3A434A4D3F59D068 , REFERENCE_3A434A4D3F59D068 , RUST_3A4955A2DEA00273 , REFERENCE_3A4955A2DEA00273 , RUST_3DE470AE5DF53D80 , REFERENCE_3DE470AE5DF53D80 , RUST_449A7D9C597D9CDB , REFERENCE_449A7D9C597D9CDB , RUST_46986E866DFD1656 , REFERENCE_46986E866DFD1656 , RUST_47626ECD956F469D , REFERENCE_47626ECD956F469D , RUST_480F9C5F3FCE1E3C , REFERENCE_480F9C5F3FCE1E3C , RUST_4BA7CEE0A2636C92 , REFERENCE_4BA7CEE0A2636C92 , RUST_4C92BA4AD2190A4E , REFERENCE_4C92BA4AD2190A4E , RUST_4C9F2FB67C1685E5 , REFERENCE_4C9F2FB67C1685E5 , RUST_4DF9CC4EFD5D6024 , REFERENCE_4DF9CC4EFD5D6024 , RUST_50AC178563876ACB , REFERENCE_50AC178563876ACB , RUST_517F160479A2C940 , REFERENCE_517F160479A2C940 , RUST_564F41A48B93BDCE , REFERENCE_564F41A48B93BDCE , RUST_5724BA05663EB275 , REFERENCE_5724BA05663EB275 , RUST_5770C22257D789A8 , REFERENCE_5770C22257D789A8 , RUST_5F9809B4AB097B63 , REFERENCE_5F9809B4AB097B63 , RUST_62E8A87391C15DCE , REFERENCE_62E8A87391C15DCE , RUST_63ECD2E5981D0999 , REFERENCE_63ECD2E5981D0999 , RUST_6E8B9F61C31AF2B4 , REFERENCE_6E8B9F61C31AF2B4 , RUST_6EC4794E7F8181A8 , REFERENCE_6EC4794E7F8181A8 , RUST_6FC6BF56DB1D4BE7 , REFERENCE_6FC6BF56DB1D4BE7 , RUST_75DDCD1D19C801C9 , REFERENCE_75DDCD1D19C801C9 , RUST_77A0C7D84F0F164C , REFERENCE_77A0C7D84F0F164C , RUST_78CF749BB661757A , REFERENCE_78CF749BB661757A , RUST_78F4419B379419A4 , REFERENCE_78F4419B379419A4 , RUST_7B1E7BC91A0A219E , REFERENCE_7B1E7BC91A0A219E , RUST_7E674B1FD65252C1 , REFERENCE_7E674B1FD65252C1 , RUST_8100B756DCC42F47 , REFERENCE_8100B756DCC42F47] , } , } ,);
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
