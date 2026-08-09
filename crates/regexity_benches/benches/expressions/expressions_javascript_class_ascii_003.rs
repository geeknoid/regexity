//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_class_ascii_003";
regexity::regex!(Native0, "[\\\\\\n]", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "[\\\\\\n]", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "[.:]", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "[.:]", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "[>/=\"'\\u0009\\u000a\\u000c\\u000d\\u0020]",
    dialect = JavaScript
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "[>/=\"'\\u0009\\u000a\\u000c\\u000d\\u0020]",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "[\\x00-\\x0F]", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "[\\x00-\\x0F]", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "g|t", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "g|t", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "[:\\.]", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "[:\\.]", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "'|\\n", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "'|\\n", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "[()}<>$|&;\"'\\n\\t ]", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "[()}<>$|&;\"'\\n\\t ]", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "[a-zA-Z]", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "[a-zA-Z]", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "[-_.]", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "[-_.]", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "[\\n ]", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "[\\n ]", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "[-_]", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "[-_]", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "[-.]", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "[-.]", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "a|q", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "a|q", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "[\"']", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "[\"']", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "[\\u0000-\\u0009\\u000b-\\u001a]",
    dialect = JavaScript
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "[\\u0000-\\u0009\\u000b-\\u001a]", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "[ /-]", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "[ /-]", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "[\\r\\n\"]", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "[\\r\\n\"]", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "[&<>\"']", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "[&<>\"']", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "[0-9a-fA-F]", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "[0-9a-fA-F]", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "[#?]", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "[#?]", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\"|\\\\", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\"|\\\\", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
static ENTRIES: [support::Entry; 22usize] = [
    support::Entry {
        local: 0usize,
        index: 5668usize,
        id: "cb6040c6fc1dc7bb",
        pattern: "[\\\\\\n]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 5458usize,
        id: "cca37c661628ed7d",
        pattern: "[.:]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/npm.js",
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
        index: 5547usize,
        id: "cdf054e6ffee4d2a",
        pattern: "[>/=\"'\\u0009\\u000a\\u000c\\u000d\\u0020]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/shared/src/domAttrConfig.ts",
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
        index: 5808usize,
        id: "d190b65d7eaff562",
        pattern: "[\\x00-\\x0F]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-parsers/sources/grammars/resolution.js",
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
        index: 13342usize,
        id: "d5306518faec9eae",
        pattern: "g|t",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/nodes/tsl/TSLCore.js",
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
        index: 5532usize,
        id: "d53b6ed00a1f0aa9",
        pattern: "[:\\.]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/injected/src/selectorGenerator.ts",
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
        index: 486usize,
        id: "dc76a75a605a4208",
        pattern: "'|\\n",
        engine: "ECMAScript RegExp",
        url: "https://github.com/puppeteer/puppeteer/blob/18d58ff50af8075115c1c15916c97c16fac45796/packages/puppeteer-core/tools/ensure-correct-devtools-protocol-package.mts",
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
        index: 5394usize,
        id: "de09399b21432de3",
        pattern: "[()}<>$|&;\"'\\n\\t ]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-parsers/sources/shell.ts",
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
        index: 6171usize,
        id: "dffc174161108ea5",
        pattern: "[a-zA-Z]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/ariaSnapshot.ts",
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
        index: 5441usize,
        id: "e384a68f0a1a2d17",
        pattern: "[-_.]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/config/package-is-installable/src/inferPlatformFromPackageName.ts",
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
        index: 5680usize,
        id: "e41bee0be1708bb3",
        pattern: "[\\n ]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-yaml/print/mapping-item.js",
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
        index: 5444usize,
        id: "e57ef76623eb5419",
        pattern: "[-_]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/runtime-core/src/component.ts",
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
        index: 5425usize,
        id: "e6263366247a0434",
        pattern: "[-.]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/linux-browser-dependencies/inside_docker/list_dependencies.js",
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
        index: 13098usize,
        id: "e726a01905477293",
        pattern: "a|q",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/nodes/tsl/TSLCore.js",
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
        index: 5329usize,
        id: "eed25c662963ad60",
        pattern: "[\"']",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-html/parse/postprocess.js",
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
        index: 5768usize,
        id: "f1cf7b450b96893c",
        pattern: "[\\u0000-\\u0009\\u000b-\\u001a]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rule-tester/rule-tester.js",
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
        index: 5293usize,
        id: "f204baa9da32f965",
        pattern: "[ /-]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/chartjs/Chart.js/blob/cb02e1d207bd4c4c40b20c259017f85f26f1e30a/karma.conf.cjs",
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
        index: 5710usize,
        id: "f2753afebd72a6fb",
        pattern: "[\\r\\n\"]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/helpers/formDataToStream.js",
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
        index: 5361usize,
        id: "f338e0168432dd38",
        pattern: "[&<>\"']",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/cli-engine/formatters/html.js",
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
        index: 5500usize,
        id: "f7274b01fd1e7377",
        pattern: "[0-9a-fA-F]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/print/index.js",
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
        index: 5344usize,
        id: "f7ef85662eae1143",
        pattern: "[#?]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/src/Chunk.ts",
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
        index: 290usize,
        id: "fa5725840daf8bfb",
        pattern: "\"|\\\\",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/expect/src/print.ts",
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
];
mod measurements {
    use super::*;
    fn setup_rust_cb6040c6fc1dc7bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CB6040C6FC1DC7BB, GROUP_NAME, "count_rust_n_cb6040c6fc1dc7bb")]
    #[bench::empty(args = (0usize), setup = setup_rust_cb6040c6fc1dc7bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cb6040c6fc1dc7bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cb6040c6fc1dc7bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cb6040c6fc1dc7bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cb6040c6fc1dc7bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cb6040c6fc1dc7bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cb6040c6fc1dc7bb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cb6040c6fc1dc7bb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cb6040c6fc1dc7bb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cb6040c6fc1dc7bb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cb6040c6fc1dc7bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cb6040c6fc1dc7bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cb6040c6fc1dc7bb)]
    fn rust_cb6040c6fc1dc7bb(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cb6040c6fc1dc7bb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cb6040c6fc1dc7bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CB6040C6FC1DC7BB,
        GROUP_NAME,
        "count_rust_n_cb6040c6fc1dc7bb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cb6040c6fc1dc7bb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cb6040c6fc1dc7bb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cb6040c6fc1dc7bb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cb6040c6fc1dc7bb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cb6040c6fc1dc7bb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cb6040c6fc1dc7bb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cb6040c6fc1dc7bb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cb6040c6fc1dc7bb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cb6040c6fc1dc7bb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cb6040c6fc1dc7bb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cb6040c6fc1dc7bb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cb6040c6fc1dc7bb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cb6040c6fc1dc7bb)]
    fn reference_cb6040c6fc1dc7bb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cb6040c6fc1dc7bb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cca37c661628ed7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CCA37C661628ED7D,
        GROUP_NAME,
        "count_rust_pattern_cca37c661628ed7d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cca37c661628ed7d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cca37c661628ed7d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cca37c661628ed7d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cca37c661628ed7d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cca37c661628ed7d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cca37c661628ed7d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cca37c661628ed7d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cca37c661628ed7d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cca37c661628ed7d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cca37c661628ed7d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cca37c661628ed7d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cca37c661628ed7d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cca37c661628ed7d)]
    fn rust_cca37c661628ed7d(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cca37c661628ed7d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cca37c661628ed7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CCA37C661628ED7D,
        GROUP_NAME,
        "count_rust_pattern_cca37c661628ed7d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cca37c661628ed7d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cca37c661628ed7d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cca37c661628ed7d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cca37c661628ed7d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cca37c661628ed7d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cca37c661628ed7d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cca37c661628ed7d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cca37c661628ed7d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cca37c661628ed7d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cca37c661628ed7d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cca37c661628ed7d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cca37c661628ed7d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cca37c661628ed7d)]
    fn reference_cca37c661628ed7d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cca37c661628ed7d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cdf054e6ffee4d2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CDF054E6FFEE4D2A,
        GROUP_NAME,
        "count_rust_u0009_u000a_u000c_u000d_cdf054e6ffee4d2a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cdf054e6ffee4d2a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cdf054e6ffee4d2a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cdf054e6ffee4d2a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cdf054e6ffee4d2a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cdf054e6ffee4d2a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cdf054e6ffee4d2a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cdf054e6ffee4d2a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cdf054e6ffee4d2a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cdf054e6ffee4d2a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cdf054e6ffee4d2a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cdf054e6ffee4d2a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cdf054e6ffee4d2a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cdf054e6ffee4d2a)]
    fn rust_cdf054e6ffee4d2a(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cdf054e6ffee4d2a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cdf054e6ffee4d2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CDF054E6FFEE4D2A,
        GROUP_NAME,
        "count_rust_u0009_u000a_u000c_u000d_cdf054e6ffee4d2a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cdf054e6ffee4d2a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cdf054e6ffee4d2a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cdf054e6ffee4d2a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cdf054e6ffee4d2a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cdf054e6ffee4d2a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cdf054e6ffee4d2a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cdf054e6ffee4d2a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cdf054e6ffee4d2a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cdf054e6ffee4d2a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cdf054e6ffee4d2a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cdf054e6ffee4d2a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cdf054e6ffee4d2a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cdf054e6ffee4d2a)]
    fn reference_cdf054e6ffee4d2a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cdf054e6ffee4d2a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d190b65d7eaff562(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D190B65D7EAFF562,
        GROUP_NAME,
        "count_rust_x00_x0f_d190b65d7eaff562"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d190b65d7eaff562)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d190b65d7eaff562)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d190b65d7eaff562)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d190b65d7eaff562)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d190b65d7eaff562)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d190b65d7eaff562)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d190b65d7eaff562)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d190b65d7eaff562)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d190b65d7eaff562)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d190b65d7eaff562)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d190b65d7eaff562)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d190b65d7eaff562)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d190b65d7eaff562)]
    fn rust_d190b65d7eaff562(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d190b65d7eaff562"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d190b65d7eaff562(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D190B65D7EAFF562,
        GROUP_NAME,
        "count_rust_x00_x0f_d190b65d7eaff562"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d190b65d7eaff562)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d190b65d7eaff562)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d190b65d7eaff562)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d190b65d7eaff562)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d190b65d7eaff562)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d190b65d7eaff562)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d190b65d7eaff562)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d190b65d7eaff562)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d190b65d7eaff562)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d190b65d7eaff562)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d190b65d7eaff562)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d190b65d7eaff562)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d190b65d7eaff562)]
    fn reference_d190b65d7eaff562(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d190b65d7eaff562"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d5306518faec9eae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D5306518FAEC9EAE, GROUP_NAME, "count_rust_g_t_d5306518faec9eae")]
    #[bench::empty(args = (0usize), setup = setup_rust_d5306518faec9eae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d5306518faec9eae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d5306518faec9eae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d5306518faec9eae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d5306518faec9eae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d5306518faec9eae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d5306518faec9eae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d5306518faec9eae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d5306518faec9eae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d5306518faec9eae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d5306518faec9eae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d5306518faec9eae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d5306518faec9eae)]
    fn rust_d5306518faec9eae(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d5306518faec9eae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d5306518faec9eae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D5306518FAEC9EAE,
        GROUP_NAME,
        "count_rust_g_t_d5306518faec9eae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d5306518faec9eae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d5306518faec9eae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d5306518faec9eae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d5306518faec9eae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d5306518faec9eae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d5306518faec9eae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d5306518faec9eae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d5306518faec9eae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d5306518faec9eae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d5306518faec9eae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d5306518faec9eae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d5306518faec9eae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d5306518faec9eae)]
    fn reference_d5306518faec9eae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d5306518faec9eae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d53b6ed00a1f0aa9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D53B6ED00A1F0AA9,
        GROUP_NAME,
        "count_rust_pattern_d53b6ed00a1f0aa9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d53b6ed00a1f0aa9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d53b6ed00a1f0aa9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d53b6ed00a1f0aa9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d53b6ed00a1f0aa9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d53b6ed00a1f0aa9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d53b6ed00a1f0aa9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d53b6ed00a1f0aa9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d53b6ed00a1f0aa9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d53b6ed00a1f0aa9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d53b6ed00a1f0aa9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d53b6ed00a1f0aa9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d53b6ed00a1f0aa9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d53b6ed00a1f0aa9)]
    fn rust_d53b6ed00a1f0aa9(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d53b6ed00a1f0aa9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d53b6ed00a1f0aa9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D53B6ED00A1F0AA9,
        GROUP_NAME,
        "count_rust_pattern_d53b6ed00a1f0aa9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d53b6ed00a1f0aa9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d53b6ed00a1f0aa9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d53b6ed00a1f0aa9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d53b6ed00a1f0aa9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d53b6ed00a1f0aa9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d53b6ed00a1f0aa9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d53b6ed00a1f0aa9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d53b6ed00a1f0aa9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d53b6ed00a1f0aa9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d53b6ed00a1f0aa9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d53b6ed00a1f0aa9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d53b6ed00a1f0aa9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d53b6ed00a1f0aa9)]
    fn reference_d53b6ed00a1f0aa9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d53b6ed00a1f0aa9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dc76a75a605a4208(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DC76A75A605A4208, GROUP_NAME, "count_rust_n_dc76a75a605a4208")]
    #[bench::empty(args = (0usize), setup = setup_rust_dc76a75a605a4208)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dc76a75a605a4208)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dc76a75a605a4208)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dc76a75a605a4208)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dc76a75a605a4208)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dc76a75a605a4208)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dc76a75a605a4208)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dc76a75a605a4208)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dc76a75a605a4208)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dc76a75a605a4208)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dc76a75a605a4208)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dc76a75a605a4208)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dc76a75a605a4208)]
    fn rust_dc76a75a605a4208(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dc76a75a605a4208"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dc76a75a605a4208(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DC76A75A605A4208,
        GROUP_NAME,
        "count_rust_n_dc76a75a605a4208"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dc76a75a605a4208)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dc76a75a605a4208)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dc76a75a605a4208)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dc76a75a605a4208)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dc76a75a605a4208)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dc76a75a605a4208)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dc76a75a605a4208)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dc76a75a605a4208)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dc76a75a605a4208)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dc76a75a605a4208)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dc76a75a605a4208)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dc76a75a605a4208)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dc76a75a605a4208)]
    fn reference_dc76a75a605a4208(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dc76a75a605a4208"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_de09399b21432de3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DE09399B21432DE3, GROUP_NAME, "count_rust_n_t_de09399b21432de3")]
    #[bench::empty(args = (0usize), setup = setup_rust_de09399b21432de3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_de09399b21432de3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_de09399b21432de3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_de09399b21432de3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_de09399b21432de3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_de09399b21432de3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_de09399b21432de3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_de09399b21432de3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_de09399b21432de3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_de09399b21432de3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_de09399b21432de3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_de09399b21432de3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_de09399b21432de3)]
    fn rust_de09399b21432de3(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_de09399b21432de3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_de09399b21432de3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DE09399B21432DE3,
        GROUP_NAME,
        "count_rust_n_t_de09399b21432de3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_de09399b21432de3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_de09399b21432de3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_de09399b21432de3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_de09399b21432de3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_de09399b21432de3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_de09399b21432de3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_de09399b21432de3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_de09399b21432de3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_de09399b21432de3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_de09399b21432de3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_de09399b21432de3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_de09399b21432de3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_de09399b21432de3)]
    fn reference_de09399b21432de3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_de09399b21432de3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dffc174161108ea5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DFFC174161108EA5,
        GROUP_NAME,
        "count_rust_a_za_z_dffc174161108ea5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dffc174161108ea5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dffc174161108ea5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dffc174161108ea5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dffc174161108ea5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dffc174161108ea5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dffc174161108ea5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dffc174161108ea5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dffc174161108ea5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dffc174161108ea5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dffc174161108ea5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dffc174161108ea5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dffc174161108ea5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dffc174161108ea5)]
    fn rust_dffc174161108ea5(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dffc174161108ea5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dffc174161108ea5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DFFC174161108EA5,
        GROUP_NAME,
        "count_rust_a_za_z_dffc174161108ea5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dffc174161108ea5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dffc174161108ea5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dffc174161108ea5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dffc174161108ea5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dffc174161108ea5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dffc174161108ea5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dffc174161108ea5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dffc174161108ea5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dffc174161108ea5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dffc174161108ea5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dffc174161108ea5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dffc174161108ea5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dffc174161108ea5)]
    fn reference_dffc174161108ea5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dffc174161108ea5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e384a68f0a1a2d17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E384A68F0A1A2D17,
        GROUP_NAME,
        "count_rust_pattern_e384a68f0a1a2d17"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e384a68f0a1a2d17)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e384a68f0a1a2d17)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e384a68f0a1a2d17)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e384a68f0a1a2d17)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e384a68f0a1a2d17)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e384a68f0a1a2d17)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e384a68f0a1a2d17)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e384a68f0a1a2d17)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e384a68f0a1a2d17)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e384a68f0a1a2d17)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e384a68f0a1a2d17)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e384a68f0a1a2d17)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e384a68f0a1a2d17)]
    fn rust_e384a68f0a1a2d17(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e384a68f0a1a2d17"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e384a68f0a1a2d17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E384A68F0A1A2D17,
        GROUP_NAME,
        "count_rust_pattern_e384a68f0a1a2d17"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e384a68f0a1a2d17)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e384a68f0a1a2d17)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e384a68f0a1a2d17)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e384a68f0a1a2d17)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e384a68f0a1a2d17)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e384a68f0a1a2d17)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e384a68f0a1a2d17)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e384a68f0a1a2d17)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e384a68f0a1a2d17)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e384a68f0a1a2d17)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e384a68f0a1a2d17)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e384a68f0a1a2d17)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e384a68f0a1a2d17)]
    fn reference_e384a68f0a1a2d17(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e384a68f0a1a2d17"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e41bee0be1708bb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E41BEE0BE1708BB3, GROUP_NAME, "count_rust_n_e41bee0be1708bb3")]
    #[bench::empty(args = (0usize), setup = setup_rust_e41bee0be1708bb3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e41bee0be1708bb3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e41bee0be1708bb3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e41bee0be1708bb3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e41bee0be1708bb3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e41bee0be1708bb3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e41bee0be1708bb3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e41bee0be1708bb3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e41bee0be1708bb3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e41bee0be1708bb3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e41bee0be1708bb3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e41bee0be1708bb3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e41bee0be1708bb3)]
    fn rust_e41bee0be1708bb3(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e41bee0be1708bb3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e41bee0be1708bb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E41BEE0BE1708BB3,
        GROUP_NAME,
        "count_rust_n_e41bee0be1708bb3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e41bee0be1708bb3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e41bee0be1708bb3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e41bee0be1708bb3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e41bee0be1708bb3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e41bee0be1708bb3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e41bee0be1708bb3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e41bee0be1708bb3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e41bee0be1708bb3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e41bee0be1708bb3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e41bee0be1708bb3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e41bee0be1708bb3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e41bee0be1708bb3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e41bee0be1708bb3)]
    fn reference_e41bee0be1708bb3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e41bee0be1708bb3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e57ef76623eb5419(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E57EF76623EB5419,
        GROUP_NAME,
        "count_rust_pattern_e57ef76623eb5419"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e57ef76623eb5419)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e57ef76623eb5419)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e57ef76623eb5419)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e57ef76623eb5419)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e57ef76623eb5419)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e57ef76623eb5419)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e57ef76623eb5419)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e57ef76623eb5419)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e57ef76623eb5419)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e57ef76623eb5419)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e57ef76623eb5419)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e57ef76623eb5419)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e57ef76623eb5419)]
    fn rust_e57ef76623eb5419(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e57ef76623eb5419"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e57ef76623eb5419(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E57EF76623EB5419,
        GROUP_NAME,
        "count_rust_pattern_e57ef76623eb5419"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e57ef76623eb5419)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e57ef76623eb5419)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e57ef76623eb5419)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e57ef76623eb5419)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e57ef76623eb5419)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e57ef76623eb5419)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e57ef76623eb5419)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e57ef76623eb5419)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e57ef76623eb5419)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e57ef76623eb5419)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e57ef76623eb5419)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e57ef76623eb5419)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e57ef76623eb5419)]
    fn reference_e57ef76623eb5419(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e57ef76623eb5419"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e6263366247a0434(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E6263366247A0434,
        GROUP_NAME,
        "count_rust_pattern_e6263366247a0434"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e6263366247a0434)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e6263366247a0434)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e6263366247a0434)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e6263366247a0434)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e6263366247a0434)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e6263366247a0434)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e6263366247a0434)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e6263366247a0434)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e6263366247a0434)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e6263366247a0434)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e6263366247a0434)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e6263366247a0434)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e6263366247a0434)]
    fn rust_e6263366247a0434(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e6263366247a0434"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e6263366247a0434(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E6263366247A0434,
        GROUP_NAME,
        "count_rust_pattern_e6263366247a0434"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e6263366247a0434)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e6263366247a0434)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e6263366247a0434)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e6263366247a0434)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e6263366247a0434)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e6263366247a0434)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e6263366247a0434)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e6263366247a0434)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e6263366247a0434)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e6263366247a0434)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e6263366247a0434)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e6263366247a0434)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e6263366247a0434)]
    fn reference_e6263366247a0434(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e6263366247a0434"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e726a01905477293(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E726A01905477293, GROUP_NAME, "count_rust_a_q_e726a01905477293")]
    #[bench::empty(args = (0usize), setup = setup_rust_e726a01905477293)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e726a01905477293)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e726a01905477293)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e726a01905477293)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e726a01905477293)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e726a01905477293)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e726a01905477293)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e726a01905477293)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e726a01905477293)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e726a01905477293)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e726a01905477293)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e726a01905477293)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e726a01905477293)]
    fn rust_e726a01905477293(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e726a01905477293"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e726a01905477293(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E726A01905477293,
        GROUP_NAME,
        "count_rust_a_q_e726a01905477293"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e726a01905477293)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e726a01905477293)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e726a01905477293)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e726a01905477293)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e726a01905477293)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e726a01905477293)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e726a01905477293)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e726a01905477293)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e726a01905477293)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e726a01905477293)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e726a01905477293)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e726a01905477293)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e726a01905477293)]
    fn reference_e726a01905477293(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e726a01905477293"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eed25c662963ad60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EED25C662963AD60,
        GROUP_NAME,
        "count_rust_pattern_eed25c662963ad60"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eed25c662963ad60)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eed25c662963ad60)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eed25c662963ad60)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eed25c662963ad60)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eed25c662963ad60)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eed25c662963ad60)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eed25c662963ad60)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eed25c662963ad60)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eed25c662963ad60)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eed25c662963ad60)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eed25c662963ad60)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eed25c662963ad60)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eed25c662963ad60)]
    fn rust_eed25c662963ad60(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eed25c662963ad60"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eed25c662963ad60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EED25C662963AD60,
        GROUP_NAME,
        "count_rust_pattern_eed25c662963ad60"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eed25c662963ad60)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eed25c662963ad60)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eed25c662963ad60)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eed25c662963ad60)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eed25c662963ad60)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eed25c662963ad60)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eed25c662963ad60)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eed25c662963ad60)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eed25c662963ad60)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eed25c662963ad60)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eed25c662963ad60)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eed25c662963ad60)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eed25c662963ad60)]
    fn reference_eed25c662963ad60(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eed25c662963ad60"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f1cf7b450b96893c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F1CF7B450B96893C,
        GROUP_NAME,
        "count_rust_u0000_u0009_u000b_u001a_f1cf7b450b96893c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f1cf7b450b96893c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f1cf7b450b96893c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f1cf7b450b96893c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f1cf7b450b96893c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f1cf7b450b96893c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f1cf7b450b96893c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f1cf7b450b96893c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f1cf7b450b96893c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f1cf7b450b96893c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f1cf7b450b96893c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f1cf7b450b96893c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f1cf7b450b96893c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f1cf7b450b96893c)]
    fn rust_f1cf7b450b96893c(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f1cf7b450b96893c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f1cf7b450b96893c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F1CF7B450B96893C,
        GROUP_NAME,
        "count_rust_u0000_u0009_u000b_u001a_f1cf7b450b96893c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f1cf7b450b96893c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f1cf7b450b96893c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f1cf7b450b96893c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f1cf7b450b96893c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f1cf7b450b96893c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f1cf7b450b96893c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f1cf7b450b96893c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f1cf7b450b96893c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f1cf7b450b96893c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f1cf7b450b96893c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f1cf7b450b96893c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f1cf7b450b96893c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f1cf7b450b96893c)]
    fn reference_f1cf7b450b96893c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f1cf7b450b96893c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f204baa9da32f965(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F204BAA9DA32F965,
        GROUP_NAME,
        "count_rust_pattern_f204baa9da32f965"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f204baa9da32f965)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f204baa9da32f965)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f204baa9da32f965)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f204baa9da32f965)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f204baa9da32f965)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f204baa9da32f965)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f204baa9da32f965)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f204baa9da32f965)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f204baa9da32f965)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f204baa9da32f965)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f204baa9da32f965)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f204baa9da32f965)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f204baa9da32f965)]
    fn rust_f204baa9da32f965(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f204baa9da32f965"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f204baa9da32f965(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F204BAA9DA32F965,
        GROUP_NAME,
        "count_rust_pattern_f204baa9da32f965"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f204baa9da32f965)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f204baa9da32f965)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f204baa9da32f965)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f204baa9da32f965)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f204baa9da32f965)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f204baa9da32f965)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f204baa9da32f965)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f204baa9da32f965)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f204baa9da32f965)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f204baa9da32f965)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f204baa9da32f965)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f204baa9da32f965)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f204baa9da32f965)]
    fn reference_f204baa9da32f965(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f204baa9da32f965"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f2753afebd72a6fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F2753AFEBD72A6FB, GROUP_NAME, "count_rust_r_n_f2753afebd72a6fb")]
    #[bench::empty(args = (0usize), setup = setup_rust_f2753afebd72a6fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f2753afebd72a6fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f2753afebd72a6fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f2753afebd72a6fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f2753afebd72a6fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f2753afebd72a6fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f2753afebd72a6fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f2753afebd72a6fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f2753afebd72a6fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f2753afebd72a6fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f2753afebd72a6fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f2753afebd72a6fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f2753afebd72a6fb)]
    fn rust_f2753afebd72a6fb(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f2753afebd72a6fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f2753afebd72a6fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F2753AFEBD72A6FB,
        GROUP_NAME,
        "count_rust_r_n_f2753afebd72a6fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f2753afebd72a6fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f2753afebd72a6fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f2753afebd72a6fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f2753afebd72a6fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f2753afebd72a6fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f2753afebd72a6fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f2753afebd72a6fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f2753afebd72a6fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f2753afebd72a6fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f2753afebd72a6fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f2753afebd72a6fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f2753afebd72a6fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f2753afebd72a6fb)]
    fn reference_f2753afebd72a6fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f2753afebd72a6fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f338e0168432dd38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F338E0168432DD38,
        GROUP_NAME,
        "count_rust_pattern_f338e0168432dd38"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f338e0168432dd38)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f338e0168432dd38)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f338e0168432dd38)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f338e0168432dd38)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f338e0168432dd38)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f338e0168432dd38)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f338e0168432dd38)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f338e0168432dd38)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f338e0168432dd38)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f338e0168432dd38)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f338e0168432dd38)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f338e0168432dd38)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f338e0168432dd38)]
    fn rust_f338e0168432dd38(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f338e0168432dd38"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f338e0168432dd38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F338E0168432DD38,
        GROUP_NAME,
        "count_rust_pattern_f338e0168432dd38"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f338e0168432dd38)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f338e0168432dd38)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f338e0168432dd38)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f338e0168432dd38)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f338e0168432dd38)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f338e0168432dd38)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f338e0168432dd38)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f338e0168432dd38)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f338e0168432dd38)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f338e0168432dd38)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f338e0168432dd38)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f338e0168432dd38)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f338e0168432dd38)]
    fn reference_f338e0168432dd38(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f338e0168432dd38"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f7274b01fd1e7377(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F7274B01FD1E7377,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_f7274b01fd1e7377"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f7274b01fd1e7377)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f7274b01fd1e7377)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f7274b01fd1e7377)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f7274b01fd1e7377)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f7274b01fd1e7377)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f7274b01fd1e7377)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f7274b01fd1e7377)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f7274b01fd1e7377)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f7274b01fd1e7377)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f7274b01fd1e7377)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f7274b01fd1e7377)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f7274b01fd1e7377)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f7274b01fd1e7377)]
    fn rust_f7274b01fd1e7377(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f7274b01fd1e7377"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f7274b01fd1e7377(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F7274B01FD1E7377,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_f7274b01fd1e7377"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f7274b01fd1e7377)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f7274b01fd1e7377)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f7274b01fd1e7377)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f7274b01fd1e7377)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f7274b01fd1e7377)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f7274b01fd1e7377)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f7274b01fd1e7377)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f7274b01fd1e7377)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f7274b01fd1e7377)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f7274b01fd1e7377)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f7274b01fd1e7377)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f7274b01fd1e7377)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f7274b01fd1e7377)]
    fn reference_f7274b01fd1e7377(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f7274b01fd1e7377"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f7ef85662eae1143(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F7EF85662EAE1143,
        GROUP_NAME,
        "count_rust_pattern_f7ef85662eae1143"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f7ef85662eae1143)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f7ef85662eae1143)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f7ef85662eae1143)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f7ef85662eae1143)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f7ef85662eae1143)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f7ef85662eae1143)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f7ef85662eae1143)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f7ef85662eae1143)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f7ef85662eae1143)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f7ef85662eae1143)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f7ef85662eae1143)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f7ef85662eae1143)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f7ef85662eae1143)]
    fn rust_f7ef85662eae1143(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f7ef85662eae1143"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f7ef85662eae1143(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F7EF85662EAE1143,
        GROUP_NAME,
        "count_rust_pattern_f7ef85662eae1143"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f7ef85662eae1143)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f7ef85662eae1143)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f7ef85662eae1143)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f7ef85662eae1143)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f7ef85662eae1143)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f7ef85662eae1143)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f7ef85662eae1143)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f7ef85662eae1143)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f7ef85662eae1143)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f7ef85662eae1143)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f7ef85662eae1143)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f7ef85662eae1143)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f7ef85662eae1143)]
    fn reference_f7ef85662eae1143(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f7ef85662eae1143"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fa5725840daf8bfb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FA5725840DAF8BFB,
        GROUP_NAME,
        "count_rust_pattern_fa5725840daf8bfb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fa5725840daf8bfb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fa5725840daf8bfb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fa5725840daf8bfb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fa5725840daf8bfb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fa5725840daf8bfb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fa5725840daf8bfb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fa5725840daf8bfb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fa5725840daf8bfb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fa5725840daf8bfb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fa5725840daf8bfb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fa5725840daf8bfb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fa5725840daf8bfb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fa5725840daf8bfb)]
    fn rust_fa5725840daf8bfb(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fa5725840daf8bfb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa5725840daf8bfb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA5725840DAF8BFB,
        GROUP_NAME,
        "count_rust_pattern_fa5725840daf8bfb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa5725840daf8bfb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa5725840daf8bfb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa5725840daf8bfb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa5725840daf8bfb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa5725840daf8bfb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa5725840daf8bfb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa5725840daf8bfb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa5725840daf8bfb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa5725840daf8bfb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa5725840daf8bfb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa5725840daf8bfb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa5725840daf8bfb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa5725840daf8bfb)]
    fn reference_fa5725840daf8bfb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa5725840daf8bfb"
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
                criterion::BenchmarkId::new(RUST_CB6040C6FC1DC7BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cb6040c6fc1dc7bb(regime);
                    bencher.iter(|| rust_cb6040c6fc1dc7bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CB6040C6FC1DC7BB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cb6040c6fc1dc7bb(regime);
                    bencher.iter(|| reference_cb6040c6fc1dc7bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CCA37C661628ED7D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cca37c661628ed7d(regime);
                    bencher.iter(|| rust_cca37c661628ed7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CCA37C661628ED7D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cca37c661628ed7d(regime);
                    bencher.iter(|| reference_cca37c661628ed7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CDF054E6FFEE4D2A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cdf054e6ffee4d2a(regime);
                    bencher.iter(|| rust_cdf054e6ffee4d2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CDF054E6FFEE4D2A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cdf054e6ffee4d2a(regime);
                    bencher.iter(|| reference_cdf054e6ffee4d2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D190B65D7EAFF562.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d190b65d7eaff562(regime);
                    bencher.iter(|| rust_d190b65d7eaff562(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D190B65D7EAFF562.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d190b65d7eaff562(regime);
                    bencher.iter(|| reference_d190b65d7eaff562(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D5306518FAEC9EAE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d5306518faec9eae(regime);
                    bencher.iter(|| rust_d5306518faec9eae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D5306518FAEC9EAE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d5306518faec9eae(regime);
                    bencher.iter(|| reference_d5306518faec9eae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D53B6ED00A1F0AA9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d53b6ed00a1f0aa9(regime);
                    bencher.iter(|| rust_d53b6ed00a1f0aa9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D53B6ED00A1F0AA9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d53b6ed00a1f0aa9(regime);
                    bencher.iter(|| reference_d53b6ed00a1f0aa9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DC76A75A605A4208.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dc76a75a605a4208(regime);
                    bencher.iter(|| rust_dc76a75a605a4208(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DC76A75A605A4208.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dc76a75a605a4208(regime);
                    bencher.iter(|| reference_dc76a75a605a4208(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DE09399B21432DE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_de09399b21432de3(regime);
                    bencher.iter(|| rust_de09399b21432de3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DE09399B21432DE3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_de09399b21432de3(regime);
                    bencher.iter(|| reference_de09399b21432de3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DFFC174161108EA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dffc174161108ea5(regime);
                    bencher.iter(|| rust_dffc174161108ea5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DFFC174161108EA5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dffc174161108ea5(regime);
                    bencher.iter(|| reference_dffc174161108ea5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E384A68F0A1A2D17.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e384a68f0a1a2d17(regime);
                    bencher.iter(|| rust_e384a68f0a1a2d17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E384A68F0A1A2D17.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e384a68f0a1a2d17(regime);
                    bencher.iter(|| reference_e384a68f0a1a2d17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E41BEE0BE1708BB3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e41bee0be1708bb3(regime);
                    bencher.iter(|| rust_e41bee0be1708bb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E41BEE0BE1708BB3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e41bee0be1708bb3(regime);
                    bencher.iter(|| reference_e41bee0be1708bb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E57EF76623EB5419.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e57ef76623eb5419(regime);
                    bencher.iter(|| rust_e57ef76623eb5419(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E57EF76623EB5419.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e57ef76623eb5419(regime);
                    bencher.iter(|| reference_e57ef76623eb5419(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E6263366247A0434.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e6263366247a0434(regime);
                    bencher.iter(|| rust_e6263366247a0434(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E6263366247A0434.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e6263366247a0434(regime);
                    bencher.iter(|| reference_e6263366247a0434(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E726A01905477293.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e726a01905477293(regime);
                    bencher.iter(|| rust_e726a01905477293(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E726A01905477293.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e726a01905477293(regime);
                    bencher.iter(|| reference_e726a01905477293(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EED25C662963AD60.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eed25c662963ad60(regime);
                    bencher.iter(|| rust_eed25c662963ad60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EED25C662963AD60.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eed25c662963ad60(regime);
                    bencher.iter(|| reference_eed25c662963ad60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F1CF7B450B96893C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f1cf7b450b96893c(regime);
                    bencher.iter(|| rust_f1cf7b450b96893c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F1CF7B450B96893C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f1cf7b450b96893c(regime);
                    bencher.iter(|| reference_f1cf7b450b96893c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F204BAA9DA32F965.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f204baa9da32f965(regime);
                    bencher.iter(|| rust_f204baa9da32f965(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F204BAA9DA32F965.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f204baa9da32f965(regime);
                    bencher.iter(|| reference_f204baa9da32f965(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F2753AFEBD72A6FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f2753afebd72a6fb(regime);
                    bencher.iter(|| rust_f2753afebd72a6fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F2753AFEBD72A6FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f2753afebd72a6fb(regime);
                    bencher.iter(|| reference_f2753afebd72a6fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F338E0168432DD38.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f338e0168432dd38(regime);
                    bencher.iter(|| rust_f338e0168432dd38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F338E0168432DD38.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f338e0168432dd38(regime);
                    bencher.iter(|| reference_f338e0168432dd38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F7274B01FD1E7377.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f7274b01fd1e7377(regime);
                    bencher.iter(|| rust_f7274b01fd1e7377(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F7274B01FD1E7377.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f7274b01fd1e7377(regime);
                    bencher.iter(|| reference_f7274b01fd1e7377(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F7EF85662EAE1143.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f7ef85662eae1143(regime);
                    bencher.iter(|| rust_f7ef85662eae1143(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F7EF85662EAE1143.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f7ef85662eae1143(regime);
                    bencher.iter(|| reference_f7ef85662eae1143(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FA5725840DAF8BFB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fa5725840daf8bfb(regime);
                    bencher.iter(|| rust_fa5725840daf8bfb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA5725840DAF8BFB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa5725840daf8bfb(regime);
                    bencher.iter(|| reference_fa5725840daf8bfb(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_CB6040C6FC1DC7BB , REFERENCE_CB6040C6FC1DC7BB , RUST_CCA37C661628ED7D , REFERENCE_CCA37C661628ED7D , RUST_CDF054E6FFEE4D2A , REFERENCE_CDF054E6FFEE4D2A , RUST_D190B65D7EAFF562 , REFERENCE_D190B65D7EAFF562 , RUST_D5306518FAEC9EAE , REFERENCE_D5306518FAEC9EAE , RUST_D53B6ED00A1F0AA9 , REFERENCE_D53B6ED00A1F0AA9 , RUST_DC76A75A605A4208 , REFERENCE_DC76A75A605A4208 , RUST_DE09399B21432DE3 , REFERENCE_DE09399B21432DE3 , RUST_DFFC174161108EA5 , REFERENCE_DFFC174161108EA5 , RUST_E384A68F0A1A2D17 , REFERENCE_E384A68F0A1A2D17 , RUST_E41BEE0BE1708BB3 , REFERENCE_E41BEE0BE1708BB3 , RUST_E57EF76623EB5419 , REFERENCE_E57EF76623EB5419 , RUST_E6263366247A0434 , REFERENCE_E6263366247A0434 , RUST_E726A01905477293 , REFERENCE_E726A01905477293 , RUST_EED25C662963AD60 , REFERENCE_EED25C662963AD60 , RUST_F1CF7B450B96893C , REFERENCE_F1CF7B450B96893C , RUST_F204BAA9DA32F965 , REFERENCE_F204BAA9DA32F965 , RUST_F2753AFEBD72A6FB , REFERENCE_F2753AFEBD72A6FB , RUST_F338E0168432DD38 , REFERENCE_F338E0168432DD38 , RUST_F7274B01FD1E7377 , REFERENCE_F7274B01FD1E7377 , RUST_F7EF85662EAE1143 , REFERENCE_F7EF85662EAE1143 , RUST_FA5725840DAF8BFB , REFERENCE_FA5725840DAF8BFB] , } , } ,);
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
