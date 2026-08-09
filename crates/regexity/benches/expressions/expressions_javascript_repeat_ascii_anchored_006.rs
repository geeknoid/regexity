//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_repeat_ascii_anchored_006";
regexity::regex!(Native0, "\\.[0-9]+$", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\.[0-9]+$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\/page@[a-z0-9]+$", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\/page@[a-z0-9]+$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "trace\\.[a-z]*$", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "trace\\.[a-z]*$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "emitter(\\.js)?$", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "emitter(\\.js)?$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "chart\\.umd(\\.min)?\\.js$", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "chart\\.umd(\\.min)?\\.js$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\.[cm]?[jt]s$", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\.[cm]?[jt]s$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\.[cm]?[tj]sx?$", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\.[cm]?[tj]sx?$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\.[cm]?[jt]sx?$", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\.[cm]?[jt]sx?$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\.[cm]?js\\.map$", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\.[cm]?js\\.map$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\.[mc]?tsx$", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\.[mc]?tsx$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\.d\\.[cm]?ts$", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\.d\\.[cm]?ts$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\.[cm]?js$", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\.[cm]?js$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\.(?:[mc]?tsx?)$", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\.(?:[mc]?tsx?)$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\.[cm]?jsx?$", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\.[cm]?jsx?$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\.xslt?$", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\.xslt?$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\.tsx?$", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\.tsx?$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "\\.html?$", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\.html?$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "perf(?:\\.js)?$", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "perf(?:\\.js)?$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "placeholder=\\{?['\"`]$", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "placeholder=\\{?['\"`]$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "undefined\\r?\\n?$", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "undefined\\r?\\n?$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "UTF-?8$", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "UTF-?8$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\.m?js$", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\.m?js$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\n\\r?\\n$", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\n\\r?\\n$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "@(?:no)?flow\\b", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "@(?:no)?flow\\b", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\.m?jsx?$", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\.m?jsx?$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
static ENTRIES: [support::Entry; 25usize] = [
    support::Entry {
        local: 0usize,
        index: 6672usize,
        id: "bd0be75defc7905e",
        pattern: "\\.[0-9]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/commands/help.js",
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
        index: 6891usize,
        id: "e1f3cce8209242e0",
        pattern: "\\/page@[a-z0-9]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/trace/snapshotRenderer.ts",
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
        index: 13821usize,
        id: "4d19f83877800d50",
        pattern: "trace\\.[a-z]*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright/src/worker/testTracing.ts",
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
        index: 13230usize,
        id: "cc256e663d4c8752",
        pattern: "emitter(\\.js)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/WebpackOptionsApply.js",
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
        index: 13146usize,
        id: "6722f01645b17122",
        pattern: "chart\\.umd(\\.min)?\\.js$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/chartjs/Chart.js/blob/cb02e1d207bd4c4c40b20c259017f85f26f1e30a/karma.conf.cjs",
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
        index: 6684usize,
        id: "2e3cce0afc75a349",
        pattern: "\\.[cm]?[jt]s$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/config.ts",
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
        index: 6686usize,
        id: "569d5f4905f56866",
        pattern: "\\.[cm]?[tj]sx?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/compiler-sfc/src/script/resolveType.ts",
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
        index: 6685usize,
        id: "be60fa8b2ae7fa26",
        pattern: "\\.[cm]?[jt]sx?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/nativeConfigCompat.ts",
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
        index: 6689usize,
        id: "5c7a26f7bba56f4f",
        pattern: "\\.[cm]?js\\.map$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/asset.ts",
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
        index: 6695usize,
        id: "7dbbe3f7e8c195d9",
        pattern: "\\.[mc]?tsx$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/typescript/TypeScriptPlugin.js",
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
        index: 6722usize,
        id: "d6cb0050e89e0007",
        pattern: "\\.d\\.[cm]?ts$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/compiler-sfc/src/script/resolveType.ts",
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
        index: 6687usize,
        id: "fcfdf026a7bca871",
        pattern: "\\.[cm]?js$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/engine/pm/commands/src/setup/setup.ts",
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
        index: 6596usize,
        id: "23387ba4f34f7484",
        pattern: "\\.(?:[mc]?tsx?)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/typescript/TypeScriptPlugin.js",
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
        index: 6690usize,
        id: "f33590657892444e",
        pattern: "\\.[cm]?jsx?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/compiler-sfc/src/script/resolveType.ts",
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
        index: 6790usize,
        id: "2cf984faaf9b9651",
        pattern: "\\.xslt?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro-rss/src/index.ts",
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
        index: 6777usize,
        id: "65c55c3f1c0c1191",
        pattern: "\\.tsx?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/babel.config.js",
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
        index: 6732usize,
        id: "8600541ed42aaca9",
        pattern: "\\.html?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-html/print/tag.js",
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
        index: 13633usize,
        id: "b26b7b69df6536c2",
        pattern: "perf(?:\\.js)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/perf/perf.js",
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
        index: 13644usize,
        id: "401652f4f76b89e4",
        pattern: "placeholder=\\{?['\"`]$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-upgrade/src/codemods/template/is-safe-migration.ts",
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
        index: 13837usize,
        id: "f7f1293ecbfb7d1b",
        pattern: "undefined\\r?\\n?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/native.js",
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
        index: 5208usize,
        id: "2c6721221fb8e29e",
        pattern: "UTF-?8$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/config/lib/definitions/definitions.js",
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
        index: 6743usize,
        id: "2d772112b9c4645c",
        pattern: "\\.m?js$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/webpack.config.js",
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
        index: 8089usize,
        id: "67f8c78545c9fa90",
        pattern: "\\n\\r?\\n$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-diff/src/cleanupSemantic.ts",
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
        index: 4526usize,
        id: "4d0239328bf7c869",
        pattern: "@(?:no)?flow\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-js/parse/babel.js",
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
        index: 6744usize,
        id: "5b645442acbba973",
        pattern: "\\.m?jsx?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/prefetch/ResourceHintPlugin.js",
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
];
mod measurements {
    use super::*;
    fn setup_rust_bd0be75defc7905e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BD0BE75DEFC7905E, GROUP_NAME, "count_rust_0_9_bd0be75defc7905e")]
    #[bench::empty(args = (0usize), setup = setup_rust_bd0be75defc7905e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bd0be75defc7905e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bd0be75defc7905e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bd0be75defc7905e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bd0be75defc7905e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bd0be75defc7905e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bd0be75defc7905e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bd0be75defc7905e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bd0be75defc7905e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bd0be75defc7905e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bd0be75defc7905e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bd0be75defc7905e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bd0be75defc7905e)]
    fn rust_bd0be75defc7905e(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bd0be75defc7905e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd0be75defc7905e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD0BE75DEFC7905E,
        GROUP_NAME,
        "count_rust_0_9_bd0be75defc7905e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd0be75defc7905e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd0be75defc7905e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd0be75defc7905e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd0be75defc7905e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd0be75defc7905e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd0be75defc7905e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd0be75defc7905e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd0be75defc7905e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd0be75defc7905e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd0be75defc7905e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd0be75defc7905e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd0be75defc7905e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd0be75defc7905e)]
    fn reference_bd0be75defc7905e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd0be75defc7905e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e1f3cce8209242e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E1F3CCE8209242E0,
        GROUP_NAME,
        "count_rust_page_a_z0_9_e1f3cce8209242e0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e1f3cce8209242e0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e1f3cce8209242e0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e1f3cce8209242e0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e1f3cce8209242e0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e1f3cce8209242e0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e1f3cce8209242e0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e1f3cce8209242e0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e1f3cce8209242e0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e1f3cce8209242e0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e1f3cce8209242e0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e1f3cce8209242e0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e1f3cce8209242e0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e1f3cce8209242e0)]
    fn rust_e1f3cce8209242e0(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e1f3cce8209242e0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e1f3cce8209242e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E1F3CCE8209242E0,
        GROUP_NAME,
        "count_rust_page_a_z0_9_e1f3cce8209242e0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e1f3cce8209242e0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e1f3cce8209242e0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e1f3cce8209242e0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e1f3cce8209242e0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e1f3cce8209242e0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e1f3cce8209242e0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e1f3cce8209242e0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e1f3cce8209242e0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e1f3cce8209242e0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e1f3cce8209242e0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e1f3cce8209242e0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e1f3cce8209242e0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e1f3cce8209242e0)]
    fn reference_e1f3cce8209242e0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e1f3cce8209242e0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4d19f83877800d50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4D19F83877800D50,
        GROUP_NAME,
        "count_rust_trace_a_z_4d19f83877800d50"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4d19f83877800d50)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4d19f83877800d50)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4d19f83877800d50)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4d19f83877800d50)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4d19f83877800d50)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4d19f83877800d50)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4d19f83877800d50)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4d19f83877800d50)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4d19f83877800d50)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4d19f83877800d50)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4d19f83877800d50)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4d19f83877800d50)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4d19f83877800d50)]
    fn rust_4d19f83877800d50(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4d19f83877800d50"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4d19f83877800d50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4D19F83877800D50,
        GROUP_NAME,
        "count_rust_trace_a_z_4d19f83877800d50"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4d19f83877800d50)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4d19f83877800d50)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4d19f83877800d50)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4d19f83877800d50)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4d19f83877800d50)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4d19f83877800d50)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4d19f83877800d50)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4d19f83877800d50)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4d19f83877800d50)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4d19f83877800d50)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4d19f83877800d50)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4d19f83877800d50)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4d19f83877800d50)]
    fn reference_4d19f83877800d50(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4d19f83877800d50"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc256e663d4c8752(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC256E663D4C8752,
        GROUP_NAME,
        "count_rust_emitter_js_cc256e663d4c8752"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc256e663d4c8752)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc256e663d4c8752)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc256e663d4c8752)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc256e663d4c8752)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc256e663d4c8752)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc256e663d4c8752)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc256e663d4c8752)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc256e663d4c8752)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc256e663d4c8752)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc256e663d4c8752)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc256e663d4c8752)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc256e663d4c8752)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc256e663d4c8752)]
    fn rust_cc256e663d4c8752(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc256e663d4c8752"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc256e663d4c8752(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC256E663D4C8752,
        GROUP_NAME,
        "count_rust_emitter_js_cc256e663d4c8752"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc256e663d4c8752)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc256e663d4c8752)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc256e663d4c8752)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc256e663d4c8752)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc256e663d4c8752)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc256e663d4c8752)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc256e663d4c8752)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc256e663d4c8752)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc256e663d4c8752)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc256e663d4c8752)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc256e663d4c8752)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc256e663d4c8752)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc256e663d4c8752)]
    fn reference_cc256e663d4c8752(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc256e663d4c8752"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6722f01645b17122(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6722F01645B17122,
        GROUP_NAME,
        "count_rust_chart_umd_min_js_6722f01645b17122"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6722f01645b17122)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6722f01645b17122)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6722f01645b17122)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6722f01645b17122)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6722f01645b17122)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6722f01645b17122)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6722f01645b17122)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6722f01645b17122)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6722f01645b17122)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6722f01645b17122)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6722f01645b17122)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6722f01645b17122)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6722f01645b17122)]
    fn rust_6722f01645b17122(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6722f01645b17122"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6722f01645b17122(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6722F01645B17122,
        GROUP_NAME,
        "count_rust_chart_umd_min_js_6722f01645b17122"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6722f01645b17122)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6722f01645b17122)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6722f01645b17122)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6722f01645b17122)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6722f01645b17122)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6722f01645b17122)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6722f01645b17122)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6722f01645b17122)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6722f01645b17122)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6722f01645b17122)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6722f01645b17122)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6722f01645b17122)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6722f01645b17122)]
    fn reference_6722f01645b17122(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6722f01645b17122"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2e3cce0afc75a349(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2E3CCE0AFC75A349,
        GROUP_NAME,
        "count_rust_cm_jt_s_2e3cce0afc75a349"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2e3cce0afc75a349)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2e3cce0afc75a349)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2e3cce0afc75a349)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2e3cce0afc75a349)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2e3cce0afc75a349)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2e3cce0afc75a349)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2e3cce0afc75a349)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2e3cce0afc75a349)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2e3cce0afc75a349)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2e3cce0afc75a349)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2e3cce0afc75a349)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2e3cce0afc75a349)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2e3cce0afc75a349)]
    fn rust_2e3cce0afc75a349(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2e3cce0afc75a349"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2e3cce0afc75a349(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2E3CCE0AFC75A349,
        GROUP_NAME,
        "count_rust_cm_jt_s_2e3cce0afc75a349"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2e3cce0afc75a349)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2e3cce0afc75a349)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2e3cce0afc75a349)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2e3cce0afc75a349)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2e3cce0afc75a349)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2e3cce0afc75a349)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2e3cce0afc75a349)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2e3cce0afc75a349)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2e3cce0afc75a349)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2e3cce0afc75a349)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2e3cce0afc75a349)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2e3cce0afc75a349)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2e3cce0afc75a349)]
    fn reference_2e3cce0afc75a349(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2e3cce0afc75a349"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_569d5f4905f56866(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_569D5F4905F56866,
        GROUP_NAME,
        "count_rust_cm_tj_sx_569d5f4905f56866"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_569d5f4905f56866)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_569d5f4905f56866)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_569d5f4905f56866)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_569d5f4905f56866)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_569d5f4905f56866)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_569d5f4905f56866)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_569d5f4905f56866)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_569d5f4905f56866)]
    #[bench::space_run(args = (8usize), setup = setup_rust_569d5f4905f56866)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_569d5f4905f56866)]
    #[bench::alternating(args = (10usize), setup = setup_rust_569d5f4905f56866)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_569d5f4905f56866)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_569d5f4905f56866)]
    fn rust_569d5f4905f56866(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_569d5f4905f56866"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_569d5f4905f56866(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_569D5F4905F56866,
        GROUP_NAME,
        "count_rust_cm_tj_sx_569d5f4905f56866"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_569d5f4905f56866)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_569d5f4905f56866)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_569d5f4905f56866)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_569d5f4905f56866)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_569d5f4905f56866)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_569d5f4905f56866)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_569d5f4905f56866)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_569d5f4905f56866)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_569d5f4905f56866)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_569d5f4905f56866)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_569d5f4905f56866)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_569d5f4905f56866)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_569d5f4905f56866)]
    fn reference_569d5f4905f56866(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_569d5f4905f56866"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_be60fa8b2ae7fa26(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BE60FA8B2AE7FA26,
        GROUP_NAME,
        "count_rust_cm_jt_sx_be60fa8b2ae7fa26"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_be60fa8b2ae7fa26)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_be60fa8b2ae7fa26)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_be60fa8b2ae7fa26)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_be60fa8b2ae7fa26)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_be60fa8b2ae7fa26)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_be60fa8b2ae7fa26)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_be60fa8b2ae7fa26)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_be60fa8b2ae7fa26)]
    #[bench::space_run(args = (8usize), setup = setup_rust_be60fa8b2ae7fa26)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_be60fa8b2ae7fa26)]
    #[bench::alternating(args = (10usize), setup = setup_rust_be60fa8b2ae7fa26)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_be60fa8b2ae7fa26)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_be60fa8b2ae7fa26)]
    fn rust_be60fa8b2ae7fa26(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_be60fa8b2ae7fa26"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be60fa8b2ae7fa26(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE60FA8B2AE7FA26,
        GROUP_NAME,
        "count_rust_cm_jt_sx_be60fa8b2ae7fa26"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be60fa8b2ae7fa26)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be60fa8b2ae7fa26)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be60fa8b2ae7fa26)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be60fa8b2ae7fa26)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be60fa8b2ae7fa26)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be60fa8b2ae7fa26)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be60fa8b2ae7fa26)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be60fa8b2ae7fa26)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be60fa8b2ae7fa26)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be60fa8b2ae7fa26)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be60fa8b2ae7fa26)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be60fa8b2ae7fa26)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be60fa8b2ae7fa26)]
    fn reference_be60fa8b2ae7fa26(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be60fa8b2ae7fa26"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5c7a26f7bba56f4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5C7A26F7BBA56F4F,
        GROUP_NAME,
        "count_rust_cm_js_map_5c7a26f7bba56f4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5c7a26f7bba56f4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5c7a26f7bba56f4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5c7a26f7bba56f4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5c7a26f7bba56f4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5c7a26f7bba56f4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5c7a26f7bba56f4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5c7a26f7bba56f4f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5c7a26f7bba56f4f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5c7a26f7bba56f4f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5c7a26f7bba56f4f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5c7a26f7bba56f4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5c7a26f7bba56f4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5c7a26f7bba56f4f)]
    fn rust_5c7a26f7bba56f4f(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5c7a26f7bba56f4f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5c7a26f7bba56f4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5C7A26F7BBA56F4F,
        GROUP_NAME,
        "count_rust_cm_js_map_5c7a26f7bba56f4f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5c7a26f7bba56f4f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5c7a26f7bba56f4f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5c7a26f7bba56f4f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5c7a26f7bba56f4f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5c7a26f7bba56f4f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5c7a26f7bba56f4f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5c7a26f7bba56f4f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5c7a26f7bba56f4f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5c7a26f7bba56f4f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5c7a26f7bba56f4f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5c7a26f7bba56f4f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5c7a26f7bba56f4f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5c7a26f7bba56f4f)]
    fn reference_5c7a26f7bba56f4f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5c7a26f7bba56f4f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7dbbe3f7e8c195d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7DBBE3F7E8C195D9,
        GROUP_NAME,
        "count_rust_mc_tsx_7dbbe3f7e8c195d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7dbbe3f7e8c195d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7dbbe3f7e8c195d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7dbbe3f7e8c195d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7dbbe3f7e8c195d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7dbbe3f7e8c195d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7dbbe3f7e8c195d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7dbbe3f7e8c195d9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7dbbe3f7e8c195d9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7dbbe3f7e8c195d9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7dbbe3f7e8c195d9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7dbbe3f7e8c195d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7dbbe3f7e8c195d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7dbbe3f7e8c195d9)]
    fn rust_7dbbe3f7e8c195d9(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7dbbe3f7e8c195d9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7dbbe3f7e8c195d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7DBBE3F7E8C195D9,
        GROUP_NAME,
        "count_rust_mc_tsx_7dbbe3f7e8c195d9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7dbbe3f7e8c195d9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7dbbe3f7e8c195d9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7dbbe3f7e8c195d9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7dbbe3f7e8c195d9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7dbbe3f7e8c195d9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7dbbe3f7e8c195d9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7dbbe3f7e8c195d9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7dbbe3f7e8c195d9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7dbbe3f7e8c195d9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7dbbe3f7e8c195d9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7dbbe3f7e8c195d9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7dbbe3f7e8c195d9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7dbbe3f7e8c195d9)]
    fn reference_7dbbe3f7e8c195d9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7dbbe3f7e8c195d9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d6cb0050e89e0007(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D6CB0050E89E0007,
        GROUP_NAME,
        "count_rust_d_cm_ts_d6cb0050e89e0007"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d6cb0050e89e0007)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d6cb0050e89e0007)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d6cb0050e89e0007)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d6cb0050e89e0007)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d6cb0050e89e0007)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d6cb0050e89e0007)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d6cb0050e89e0007)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d6cb0050e89e0007)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d6cb0050e89e0007)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d6cb0050e89e0007)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d6cb0050e89e0007)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d6cb0050e89e0007)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d6cb0050e89e0007)]
    fn rust_d6cb0050e89e0007(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d6cb0050e89e0007"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d6cb0050e89e0007(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D6CB0050E89E0007,
        GROUP_NAME,
        "count_rust_d_cm_ts_d6cb0050e89e0007"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d6cb0050e89e0007)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d6cb0050e89e0007)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d6cb0050e89e0007)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d6cb0050e89e0007)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d6cb0050e89e0007)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d6cb0050e89e0007)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d6cb0050e89e0007)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d6cb0050e89e0007)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d6cb0050e89e0007)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d6cb0050e89e0007)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d6cb0050e89e0007)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d6cb0050e89e0007)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d6cb0050e89e0007)]
    fn reference_d6cb0050e89e0007(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d6cb0050e89e0007"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fcfdf026a7bca871(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FCFDF026A7BCA871, GROUP_NAME, "count_rust_cm_js_fcfdf026a7bca871")]
    #[bench::empty(args = (0usize), setup = setup_rust_fcfdf026a7bca871)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fcfdf026a7bca871)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fcfdf026a7bca871)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fcfdf026a7bca871)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fcfdf026a7bca871)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fcfdf026a7bca871)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fcfdf026a7bca871)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fcfdf026a7bca871)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fcfdf026a7bca871)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fcfdf026a7bca871)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fcfdf026a7bca871)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fcfdf026a7bca871)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fcfdf026a7bca871)]
    fn rust_fcfdf026a7bca871(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fcfdf026a7bca871"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fcfdf026a7bca871(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FCFDF026A7BCA871,
        GROUP_NAME,
        "count_rust_cm_js_fcfdf026a7bca871"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fcfdf026a7bca871)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fcfdf026a7bca871)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fcfdf026a7bca871)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fcfdf026a7bca871)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fcfdf026a7bca871)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fcfdf026a7bca871)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fcfdf026a7bca871)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fcfdf026a7bca871)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fcfdf026a7bca871)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fcfdf026a7bca871)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fcfdf026a7bca871)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fcfdf026a7bca871)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fcfdf026a7bca871)]
    fn reference_fcfdf026a7bca871(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fcfdf026a7bca871"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_23387ba4f34f7484(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_23387BA4F34F7484,
        GROUP_NAME,
        "count_rust_mc_tsx_23387ba4f34f7484"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_23387ba4f34f7484)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_23387ba4f34f7484)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_23387ba4f34f7484)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_23387ba4f34f7484)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_23387ba4f34f7484)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_23387ba4f34f7484)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_23387ba4f34f7484)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_23387ba4f34f7484)]
    #[bench::space_run(args = (8usize), setup = setup_rust_23387ba4f34f7484)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_23387ba4f34f7484)]
    #[bench::alternating(args = (10usize), setup = setup_rust_23387ba4f34f7484)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_23387ba4f34f7484)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_23387ba4f34f7484)]
    fn rust_23387ba4f34f7484(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_23387ba4f34f7484"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_23387ba4f34f7484(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_23387BA4F34F7484,
        GROUP_NAME,
        "count_rust_mc_tsx_23387ba4f34f7484"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_23387ba4f34f7484)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_23387ba4f34f7484)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_23387ba4f34f7484)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_23387ba4f34f7484)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_23387ba4f34f7484)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_23387ba4f34f7484)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_23387ba4f34f7484)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_23387ba4f34f7484)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_23387ba4f34f7484)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_23387ba4f34f7484)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_23387ba4f34f7484)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_23387ba4f34f7484)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_23387ba4f34f7484)]
    fn reference_23387ba4f34f7484(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_23387ba4f34f7484"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f33590657892444e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F33590657892444E,
        GROUP_NAME,
        "count_rust_cm_jsx_f33590657892444e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f33590657892444e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f33590657892444e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f33590657892444e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f33590657892444e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f33590657892444e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f33590657892444e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f33590657892444e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f33590657892444e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f33590657892444e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f33590657892444e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f33590657892444e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f33590657892444e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f33590657892444e)]
    fn rust_f33590657892444e(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f33590657892444e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f33590657892444e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F33590657892444E,
        GROUP_NAME,
        "count_rust_cm_jsx_f33590657892444e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f33590657892444e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f33590657892444e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f33590657892444e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f33590657892444e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f33590657892444e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f33590657892444e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f33590657892444e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f33590657892444e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f33590657892444e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f33590657892444e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f33590657892444e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f33590657892444e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f33590657892444e)]
    fn reference_f33590657892444e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f33590657892444e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2cf984faaf9b9651(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2CF984FAAF9B9651, GROUP_NAME, "count_rust_xslt_2cf984faaf9b9651")]
    #[bench::empty(args = (0usize), setup = setup_rust_2cf984faaf9b9651)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2cf984faaf9b9651)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2cf984faaf9b9651)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2cf984faaf9b9651)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2cf984faaf9b9651)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2cf984faaf9b9651)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2cf984faaf9b9651)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2cf984faaf9b9651)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2cf984faaf9b9651)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2cf984faaf9b9651)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2cf984faaf9b9651)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2cf984faaf9b9651)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2cf984faaf9b9651)]
    fn rust_2cf984faaf9b9651(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2cf984faaf9b9651"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2cf984faaf9b9651(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2CF984FAAF9B9651,
        GROUP_NAME,
        "count_rust_xslt_2cf984faaf9b9651"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2cf984faaf9b9651)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2cf984faaf9b9651)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2cf984faaf9b9651)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2cf984faaf9b9651)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2cf984faaf9b9651)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2cf984faaf9b9651)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2cf984faaf9b9651)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2cf984faaf9b9651)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2cf984faaf9b9651)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2cf984faaf9b9651)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2cf984faaf9b9651)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2cf984faaf9b9651)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2cf984faaf9b9651)]
    fn reference_2cf984faaf9b9651(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2cf984faaf9b9651"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_65c55c3f1c0c1191(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_65C55C3F1C0C1191, GROUP_NAME, "count_rust_tsx_65c55c3f1c0c1191")]
    #[bench::empty(args = (0usize), setup = setup_rust_65c55c3f1c0c1191)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_65c55c3f1c0c1191)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_65c55c3f1c0c1191)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_65c55c3f1c0c1191)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_65c55c3f1c0c1191)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_65c55c3f1c0c1191)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_65c55c3f1c0c1191)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_65c55c3f1c0c1191)]
    #[bench::space_run(args = (8usize), setup = setup_rust_65c55c3f1c0c1191)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_65c55c3f1c0c1191)]
    #[bench::alternating(args = (10usize), setup = setup_rust_65c55c3f1c0c1191)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_65c55c3f1c0c1191)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_65c55c3f1c0c1191)]
    fn rust_65c55c3f1c0c1191(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_65c55c3f1c0c1191"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_65c55c3f1c0c1191(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_65C55C3F1C0C1191,
        GROUP_NAME,
        "count_rust_tsx_65c55c3f1c0c1191"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_65c55c3f1c0c1191)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_65c55c3f1c0c1191)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_65c55c3f1c0c1191)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_65c55c3f1c0c1191)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_65c55c3f1c0c1191)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_65c55c3f1c0c1191)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_65c55c3f1c0c1191)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_65c55c3f1c0c1191)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_65c55c3f1c0c1191)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_65c55c3f1c0c1191)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_65c55c3f1c0c1191)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_65c55c3f1c0c1191)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_65c55c3f1c0c1191)]
    fn reference_65c55c3f1c0c1191(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_65c55c3f1c0c1191"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8600541ed42aaca9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8600541ED42AACA9, GROUP_NAME, "count_rust_html_8600541ed42aaca9")]
    #[bench::empty(args = (0usize), setup = setup_rust_8600541ed42aaca9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8600541ed42aaca9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8600541ed42aaca9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8600541ed42aaca9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8600541ed42aaca9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8600541ed42aaca9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8600541ed42aaca9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8600541ed42aaca9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8600541ed42aaca9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8600541ed42aaca9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8600541ed42aaca9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8600541ed42aaca9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8600541ed42aaca9)]
    fn rust_8600541ed42aaca9(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8600541ed42aaca9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8600541ed42aaca9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8600541ED42AACA9,
        GROUP_NAME,
        "count_rust_html_8600541ed42aaca9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8600541ed42aaca9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8600541ed42aaca9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8600541ed42aaca9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8600541ed42aaca9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8600541ed42aaca9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8600541ed42aaca9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8600541ed42aaca9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8600541ed42aaca9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8600541ed42aaca9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8600541ed42aaca9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8600541ed42aaca9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8600541ed42aaca9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8600541ed42aaca9)]
    fn reference_8600541ed42aaca9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8600541ed42aaca9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b26b7b69df6536c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B26B7B69DF6536C2,
        GROUP_NAME,
        "count_rust_perf_js_b26b7b69df6536c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b26b7b69df6536c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b26b7b69df6536c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b26b7b69df6536c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b26b7b69df6536c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b26b7b69df6536c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b26b7b69df6536c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b26b7b69df6536c2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b26b7b69df6536c2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b26b7b69df6536c2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b26b7b69df6536c2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b26b7b69df6536c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b26b7b69df6536c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b26b7b69df6536c2)]
    fn rust_b26b7b69df6536c2(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b26b7b69df6536c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b26b7b69df6536c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B26B7B69DF6536C2,
        GROUP_NAME,
        "count_rust_perf_js_b26b7b69df6536c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b26b7b69df6536c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b26b7b69df6536c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b26b7b69df6536c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b26b7b69df6536c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b26b7b69df6536c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b26b7b69df6536c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b26b7b69df6536c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b26b7b69df6536c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b26b7b69df6536c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b26b7b69df6536c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b26b7b69df6536c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b26b7b69df6536c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b26b7b69df6536c2)]
    fn reference_b26b7b69df6536c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b26b7b69df6536c2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_401652f4f76b89e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_401652F4F76B89E4,
        GROUP_NAME,
        "count_rust_placeholder_401652f4f76b89e4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_401652f4f76b89e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_401652f4f76b89e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_401652f4f76b89e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_401652f4f76b89e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_401652f4f76b89e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_401652f4f76b89e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_401652f4f76b89e4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_401652f4f76b89e4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_401652f4f76b89e4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_401652f4f76b89e4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_401652f4f76b89e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_401652f4f76b89e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_401652f4f76b89e4)]
    fn rust_401652f4f76b89e4(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_401652f4f76b89e4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_401652f4f76b89e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_401652F4F76B89E4,
        GROUP_NAME,
        "count_rust_placeholder_401652f4f76b89e4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_401652f4f76b89e4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_401652f4f76b89e4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_401652f4f76b89e4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_401652f4f76b89e4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_401652f4f76b89e4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_401652f4f76b89e4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_401652f4f76b89e4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_401652f4f76b89e4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_401652f4f76b89e4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_401652f4f76b89e4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_401652f4f76b89e4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_401652f4f76b89e4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_401652f4f76b89e4)]
    fn reference_401652f4f76b89e4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_401652f4f76b89e4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f7f1293ecbfb7d1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F7F1293ECBFB7D1B,
        GROUP_NAME,
        "count_rust_undefined_r_n_f7f1293ecbfb7d1b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f7f1293ecbfb7d1b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f7f1293ecbfb7d1b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f7f1293ecbfb7d1b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f7f1293ecbfb7d1b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f7f1293ecbfb7d1b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f7f1293ecbfb7d1b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f7f1293ecbfb7d1b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f7f1293ecbfb7d1b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f7f1293ecbfb7d1b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f7f1293ecbfb7d1b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f7f1293ecbfb7d1b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f7f1293ecbfb7d1b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f7f1293ecbfb7d1b)]
    fn rust_f7f1293ecbfb7d1b(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f7f1293ecbfb7d1b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f7f1293ecbfb7d1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F7F1293ECBFB7D1B,
        GROUP_NAME,
        "count_rust_undefined_r_n_f7f1293ecbfb7d1b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f7f1293ecbfb7d1b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f7f1293ecbfb7d1b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f7f1293ecbfb7d1b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f7f1293ecbfb7d1b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f7f1293ecbfb7d1b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f7f1293ecbfb7d1b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f7f1293ecbfb7d1b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f7f1293ecbfb7d1b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f7f1293ecbfb7d1b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f7f1293ecbfb7d1b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f7f1293ecbfb7d1b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f7f1293ecbfb7d1b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f7f1293ecbfb7d1b)]
    fn reference_f7f1293ecbfb7d1b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f7f1293ecbfb7d1b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2c6721221fb8e29e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2C6721221FB8E29E, GROUP_NAME, "count_rust_utf_8_2c6721221fb8e29e")]
    #[bench::empty(args = (0usize), setup = setup_rust_2c6721221fb8e29e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2c6721221fb8e29e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2c6721221fb8e29e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2c6721221fb8e29e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2c6721221fb8e29e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2c6721221fb8e29e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2c6721221fb8e29e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2c6721221fb8e29e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2c6721221fb8e29e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2c6721221fb8e29e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2c6721221fb8e29e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2c6721221fb8e29e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2c6721221fb8e29e)]
    fn rust_2c6721221fb8e29e(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2c6721221fb8e29e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2c6721221fb8e29e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2C6721221FB8E29E,
        GROUP_NAME,
        "count_rust_utf_8_2c6721221fb8e29e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2c6721221fb8e29e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2c6721221fb8e29e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2c6721221fb8e29e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2c6721221fb8e29e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2c6721221fb8e29e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2c6721221fb8e29e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2c6721221fb8e29e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2c6721221fb8e29e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2c6721221fb8e29e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2c6721221fb8e29e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2c6721221fb8e29e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2c6721221fb8e29e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2c6721221fb8e29e)]
    fn reference_2c6721221fb8e29e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2c6721221fb8e29e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2d772112b9c4645c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2D772112B9C4645C, GROUP_NAME, "count_rust_m_js_2d772112b9c4645c")]
    #[bench::empty(args = (0usize), setup = setup_rust_2d772112b9c4645c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2d772112b9c4645c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2d772112b9c4645c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2d772112b9c4645c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2d772112b9c4645c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2d772112b9c4645c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2d772112b9c4645c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2d772112b9c4645c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2d772112b9c4645c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2d772112b9c4645c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2d772112b9c4645c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2d772112b9c4645c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2d772112b9c4645c)]
    fn rust_2d772112b9c4645c(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2d772112b9c4645c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2d772112b9c4645c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2D772112B9C4645C,
        GROUP_NAME,
        "count_rust_m_js_2d772112b9c4645c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2d772112b9c4645c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2d772112b9c4645c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2d772112b9c4645c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2d772112b9c4645c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2d772112b9c4645c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2d772112b9c4645c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2d772112b9c4645c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2d772112b9c4645c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2d772112b9c4645c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2d772112b9c4645c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2d772112b9c4645c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2d772112b9c4645c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2d772112b9c4645c)]
    fn reference_2d772112b9c4645c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2d772112b9c4645c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_67f8c78545c9fa90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_67F8C78545C9FA90, GROUP_NAME, "count_rust_n_r_n_67f8c78545c9fa90")]
    #[bench::empty(args = (0usize), setup = setup_rust_67f8c78545c9fa90)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_67f8c78545c9fa90)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_67f8c78545c9fa90)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_67f8c78545c9fa90)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_67f8c78545c9fa90)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_67f8c78545c9fa90)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_67f8c78545c9fa90)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_67f8c78545c9fa90)]
    #[bench::space_run(args = (8usize), setup = setup_rust_67f8c78545c9fa90)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_67f8c78545c9fa90)]
    #[bench::alternating(args = (10usize), setup = setup_rust_67f8c78545c9fa90)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_67f8c78545c9fa90)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_67f8c78545c9fa90)]
    fn rust_67f8c78545c9fa90(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_67f8c78545c9fa90"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_67f8c78545c9fa90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_67F8C78545C9FA90,
        GROUP_NAME,
        "count_rust_n_r_n_67f8c78545c9fa90"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_67f8c78545c9fa90)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_67f8c78545c9fa90)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_67f8c78545c9fa90)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_67f8c78545c9fa90)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_67f8c78545c9fa90)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_67f8c78545c9fa90)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_67f8c78545c9fa90)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_67f8c78545c9fa90)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_67f8c78545c9fa90)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_67f8c78545c9fa90)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_67f8c78545c9fa90)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_67f8c78545c9fa90)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_67f8c78545c9fa90)]
    fn reference_67f8c78545c9fa90(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_67f8c78545c9fa90"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4d0239328bf7c869(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4D0239328BF7C869,
        GROUP_NAME,
        "count_javascript_no_flow_b_4d0239328bf7c869"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4d0239328bf7c869)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4d0239328bf7c869)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4d0239328bf7c869)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4d0239328bf7c869)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4d0239328bf7c869)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4d0239328bf7c869)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4d0239328bf7c869)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4d0239328bf7c869)]
    #[bench::space_run(args = (8usize), setup = setup_native_4d0239328bf7c869)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4d0239328bf7c869)]
    #[bench::alternating(args = (10usize), setup = setup_native_4d0239328bf7c869)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4d0239328bf7c869)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4d0239328bf7c869)]
    fn native_4d0239328bf7c869(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4d0239328bf7c869"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4d0239328bf7c869(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4D0239328BF7C869,
        GROUP_NAME,
        "count_rust_no_flow_b_4d0239328bf7c869"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4d0239328bf7c869)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4d0239328bf7c869)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4d0239328bf7c869)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4d0239328bf7c869)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4d0239328bf7c869)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4d0239328bf7c869)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4d0239328bf7c869)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4d0239328bf7c869)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4d0239328bf7c869)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4d0239328bf7c869)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4d0239328bf7c869)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4d0239328bf7c869)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4d0239328bf7c869)]
    fn rust_4d0239328bf7c869(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4d0239328bf7c869"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4d0239328bf7c869(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4D0239328BF7C869,
        GROUP_NAME,
        "count_rust_no_flow_b_4d0239328bf7c869"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4d0239328bf7c869)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4d0239328bf7c869)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4d0239328bf7c869)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4d0239328bf7c869)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4d0239328bf7c869)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4d0239328bf7c869)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4d0239328bf7c869)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4d0239328bf7c869)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4d0239328bf7c869)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4d0239328bf7c869)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4d0239328bf7c869)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4d0239328bf7c869)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4d0239328bf7c869)]
    fn reference_4d0239328bf7c869(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4d0239328bf7c869"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5b645442acbba973(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5B645442ACBBA973, GROUP_NAME, "count_rust_m_jsx_5b645442acbba973")]
    #[bench::empty(args = (0usize), setup = setup_rust_5b645442acbba973)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5b645442acbba973)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5b645442acbba973)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5b645442acbba973)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5b645442acbba973)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5b645442acbba973)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5b645442acbba973)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5b645442acbba973)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5b645442acbba973)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5b645442acbba973)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5b645442acbba973)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5b645442acbba973)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5b645442acbba973)]
    fn rust_5b645442acbba973(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5b645442acbba973"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5b645442acbba973(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5B645442ACBBA973,
        GROUP_NAME,
        "count_rust_m_jsx_5b645442acbba973"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5b645442acbba973)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5b645442acbba973)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5b645442acbba973)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5b645442acbba973)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5b645442acbba973)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5b645442acbba973)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5b645442acbba973)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5b645442acbba973)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5b645442acbba973)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5b645442acbba973)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5b645442acbba973)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5b645442acbba973)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5b645442acbba973)]
    fn reference_5b645442acbba973(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5b645442acbba973"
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
                criterion::BenchmarkId::new(RUST_BD0BE75DEFC7905E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bd0be75defc7905e(regime);
                    bencher.iter(|| rust_bd0be75defc7905e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD0BE75DEFC7905E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd0be75defc7905e(regime);
                    bencher.iter(|| reference_bd0be75defc7905e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E1F3CCE8209242E0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e1f3cce8209242e0(regime);
                    bencher.iter(|| rust_e1f3cce8209242e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E1F3CCE8209242E0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e1f3cce8209242e0(regime);
                    bencher.iter(|| reference_e1f3cce8209242e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4D19F83877800D50.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4d19f83877800d50(regime);
                    bencher.iter(|| rust_4d19f83877800d50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4D19F83877800D50.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4d19f83877800d50(regime);
                    bencher.iter(|| reference_4d19f83877800d50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC256E663D4C8752.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc256e663d4c8752(regime);
                    bencher.iter(|| rust_cc256e663d4c8752(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC256E663D4C8752.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc256e663d4c8752(regime);
                    bencher.iter(|| reference_cc256e663d4c8752(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6722F01645B17122.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6722f01645b17122(regime);
                    bencher.iter(|| rust_6722f01645b17122(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6722F01645B17122.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6722f01645b17122(regime);
                    bencher.iter(|| reference_6722f01645b17122(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2E3CCE0AFC75A349.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2e3cce0afc75a349(regime);
                    bencher.iter(|| rust_2e3cce0afc75a349(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2E3CCE0AFC75A349.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2e3cce0afc75a349(regime);
                    bencher.iter(|| reference_2e3cce0afc75a349(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_569D5F4905F56866.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_569d5f4905f56866(regime);
                    bencher.iter(|| rust_569d5f4905f56866(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_569D5F4905F56866.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_569d5f4905f56866(regime);
                    bencher.iter(|| reference_569d5f4905f56866(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BE60FA8B2AE7FA26.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_be60fa8b2ae7fa26(regime);
                    bencher.iter(|| rust_be60fa8b2ae7fa26(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE60FA8B2AE7FA26.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be60fa8b2ae7fa26(regime);
                    bencher.iter(|| reference_be60fa8b2ae7fa26(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5C7A26F7BBA56F4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5c7a26f7bba56f4f(regime);
                    bencher.iter(|| rust_5c7a26f7bba56f4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5C7A26F7BBA56F4F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5c7a26f7bba56f4f(regime);
                    bencher.iter(|| reference_5c7a26f7bba56f4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7DBBE3F7E8C195D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7dbbe3f7e8c195d9(regime);
                    bencher.iter(|| rust_7dbbe3f7e8c195d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7DBBE3F7E8C195D9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7dbbe3f7e8c195d9(regime);
                    bencher.iter(|| reference_7dbbe3f7e8c195d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D6CB0050E89E0007.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d6cb0050e89e0007(regime);
                    bencher.iter(|| rust_d6cb0050e89e0007(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D6CB0050E89E0007.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d6cb0050e89e0007(regime);
                    bencher.iter(|| reference_d6cb0050e89e0007(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FCFDF026A7BCA871.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fcfdf026a7bca871(regime);
                    bencher.iter(|| rust_fcfdf026a7bca871(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FCFDF026A7BCA871.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fcfdf026a7bca871(regime);
                    bencher.iter(|| reference_fcfdf026a7bca871(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_23387BA4F34F7484.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_23387ba4f34f7484(regime);
                    bencher.iter(|| rust_23387ba4f34f7484(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_23387BA4F34F7484.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_23387ba4f34f7484(regime);
                    bencher.iter(|| reference_23387ba4f34f7484(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F33590657892444E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f33590657892444e(regime);
                    bencher.iter(|| rust_f33590657892444e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F33590657892444E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f33590657892444e(regime);
                    bencher.iter(|| reference_f33590657892444e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2CF984FAAF9B9651.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2cf984faaf9b9651(regime);
                    bencher.iter(|| rust_2cf984faaf9b9651(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2CF984FAAF9B9651.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2cf984faaf9b9651(regime);
                    bencher.iter(|| reference_2cf984faaf9b9651(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_65C55C3F1C0C1191.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_65c55c3f1c0c1191(regime);
                    bencher.iter(|| rust_65c55c3f1c0c1191(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_65C55C3F1C0C1191.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_65c55c3f1c0c1191(regime);
                    bencher.iter(|| reference_65c55c3f1c0c1191(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8600541ED42AACA9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8600541ed42aaca9(regime);
                    bencher.iter(|| rust_8600541ed42aaca9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8600541ED42AACA9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8600541ed42aaca9(regime);
                    bencher.iter(|| reference_8600541ed42aaca9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B26B7B69DF6536C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b26b7b69df6536c2(regime);
                    bencher.iter(|| rust_b26b7b69df6536c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B26B7B69DF6536C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b26b7b69df6536c2(regime);
                    bencher.iter(|| reference_b26b7b69df6536c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_401652F4F76B89E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_401652f4f76b89e4(regime);
                    bencher.iter(|| rust_401652f4f76b89e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_401652F4F76B89E4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_401652f4f76b89e4(regime);
                    bencher.iter(|| reference_401652f4f76b89e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F7F1293ECBFB7D1B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f7f1293ecbfb7d1b(regime);
                    bencher.iter(|| rust_f7f1293ecbfb7d1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F7F1293ECBFB7D1B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f7f1293ecbfb7d1b(regime);
                    bencher.iter(|| reference_f7f1293ecbfb7d1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2C6721221FB8E29E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2c6721221fb8e29e(regime);
                    bencher.iter(|| rust_2c6721221fb8e29e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2C6721221FB8E29E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2c6721221fb8e29e(regime);
                    bencher.iter(|| reference_2c6721221fb8e29e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2D772112B9C4645C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2d772112b9c4645c(regime);
                    bencher.iter(|| rust_2d772112b9c4645c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2D772112B9C4645C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2d772112b9c4645c(regime);
                    bencher.iter(|| reference_2d772112b9c4645c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_67F8C78545C9FA90.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_67f8c78545c9fa90(regime);
                    bencher.iter(|| rust_67f8c78545c9fa90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_67F8C78545C9FA90.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_67f8c78545c9fa90(regime);
                    bencher.iter(|| reference_67f8c78545c9fa90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4D0239328BF7C869.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4d0239328bf7c869(regime);
                    bencher.iter(|| native_4d0239328bf7c869(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4D0239328BF7C869.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4d0239328bf7c869(regime);
                    bencher.iter(|| rust_4d0239328bf7c869(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4D0239328BF7C869.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4d0239328bf7c869(regime);
                    bencher.iter(|| reference_4d0239328bf7c869(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5B645442ACBBA973.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5b645442acbba973(regime);
                    bencher.iter(|| rust_5b645442acbba973(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5B645442ACBBA973.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5b645442acbba973(regime);
                    bencher.iter(|| reference_5b645442acbba973(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_BD0BE75DEFC7905E , REFERENCE_BD0BE75DEFC7905E , RUST_E1F3CCE8209242E0 , REFERENCE_E1F3CCE8209242E0 , RUST_4D19F83877800D50 , REFERENCE_4D19F83877800D50 , RUST_CC256E663D4C8752 , REFERENCE_CC256E663D4C8752 , RUST_6722F01645B17122 , REFERENCE_6722F01645B17122 , RUST_2E3CCE0AFC75A349 , REFERENCE_2E3CCE0AFC75A349 , RUST_569D5F4905F56866 , REFERENCE_569D5F4905F56866 , RUST_BE60FA8B2AE7FA26 , REFERENCE_BE60FA8B2AE7FA26 , RUST_5C7A26F7BBA56F4F , REFERENCE_5C7A26F7BBA56F4F , RUST_7DBBE3F7E8C195D9 , REFERENCE_7DBBE3F7E8C195D9 , RUST_D6CB0050E89E0007 , REFERENCE_D6CB0050E89E0007 , RUST_FCFDF026A7BCA871 , REFERENCE_FCFDF026A7BCA871 , RUST_23387BA4F34F7484 , REFERENCE_23387BA4F34F7484 , RUST_F33590657892444E , REFERENCE_F33590657892444E , RUST_2CF984FAAF9B9651 , REFERENCE_2CF984FAAF9B9651 , RUST_65C55C3F1C0C1191 , REFERENCE_65C55C3F1C0C1191 , RUST_8600541ED42AACA9 , REFERENCE_8600541ED42AACA9 , RUST_B26B7B69DF6536C2 , REFERENCE_B26B7B69DF6536C2 , RUST_401652F4F76B89E4 , REFERENCE_401652F4F76B89E4 , RUST_F7F1293ECBFB7D1B , REFERENCE_F7F1293ECBFB7D1B , RUST_2C6721221FB8E29E , REFERENCE_2C6721221FB8E29E , RUST_2D772112B9C4645C , REFERENCE_2D772112B9C4645C , RUST_67F8C78545C9FA90 , REFERENCE_67F8C78545C9FA90 , NATIVE_4D0239328BF7C869 , RUST_4D0239328BF7C869 , REFERENCE_4D0239328BF7C869 , RUST_5B645442ACBBA973 , REFERENCE_5B645442ACBBA973] , } , } ,);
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
