//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_class_unicode_anchored_000";
regexity::regex!(Native0, "([^ ])\\.$", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "([^ ])\\.$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "$.", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "$.", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^([├└]─)", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^([├└]─)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^([^a-z$_])", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^([^a-z$_])", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^[^\\/@]", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^[^\\/@]", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^[\\u2010-\\u2015\\u2212\\uFE58\\uFE63\\uFF0D]",
    dialect = JavaScript
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^[\\u2010-\\u2015\\u2212\\uFE58\\uFE63\\uFF0D]",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^[\\p{Space_Separator}\\t\\n\\f\\r]",
    dialect = JavaScript
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^[\\p{Space_Separator}\\t\\n\\f\\r]", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^[^\\r\\n\\t :,]", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^[^\\r\\n\\t :,]", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^[^\\/]", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^[^\\/]", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^[^']", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^[^']", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^[^.]", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^[^.]", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^[^/]", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^[^/]", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^[^0-9]", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^[^0-9]", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^\\d", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^\\d", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^\\w", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^\\w", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^\\s", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^\\s", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^[^$\"]", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^[^$\"]", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^\\s$", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^\\s$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^\\p{M}$", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^\\p{M}$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^[\\s,;}]$", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^[\\s,;}]$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^[^\\n\\r\"'0-7\\\\bfnrt-vx\\u2028\\u2029]$",
    dialect = JavaScript
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "^[^\\n\\r\"'0-7\\\\bfnrt-vx\\u2028\\u2029]$",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^[\\w@][^:]", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^[\\w@][^:]", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^WebGL (\\d)", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^WebGL (\\d)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^OpenGL ES (\\d)", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^OpenGL ES (\\d)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^:\\s", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^:\\s", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^~[^/\\\\]", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^~[^/\\\\]", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^export\\s", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^export\\s", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^import\\s", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^import\\s", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^0\\d", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^0\\d", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^\\/[^/]", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^\\/[^/]", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^<!--\\[if\\s", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^<!--\\[if\\s", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^\\/[\\w.@-]", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^\\/[\\w.@-]", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2458usize,
        id: "a23d42dfde5ab2d2",
        pattern: "([^ ])\\.$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/cli-engine/formatters/stylish.js",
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
        index: 339usize,
        id: "07b81a07b48358c7",
        pattern: "$.",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/src/utils/options/options.ts",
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
        index: 9877usize,
        id: "f19217941702c162",
        pattern: "^([├└]─)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-core/sources/treeUtils.ts",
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
        index: 9818usize,
        id: "8f4081b325fdb24d",
        pattern: "^([^a-z$_])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/Template.js",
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
        index: 11377usize,
        id: "063b95ea4e2c1e3a",
        pattern: "^[^\\/@]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-parsers/sources/grammars/resolution.js",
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
        index: 11283usize,
        id: "41f1ce4a0d504f56",
        pattern: "^[\\u2010-\\u2015\\u2212\\uFE58\\uFE63\\uFF0D]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/cli/entry.js",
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
        index: 11264usize,
        id: "6c839442f1685c73",
        pattern: "^[\\p{Space_Separator}\\t\\n\\f\\r]",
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
        index: 11390usize,
        id: "8554798cba6b05fd",
        pattern: "^[^\\r\\n\\t :,]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-parsers/sources/grammars/syml.js",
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
        index: 11379usize,
        id: "a3e60ed7ee863f04",
        pattern: "^[^\\/]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-parsers/sources/grammars/resolution.js",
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
        index: 11332usize,
        id: "ad1ae20406c89ff8",
        pattern: "^[^']",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-parsers/sources/grammars/shell.js",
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
        index: 11343usize,
        id: "ad32a60406dccbe5",
        pattern: "^[^.]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/NormalModuleFactory.js",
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
        index: 11353usize,
        id: "ad36a20406e0adf0",
        pattern: "^[^/]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/vite-plugin-markdown/index.ts",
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
        index: 11359usize,
        id: "ba93027b99e85a75",
        pattern: "^[^0-9]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/puppeteer/puppeteer/blob/18d58ff50af8075115c1c15916c97c16fac45796/packages/puppeteer-core/tools/ensure-correct-devtools-protocol-package.mts",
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
        index: 11957usize,
        id: "c375681a1308fc39",
        pattern: "^\\d",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-mock/src/index.ts",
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
        index: 12294usize,
        id: "c375751a13091250",
        pattern: "^\\w",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-warning-comments.js",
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
        index: 12016usize,
        id: "c375791a1309191c",
        pattern: "^\\s",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-handlebars/printer-glimmer.js",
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
        index: 11329usize,
        id: "d4cafad77970a1a5",
        pattern: "^[^$\"]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-parsers/sources/grammars/shell.js",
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
        index: 12017usize,
        id: "29b5ff4e5875da28",
        pattern: "^\\s$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/utilities/whitespace-utilities.js",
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
        index: 12013usize,
        id: "445a9142206c9f44",
        pattern: "^\\p{M}$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/utils/unicode/is-combining-character.js",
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
        index: 11269usize,
        id: "663de9eee119b1e0",
        pattern: "^[\\s,;}]$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/css.js",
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
        index: 11385usize,
        id: "8901a431ed30032e",
        pattern: "^[^\\n\\r\"'0-7\\\\bfnrt-vx\\u2028\\u2029]$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/utilities/public.js",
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
        index: 11297usize,
        id: "7beadf570f9e7854",
        pattern: "^[\\w@][^:]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/optimizer/rolldownDepPlugin.ts",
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
        index: 10898usize,
        id: "353bb5f9caf290e5",
        pattern: "^WebGL (\\d)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/renderers/webgl/WebGLState.js",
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
        index: 10810usize,
        id: "43f7f84470585aa1",
        pattern: "^OpenGL ES (\\d)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/renderers/webgl/WebGLState.js",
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
        index: 10546usize,
        id: "0146b44db0030d5c",
        pattern: "^:\\s",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-upgrade/src/codemods/template/is-safe-migration.ts",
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
        index: 12972usize,
        id: "66321e41b9a45914",
        pattern: "^~[^/\\\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/parcel-bundler/parcel/blob/59484858a1a0bcbb71f74088956bb437a2db6505/packages/transformers/sass/src/modern.js",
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
        index: 12505usize,
        id: "6941de24b701e486",
        pattern: "^export\\s",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-markdown/parse/mdx.js",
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
        index: 12678usize,
        id: "7e33be0a5f6f850d",
        pattern: "^import\\s",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-markdown/parse/mdx.js",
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
        index: 10501usize,
        id: "aaa8154d7ef36a8b",
        pattern: "^0\\d",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-octal.js",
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
        index: 11824usize,
        id: "c5d1438dac141859",
        pattern: "^\\/[^/]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/utils.ts",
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
        index: 10554usize,
        id: "ddcd3e6a1501273f",
        pattern: "^<!--\\[if\\s",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/html/htmlMinify.js",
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
        index: 11823usize,
        id: "f619a0e7aaf96124",
        pattern: "^\\/[\\w.@-]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/internal-helpers/src/path.ts",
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
    fn setup_rust_a23d42dfde5ab2d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A23D42DFDE5AB2D2,
        GROUP_NAME,
        "count_rust_pattern_a23d42dfde5ab2d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a23d42dfde5ab2d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a23d42dfde5ab2d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a23d42dfde5ab2d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a23d42dfde5ab2d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a23d42dfde5ab2d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a23d42dfde5ab2d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a23d42dfde5ab2d2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a23d42dfde5ab2d2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a23d42dfde5ab2d2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a23d42dfde5ab2d2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a23d42dfde5ab2d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a23d42dfde5ab2d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a23d42dfde5ab2d2)]
    fn rust_a23d42dfde5ab2d2(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a23d42dfde5ab2d2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a23d42dfde5ab2d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A23D42DFDE5AB2D2,
        GROUP_NAME,
        "count_rust_pattern_a23d42dfde5ab2d2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a23d42dfde5ab2d2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a23d42dfde5ab2d2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a23d42dfde5ab2d2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a23d42dfde5ab2d2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a23d42dfde5ab2d2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a23d42dfde5ab2d2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a23d42dfde5ab2d2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a23d42dfde5ab2d2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a23d42dfde5ab2d2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a23d42dfde5ab2d2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a23d42dfde5ab2d2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a23d42dfde5ab2d2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a23d42dfde5ab2d2)]
    fn reference_a23d42dfde5ab2d2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a23d42dfde5ab2d2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_07b81a07b48358c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_07B81A07B48358C7,
        GROUP_NAME,
        "count_rust_pattern_07b81a07b48358c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_07b81a07b48358c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_07b81a07b48358c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_07b81a07b48358c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_07b81a07b48358c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_07b81a07b48358c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_07b81a07b48358c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_07b81a07b48358c7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_07b81a07b48358c7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_07b81a07b48358c7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_07b81a07b48358c7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_07b81a07b48358c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_07b81a07b48358c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_07b81a07b48358c7)]
    fn rust_07b81a07b48358c7(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_07b81a07b48358c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_07b81a07b48358c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_07B81A07B48358C7,
        GROUP_NAME,
        "count_rust_pattern_07b81a07b48358c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_07b81a07b48358c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_07b81a07b48358c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_07b81a07b48358c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_07b81a07b48358c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_07b81a07b48358c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_07b81a07b48358c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_07b81a07b48358c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_07b81a07b48358c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_07b81a07b48358c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_07b81a07b48358c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_07b81a07b48358c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_07b81a07b48358c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_07b81a07b48358c7)]
    fn reference_07b81a07b48358c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_07b81a07b48358c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f19217941702c162(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F19217941702C162,
        GROUP_NAME,
        "count_rust_pattern_f19217941702c162"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f19217941702c162)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f19217941702c162)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f19217941702c162)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f19217941702c162)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f19217941702c162)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f19217941702c162)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f19217941702c162)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f19217941702c162)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f19217941702c162)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f19217941702c162)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f19217941702c162)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f19217941702c162)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f19217941702c162)]
    fn rust_f19217941702c162(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f19217941702c162"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f19217941702c162(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F19217941702C162,
        GROUP_NAME,
        "count_rust_pattern_f19217941702c162"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f19217941702c162)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f19217941702c162)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f19217941702c162)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f19217941702c162)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f19217941702c162)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f19217941702c162)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f19217941702c162)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f19217941702c162)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f19217941702c162)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f19217941702c162)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f19217941702c162)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f19217941702c162)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f19217941702c162)]
    fn reference_f19217941702c162(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f19217941702c162"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8f4081b325fdb24d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8F4081B325FDB24D, GROUP_NAME, "count_rust_a_z_8f4081b325fdb24d")]
    #[bench::empty(args = (0usize), setup = setup_rust_8f4081b325fdb24d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8f4081b325fdb24d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8f4081b325fdb24d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8f4081b325fdb24d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8f4081b325fdb24d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8f4081b325fdb24d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8f4081b325fdb24d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8f4081b325fdb24d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8f4081b325fdb24d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8f4081b325fdb24d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8f4081b325fdb24d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8f4081b325fdb24d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8f4081b325fdb24d)]
    fn rust_8f4081b325fdb24d(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8f4081b325fdb24d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8f4081b325fdb24d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8F4081B325FDB24D,
        GROUP_NAME,
        "count_rust_a_z_8f4081b325fdb24d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8f4081b325fdb24d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8f4081b325fdb24d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8f4081b325fdb24d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8f4081b325fdb24d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8f4081b325fdb24d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8f4081b325fdb24d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8f4081b325fdb24d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8f4081b325fdb24d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8f4081b325fdb24d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8f4081b325fdb24d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8f4081b325fdb24d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8f4081b325fdb24d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8f4081b325fdb24d)]
    fn reference_8f4081b325fdb24d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8f4081b325fdb24d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_063b95ea4e2c1e3a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_063B95EA4E2C1E3A,
        GROUP_NAME,
        "count_rust_pattern_063b95ea4e2c1e3a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_063b95ea4e2c1e3a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_063b95ea4e2c1e3a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_063b95ea4e2c1e3a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_063b95ea4e2c1e3a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_063b95ea4e2c1e3a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_063b95ea4e2c1e3a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_063b95ea4e2c1e3a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_063b95ea4e2c1e3a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_063b95ea4e2c1e3a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_063b95ea4e2c1e3a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_063b95ea4e2c1e3a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_063b95ea4e2c1e3a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_063b95ea4e2c1e3a)]
    fn rust_063b95ea4e2c1e3a(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_063b95ea4e2c1e3a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_063b95ea4e2c1e3a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_063B95EA4E2C1E3A,
        GROUP_NAME,
        "count_rust_pattern_063b95ea4e2c1e3a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_063b95ea4e2c1e3a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_063b95ea4e2c1e3a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_063b95ea4e2c1e3a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_063b95ea4e2c1e3a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_063b95ea4e2c1e3a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_063b95ea4e2c1e3a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_063b95ea4e2c1e3a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_063b95ea4e2c1e3a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_063b95ea4e2c1e3a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_063b95ea4e2c1e3a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_063b95ea4e2c1e3a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_063b95ea4e2c1e3a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_063b95ea4e2c1e3a)]
    fn reference_063b95ea4e2c1e3a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_063b95ea4e2c1e3a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_41f1ce4a0d504f56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_41F1CE4A0D504F56,
        GROUP_NAME,
        "count_rust_u2010_u2015_u2212_ufe58_41f1ce4a0d504f56"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_41f1ce4a0d504f56)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_41f1ce4a0d504f56)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_41f1ce4a0d504f56)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_41f1ce4a0d504f56)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_41f1ce4a0d504f56)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_41f1ce4a0d504f56)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_41f1ce4a0d504f56)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_41f1ce4a0d504f56)]
    #[bench::space_run(args = (8usize), setup = setup_rust_41f1ce4a0d504f56)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_41f1ce4a0d504f56)]
    #[bench::alternating(args = (10usize), setup = setup_rust_41f1ce4a0d504f56)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_41f1ce4a0d504f56)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_41f1ce4a0d504f56)]
    fn rust_41f1ce4a0d504f56(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_41f1ce4a0d504f56"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_41f1ce4a0d504f56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_41F1CE4A0D504F56,
        GROUP_NAME,
        "count_rust_u2010_u2015_u2212_ufe58_41f1ce4a0d504f56"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_41f1ce4a0d504f56)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_41f1ce4a0d504f56)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_41f1ce4a0d504f56)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_41f1ce4a0d504f56)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_41f1ce4a0d504f56)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_41f1ce4a0d504f56)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_41f1ce4a0d504f56)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_41f1ce4a0d504f56)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_41f1ce4a0d504f56)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_41f1ce4a0d504f56)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_41f1ce4a0d504f56)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_41f1ce4a0d504f56)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_41f1ce4a0d504f56)]
    fn reference_41f1ce4a0d504f56(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_41f1ce4a0d504f56"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6c839442f1685c73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6C839442F1685C73,
        GROUP_NAME,
        "count_rust_p_space_separator_t_6c839442f1685c73"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6c839442f1685c73)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6c839442f1685c73)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6c839442f1685c73)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6c839442f1685c73)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6c839442f1685c73)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6c839442f1685c73)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6c839442f1685c73)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6c839442f1685c73)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6c839442f1685c73)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6c839442f1685c73)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6c839442f1685c73)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6c839442f1685c73)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6c839442f1685c73)]
    fn rust_6c839442f1685c73(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6c839442f1685c73"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c839442f1685c73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C839442F1685C73,
        GROUP_NAME,
        "count_rust_p_space_separator_t_6c839442f1685c73"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c839442f1685c73)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c839442f1685c73)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c839442f1685c73)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c839442f1685c73)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c839442f1685c73)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c839442f1685c73)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c839442f1685c73)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c839442f1685c73)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c839442f1685c73)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c839442f1685c73)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c839442f1685c73)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c839442f1685c73)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c839442f1685c73)]
    fn reference_6c839442f1685c73(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c839442f1685c73"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8554798cba6b05fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8554798CBA6B05FD, GROUP_NAME, "count_rust_r_n_t_8554798cba6b05fd")]
    #[bench::empty(args = (0usize), setup = setup_rust_8554798cba6b05fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8554798cba6b05fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8554798cba6b05fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8554798cba6b05fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8554798cba6b05fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8554798cba6b05fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8554798cba6b05fd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8554798cba6b05fd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8554798cba6b05fd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8554798cba6b05fd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8554798cba6b05fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8554798cba6b05fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8554798cba6b05fd)]
    fn rust_8554798cba6b05fd(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8554798cba6b05fd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8554798cba6b05fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8554798CBA6B05FD,
        GROUP_NAME,
        "count_rust_r_n_t_8554798cba6b05fd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8554798cba6b05fd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8554798cba6b05fd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8554798cba6b05fd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8554798cba6b05fd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8554798cba6b05fd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8554798cba6b05fd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8554798cba6b05fd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8554798cba6b05fd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8554798cba6b05fd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8554798cba6b05fd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8554798cba6b05fd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8554798cba6b05fd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8554798cba6b05fd)]
    fn reference_8554798cba6b05fd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8554798cba6b05fd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a3e60ed7ee863f04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A3E60ED7EE863F04,
        GROUP_NAME,
        "count_rust_pattern_a3e60ed7ee863f04"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a3e60ed7ee863f04)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a3e60ed7ee863f04)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a3e60ed7ee863f04)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a3e60ed7ee863f04)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a3e60ed7ee863f04)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a3e60ed7ee863f04)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a3e60ed7ee863f04)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a3e60ed7ee863f04)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a3e60ed7ee863f04)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a3e60ed7ee863f04)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a3e60ed7ee863f04)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a3e60ed7ee863f04)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a3e60ed7ee863f04)]
    fn rust_a3e60ed7ee863f04(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a3e60ed7ee863f04"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a3e60ed7ee863f04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A3E60ED7EE863F04,
        GROUP_NAME,
        "count_rust_pattern_a3e60ed7ee863f04"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a3e60ed7ee863f04)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a3e60ed7ee863f04)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a3e60ed7ee863f04)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a3e60ed7ee863f04)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a3e60ed7ee863f04)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a3e60ed7ee863f04)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a3e60ed7ee863f04)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a3e60ed7ee863f04)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a3e60ed7ee863f04)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a3e60ed7ee863f04)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a3e60ed7ee863f04)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a3e60ed7ee863f04)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a3e60ed7ee863f04)]
    fn reference_a3e60ed7ee863f04(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a3e60ed7ee863f04"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ad1ae20406c89ff8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AD1AE20406C89FF8,
        GROUP_NAME,
        "count_rust_pattern_ad1ae20406c89ff8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ad1ae20406c89ff8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ad1ae20406c89ff8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ad1ae20406c89ff8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ad1ae20406c89ff8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ad1ae20406c89ff8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ad1ae20406c89ff8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ad1ae20406c89ff8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ad1ae20406c89ff8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ad1ae20406c89ff8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ad1ae20406c89ff8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ad1ae20406c89ff8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ad1ae20406c89ff8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ad1ae20406c89ff8)]
    fn rust_ad1ae20406c89ff8(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ad1ae20406c89ff8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad1ae20406c89ff8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD1AE20406C89FF8,
        GROUP_NAME,
        "count_rust_pattern_ad1ae20406c89ff8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad1ae20406c89ff8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad1ae20406c89ff8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad1ae20406c89ff8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad1ae20406c89ff8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad1ae20406c89ff8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad1ae20406c89ff8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad1ae20406c89ff8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad1ae20406c89ff8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad1ae20406c89ff8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad1ae20406c89ff8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad1ae20406c89ff8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad1ae20406c89ff8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad1ae20406c89ff8)]
    fn reference_ad1ae20406c89ff8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad1ae20406c89ff8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ad32a60406dccbe5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AD32A60406DCCBE5,
        GROUP_NAME,
        "count_rust_pattern_ad32a60406dccbe5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ad32a60406dccbe5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ad32a60406dccbe5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ad32a60406dccbe5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ad32a60406dccbe5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ad32a60406dccbe5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ad32a60406dccbe5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ad32a60406dccbe5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ad32a60406dccbe5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ad32a60406dccbe5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ad32a60406dccbe5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ad32a60406dccbe5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ad32a60406dccbe5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ad32a60406dccbe5)]
    fn rust_ad32a60406dccbe5(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ad32a60406dccbe5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad32a60406dccbe5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD32A60406DCCBE5,
        GROUP_NAME,
        "count_rust_pattern_ad32a60406dccbe5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad32a60406dccbe5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad32a60406dccbe5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad32a60406dccbe5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad32a60406dccbe5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad32a60406dccbe5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad32a60406dccbe5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad32a60406dccbe5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad32a60406dccbe5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad32a60406dccbe5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad32a60406dccbe5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad32a60406dccbe5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad32a60406dccbe5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad32a60406dccbe5)]
    fn reference_ad32a60406dccbe5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad32a60406dccbe5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ad36a20406e0adf0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AD36A20406E0ADF0,
        GROUP_NAME,
        "count_rust_pattern_ad36a20406e0adf0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ad36a20406e0adf0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ad36a20406e0adf0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ad36a20406e0adf0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ad36a20406e0adf0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ad36a20406e0adf0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ad36a20406e0adf0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ad36a20406e0adf0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ad36a20406e0adf0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ad36a20406e0adf0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ad36a20406e0adf0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ad36a20406e0adf0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ad36a20406e0adf0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ad36a20406e0adf0)]
    fn rust_ad36a20406e0adf0(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ad36a20406e0adf0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad36a20406e0adf0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD36A20406E0ADF0,
        GROUP_NAME,
        "count_rust_pattern_ad36a20406e0adf0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad36a20406e0adf0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad36a20406e0adf0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad36a20406e0adf0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad36a20406e0adf0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad36a20406e0adf0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad36a20406e0adf0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad36a20406e0adf0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad36a20406e0adf0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad36a20406e0adf0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad36a20406e0adf0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad36a20406e0adf0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad36a20406e0adf0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad36a20406e0adf0)]
    fn reference_ad36a20406e0adf0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad36a20406e0adf0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ba93027b99e85a75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BA93027B99E85A75, GROUP_NAME, "count_rust_0_9_ba93027b99e85a75")]
    #[bench::empty(args = (0usize), setup = setup_rust_ba93027b99e85a75)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ba93027b99e85a75)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ba93027b99e85a75)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ba93027b99e85a75)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ba93027b99e85a75)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ba93027b99e85a75)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ba93027b99e85a75)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ba93027b99e85a75)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ba93027b99e85a75)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ba93027b99e85a75)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ba93027b99e85a75)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ba93027b99e85a75)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ba93027b99e85a75)]
    fn rust_ba93027b99e85a75(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ba93027b99e85a75"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ba93027b99e85a75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BA93027B99E85A75,
        GROUP_NAME,
        "count_rust_0_9_ba93027b99e85a75"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ba93027b99e85a75)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ba93027b99e85a75)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ba93027b99e85a75)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ba93027b99e85a75)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ba93027b99e85a75)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ba93027b99e85a75)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ba93027b99e85a75)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ba93027b99e85a75)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ba93027b99e85a75)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ba93027b99e85a75)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ba93027b99e85a75)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ba93027b99e85a75)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ba93027b99e85a75)]
    fn reference_ba93027b99e85a75(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ba93027b99e85a75"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c375681a1308fc39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C375681A1308FC39,
        GROUP_NAME,
        "count_javascript_d_c375681a1308fc39"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c375681a1308fc39)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c375681a1308fc39)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c375681a1308fc39)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c375681a1308fc39)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c375681a1308fc39)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c375681a1308fc39)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c375681a1308fc39)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c375681a1308fc39)]
    #[bench::space_run(args = (8usize), setup = setup_native_c375681a1308fc39)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c375681a1308fc39)]
    #[bench::alternating(args = (10usize), setup = setup_native_c375681a1308fc39)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c375681a1308fc39)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c375681a1308fc39)]
    fn native_c375681a1308fc39(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c375681a1308fc39"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c375681a1308fc39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C375681A1308FC39, GROUP_NAME, "count_rust_d_c375681a1308fc39")]
    #[bench::empty(args = (0usize), setup = setup_rust_c375681a1308fc39)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c375681a1308fc39)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c375681a1308fc39)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c375681a1308fc39)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c375681a1308fc39)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c375681a1308fc39)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c375681a1308fc39)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c375681a1308fc39)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c375681a1308fc39)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c375681a1308fc39)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c375681a1308fc39)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c375681a1308fc39)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c375681a1308fc39)]
    fn rust_c375681a1308fc39(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c375681a1308fc39"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c375681a1308fc39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C375681A1308FC39,
        GROUP_NAME,
        "count_rust_d_c375681a1308fc39"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c375681a1308fc39)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c375681a1308fc39)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c375681a1308fc39)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c375681a1308fc39)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c375681a1308fc39)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c375681a1308fc39)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c375681a1308fc39)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c375681a1308fc39)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c375681a1308fc39)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c375681a1308fc39)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c375681a1308fc39)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c375681a1308fc39)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c375681a1308fc39)]
    fn reference_c375681a1308fc39(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c375681a1308fc39"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c375751a13091250(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C375751A13091250,
        GROUP_NAME,
        "count_javascript_w_c375751a13091250"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c375751a13091250)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c375751a13091250)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c375751a13091250)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c375751a13091250)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c375751a13091250)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c375751a13091250)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c375751a13091250)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c375751a13091250)]
    #[bench::space_run(args = (8usize), setup = setup_native_c375751a13091250)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c375751a13091250)]
    #[bench::alternating(args = (10usize), setup = setup_native_c375751a13091250)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c375751a13091250)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c375751a13091250)]
    fn native_c375751a13091250(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c375751a13091250"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c375751a13091250(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C375751A13091250, GROUP_NAME, "count_rust_w_c375751a13091250")]
    #[bench::empty(args = (0usize), setup = setup_rust_c375751a13091250)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c375751a13091250)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c375751a13091250)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c375751a13091250)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c375751a13091250)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c375751a13091250)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c375751a13091250)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c375751a13091250)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c375751a13091250)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c375751a13091250)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c375751a13091250)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c375751a13091250)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c375751a13091250)]
    fn rust_c375751a13091250(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c375751a13091250"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c375751a13091250(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C375751A13091250,
        GROUP_NAME,
        "count_rust_w_c375751a13091250"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c375751a13091250)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c375751a13091250)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c375751a13091250)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c375751a13091250)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c375751a13091250)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c375751a13091250)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c375751a13091250)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c375751a13091250)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c375751a13091250)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c375751a13091250)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c375751a13091250)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c375751a13091250)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c375751a13091250)]
    fn reference_c375751a13091250(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c375751a13091250"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c375791a1309191c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C375791A1309191C,
        GROUP_NAME,
        "count_javascript_s_c375791a1309191c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c375791a1309191c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c375791a1309191c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c375791a1309191c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c375791a1309191c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c375791a1309191c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c375791a1309191c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c375791a1309191c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c375791a1309191c)]
    #[bench::space_run(args = (8usize), setup = setup_native_c375791a1309191c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c375791a1309191c)]
    #[bench::alternating(args = (10usize), setup = setup_native_c375791a1309191c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c375791a1309191c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c375791a1309191c)]
    fn native_c375791a1309191c(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c375791a1309191c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c375791a1309191c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C375791A1309191C, GROUP_NAME, "count_rust_s_c375791a1309191c")]
    #[bench::empty(args = (0usize), setup = setup_rust_c375791a1309191c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c375791a1309191c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c375791a1309191c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c375791a1309191c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c375791a1309191c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c375791a1309191c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c375791a1309191c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c375791a1309191c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c375791a1309191c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c375791a1309191c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c375791a1309191c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c375791a1309191c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c375791a1309191c)]
    fn rust_c375791a1309191c(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c375791a1309191c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c375791a1309191c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C375791A1309191C,
        GROUP_NAME,
        "count_rust_s_c375791a1309191c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c375791a1309191c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c375791a1309191c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c375791a1309191c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c375791a1309191c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c375791a1309191c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c375791a1309191c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c375791a1309191c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c375791a1309191c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c375791a1309191c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c375791a1309191c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c375791a1309191c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c375791a1309191c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c375791a1309191c)]
    fn reference_c375791a1309191c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c375791a1309191c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d4cafad77970a1a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D4CAFAD77970A1A5,
        GROUP_NAME,
        "count_rust_pattern_d4cafad77970a1a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d4cafad77970a1a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d4cafad77970a1a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d4cafad77970a1a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d4cafad77970a1a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d4cafad77970a1a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d4cafad77970a1a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d4cafad77970a1a5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d4cafad77970a1a5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d4cafad77970a1a5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d4cafad77970a1a5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d4cafad77970a1a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d4cafad77970a1a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d4cafad77970a1a5)]
    fn rust_d4cafad77970a1a5(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d4cafad77970a1a5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d4cafad77970a1a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D4CAFAD77970A1A5,
        GROUP_NAME,
        "count_rust_pattern_d4cafad77970a1a5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d4cafad77970a1a5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d4cafad77970a1a5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d4cafad77970a1a5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d4cafad77970a1a5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d4cafad77970a1a5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d4cafad77970a1a5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d4cafad77970a1a5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d4cafad77970a1a5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d4cafad77970a1a5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d4cafad77970a1a5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d4cafad77970a1a5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d4cafad77970a1a5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d4cafad77970a1a5)]
    fn reference_d4cafad77970a1a5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d4cafad77970a1a5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_29b5ff4e5875da28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_29B5FF4E5875DA28,
        GROUP_NAME,
        "count_javascript_s_29b5ff4e5875da28"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_29b5ff4e5875da28)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_29b5ff4e5875da28)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_29b5ff4e5875da28)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_29b5ff4e5875da28)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_29b5ff4e5875da28)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_29b5ff4e5875da28)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_29b5ff4e5875da28)]
    #[bench::zero_run(args = (7usize), setup = setup_native_29b5ff4e5875da28)]
    #[bench::space_run(args = (8usize), setup = setup_native_29b5ff4e5875da28)]
    #[bench::newline_run(args = (9usize), setup = setup_native_29b5ff4e5875da28)]
    #[bench::alternating(args = (10usize), setup = setup_native_29b5ff4e5875da28)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_29b5ff4e5875da28)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_29b5ff4e5875da28)]
    fn native_29b5ff4e5875da28(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_29b5ff4e5875da28"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_29b5ff4e5875da28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_29B5FF4E5875DA28, GROUP_NAME, "count_rust_s_29b5ff4e5875da28")]
    #[bench::empty(args = (0usize), setup = setup_rust_29b5ff4e5875da28)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_29b5ff4e5875da28)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_29b5ff4e5875da28)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_29b5ff4e5875da28)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_29b5ff4e5875da28)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_29b5ff4e5875da28)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_29b5ff4e5875da28)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_29b5ff4e5875da28)]
    #[bench::space_run(args = (8usize), setup = setup_rust_29b5ff4e5875da28)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_29b5ff4e5875da28)]
    #[bench::alternating(args = (10usize), setup = setup_rust_29b5ff4e5875da28)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_29b5ff4e5875da28)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_29b5ff4e5875da28)]
    fn rust_29b5ff4e5875da28(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_29b5ff4e5875da28"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_29b5ff4e5875da28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_29B5FF4E5875DA28,
        GROUP_NAME,
        "count_rust_s_29b5ff4e5875da28"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_29b5ff4e5875da28)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_29b5ff4e5875da28)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_29b5ff4e5875da28)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_29b5ff4e5875da28)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_29b5ff4e5875da28)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_29b5ff4e5875da28)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_29b5ff4e5875da28)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_29b5ff4e5875da28)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_29b5ff4e5875da28)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_29b5ff4e5875da28)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_29b5ff4e5875da28)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_29b5ff4e5875da28)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_29b5ff4e5875da28)]
    fn reference_29b5ff4e5875da28(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_29b5ff4e5875da28"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_445a9142206c9f44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_445A9142206C9F44, GROUP_NAME, "count_rust_p_m_445a9142206c9f44")]
    #[bench::empty(args = (0usize), setup = setup_rust_445a9142206c9f44)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_445a9142206c9f44)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_445a9142206c9f44)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_445a9142206c9f44)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_445a9142206c9f44)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_445a9142206c9f44)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_445a9142206c9f44)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_445a9142206c9f44)]
    #[bench::space_run(args = (8usize), setup = setup_rust_445a9142206c9f44)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_445a9142206c9f44)]
    #[bench::alternating(args = (10usize), setup = setup_rust_445a9142206c9f44)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_445a9142206c9f44)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_445a9142206c9f44)]
    fn rust_445a9142206c9f44(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_445a9142206c9f44"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_445a9142206c9f44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_445A9142206C9F44,
        GROUP_NAME,
        "count_rust_p_m_445a9142206c9f44"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_445a9142206c9f44)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_445a9142206c9f44)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_445a9142206c9f44)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_445a9142206c9f44)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_445a9142206c9f44)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_445a9142206c9f44)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_445a9142206c9f44)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_445a9142206c9f44)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_445a9142206c9f44)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_445a9142206c9f44)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_445a9142206c9f44)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_445a9142206c9f44)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_445a9142206c9f44)]
    fn reference_445a9142206c9f44(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_445a9142206c9f44"
        );
        std::hint::black_box(result)
    }
    fn setup_native_663de9eee119b1e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_663DE9EEE119B1E0,
        GROUP_NAME,
        "count_javascript_s_663de9eee119b1e0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_663de9eee119b1e0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_663de9eee119b1e0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_663de9eee119b1e0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_663de9eee119b1e0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_663de9eee119b1e0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_663de9eee119b1e0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_663de9eee119b1e0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_663de9eee119b1e0)]
    #[bench::space_run(args = (8usize), setup = setup_native_663de9eee119b1e0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_663de9eee119b1e0)]
    #[bench::alternating(args = (10usize), setup = setup_native_663de9eee119b1e0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_663de9eee119b1e0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_663de9eee119b1e0)]
    fn native_663de9eee119b1e0(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_663de9eee119b1e0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_663de9eee119b1e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_663DE9EEE119B1E0, GROUP_NAME, "count_rust_s_663de9eee119b1e0")]
    #[bench::empty(args = (0usize), setup = setup_rust_663de9eee119b1e0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_663de9eee119b1e0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_663de9eee119b1e0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_663de9eee119b1e0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_663de9eee119b1e0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_663de9eee119b1e0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_663de9eee119b1e0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_663de9eee119b1e0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_663de9eee119b1e0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_663de9eee119b1e0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_663de9eee119b1e0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_663de9eee119b1e0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_663de9eee119b1e0)]
    fn rust_663de9eee119b1e0(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_663de9eee119b1e0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_663de9eee119b1e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_663DE9EEE119B1E0,
        GROUP_NAME,
        "count_rust_s_663de9eee119b1e0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_663de9eee119b1e0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_663de9eee119b1e0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_663de9eee119b1e0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_663de9eee119b1e0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_663de9eee119b1e0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_663de9eee119b1e0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_663de9eee119b1e0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_663de9eee119b1e0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_663de9eee119b1e0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_663de9eee119b1e0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_663de9eee119b1e0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_663de9eee119b1e0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_663de9eee119b1e0)]
    fn reference_663de9eee119b1e0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_663de9eee119b1e0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8901a431ed30032e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8901A431ED30032E,
        GROUP_NAME,
        "count_rust_n_r_0_7_8901a431ed30032e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8901a431ed30032e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8901a431ed30032e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8901a431ed30032e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8901a431ed30032e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8901a431ed30032e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8901a431ed30032e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8901a431ed30032e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8901a431ed30032e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8901a431ed30032e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8901a431ed30032e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8901a431ed30032e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8901a431ed30032e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8901a431ed30032e)]
    fn rust_8901a431ed30032e(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8901a431ed30032e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8901a431ed30032e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8901A431ED30032E,
        GROUP_NAME,
        "count_rust_n_r_0_7_8901a431ed30032e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8901a431ed30032e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8901a431ed30032e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8901a431ed30032e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8901a431ed30032e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8901a431ed30032e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8901a431ed30032e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8901a431ed30032e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8901a431ed30032e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8901a431ed30032e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8901a431ed30032e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8901a431ed30032e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8901a431ed30032e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8901a431ed30032e)]
    fn reference_8901a431ed30032e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8901a431ed30032e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7beadf570f9e7854(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7BEADF570F9E7854,
        GROUP_NAME,
        "count_javascript_w_7beadf570f9e7854"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7beadf570f9e7854)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7beadf570f9e7854)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7beadf570f9e7854)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7beadf570f9e7854)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7beadf570f9e7854)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7beadf570f9e7854)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7beadf570f9e7854)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7beadf570f9e7854)]
    #[bench::space_run(args = (8usize), setup = setup_native_7beadf570f9e7854)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7beadf570f9e7854)]
    #[bench::alternating(args = (10usize), setup = setup_native_7beadf570f9e7854)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7beadf570f9e7854)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7beadf570f9e7854)]
    fn native_7beadf570f9e7854(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7beadf570f9e7854"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7beadf570f9e7854(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7BEADF570F9E7854, GROUP_NAME, "count_rust_w_7beadf570f9e7854")]
    #[bench::empty(args = (0usize), setup = setup_rust_7beadf570f9e7854)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7beadf570f9e7854)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7beadf570f9e7854)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7beadf570f9e7854)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7beadf570f9e7854)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7beadf570f9e7854)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7beadf570f9e7854)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7beadf570f9e7854)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7beadf570f9e7854)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7beadf570f9e7854)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7beadf570f9e7854)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7beadf570f9e7854)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7beadf570f9e7854)]
    fn rust_7beadf570f9e7854(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7beadf570f9e7854"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7beadf570f9e7854(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7BEADF570F9E7854,
        GROUP_NAME,
        "count_rust_w_7beadf570f9e7854"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7beadf570f9e7854)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7beadf570f9e7854)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7beadf570f9e7854)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7beadf570f9e7854)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7beadf570f9e7854)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7beadf570f9e7854)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7beadf570f9e7854)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7beadf570f9e7854)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7beadf570f9e7854)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7beadf570f9e7854)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7beadf570f9e7854)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7beadf570f9e7854)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7beadf570f9e7854)]
    fn reference_7beadf570f9e7854(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7beadf570f9e7854"
        );
        std::hint::black_box(result)
    }
    fn setup_native_353bb5f9caf290e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_353BB5F9CAF290E5,
        GROUP_NAME,
        "count_javascript_webgl_d_353bb5f9caf290e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_353bb5f9caf290e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_353bb5f9caf290e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_353bb5f9caf290e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_353bb5f9caf290e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_353bb5f9caf290e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_353bb5f9caf290e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_353bb5f9caf290e5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_353bb5f9caf290e5)]
    #[bench::space_run(args = (8usize), setup = setup_native_353bb5f9caf290e5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_353bb5f9caf290e5)]
    #[bench::alternating(args = (10usize), setup = setup_native_353bb5f9caf290e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_353bb5f9caf290e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_353bb5f9caf290e5)]
    fn native_353bb5f9caf290e5(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_353bb5f9caf290e5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_353bb5f9caf290e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_353BB5F9CAF290E5,
        GROUP_NAME,
        "count_rust_webgl_d_353bb5f9caf290e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_353bb5f9caf290e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_353bb5f9caf290e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_353bb5f9caf290e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_353bb5f9caf290e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_353bb5f9caf290e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_353bb5f9caf290e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_353bb5f9caf290e5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_353bb5f9caf290e5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_353bb5f9caf290e5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_353bb5f9caf290e5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_353bb5f9caf290e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_353bb5f9caf290e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_353bb5f9caf290e5)]
    fn rust_353bb5f9caf290e5(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_353bb5f9caf290e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_353bb5f9caf290e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_353BB5F9CAF290E5,
        GROUP_NAME,
        "count_rust_webgl_d_353bb5f9caf290e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_353bb5f9caf290e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_353bb5f9caf290e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_353bb5f9caf290e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_353bb5f9caf290e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_353bb5f9caf290e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_353bb5f9caf290e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_353bb5f9caf290e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_353bb5f9caf290e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_353bb5f9caf290e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_353bb5f9caf290e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_353bb5f9caf290e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_353bb5f9caf290e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_353bb5f9caf290e5)]
    fn reference_353bb5f9caf290e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_353bb5f9caf290e5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_43f7f84470585aa1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_43F7F84470585AA1,
        GROUP_NAME,
        "count_javascript_opengl_es_d_43f7f84470585aa1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_43f7f84470585aa1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_43f7f84470585aa1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_43f7f84470585aa1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_43f7f84470585aa1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_43f7f84470585aa1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_43f7f84470585aa1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_43f7f84470585aa1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_43f7f84470585aa1)]
    #[bench::space_run(args = (8usize), setup = setup_native_43f7f84470585aa1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_43f7f84470585aa1)]
    #[bench::alternating(args = (10usize), setup = setup_native_43f7f84470585aa1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_43f7f84470585aa1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_43f7f84470585aa1)]
    fn native_43f7f84470585aa1(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_43f7f84470585aa1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_43f7f84470585aa1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_43F7F84470585AA1,
        GROUP_NAME,
        "count_rust_opengl_es_d_43f7f84470585aa1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_43f7f84470585aa1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_43f7f84470585aa1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_43f7f84470585aa1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_43f7f84470585aa1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_43f7f84470585aa1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_43f7f84470585aa1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_43f7f84470585aa1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_43f7f84470585aa1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_43f7f84470585aa1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_43f7f84470585aa1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_43f7f84470585aa1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_43f7f84470585aa1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_43f7f84470585aa1)]
    fn rust_43f7f84470585aa1(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_43f7f84470585aa1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_43f7f84470585aa1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_43F7F84470585AA1,
        GROUP_NAME,
        "count_rust_opengl_es_d_43f7f84470585aa1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_43f7f84470585aa1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_43f7f84470585aa1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_43f7f84470585aa1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_43f7f84470585aa1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_43f7f84470585aa1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_43f7f84470585aa1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_43f7f84470585aa1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_43f7f84470585aa1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_43f7f84470585aa1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_43f7f84470585aa1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_43f7f84470585aa1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_43f7f84470585aa1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_43f7f84470585aa1)]
    fn reference_43f7f84470585aa1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_43f7f84470585aa1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0146b44db0030d5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0146B44DB0030D5C,
        GROUP_NAME,
        "count_javascript_s_0146b44db0030d5c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0146b44db0030d5c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0146b44db0030d5c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0146b44db0030d5c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0146b44db0030d5c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0146b44db0030d5c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0146b44db0030d5c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0146b44db0030d5c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0146b44db0030d5c)]
    #[bench::space_run(args = (8usize), setup = setup_native_0146b44db0030d5c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0146b44db0030d5c)]
    #[bench::alternating(args = (10usize), setup = setup_native_0146b44db0030d5c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0146b44db0030d5c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0146b44db0030d5c)]
    fn native_0146b44db0030d5c(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0146b44db0030d5c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0146b44db0030d5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0146B44DB0030D5C, GROUP_NAME, "count_rust_s_0146b44db0030d5c")]
    #[bench::empty(args = (0usize), setup = setup_rust_0146b44db0030d5c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0146b44db0030d5c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0146b44db0030d5c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0146b44db0030d5c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0146b44db0030d5c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0146b44db0030d5c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0146b44db0030d5c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0146b44db0030d5c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0146b44db0030d5c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0146b44db0030d5c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0146b44db0030d5c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0146b44db0030d5c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0146b44db0030d5c)]
    fn rust_0146b44db0030d5c(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0146b44db0030d5c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0146b44db0030d5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0146B44DB0030D5C,
        GROUP_NAME,
        "count_rust_s_0146b44db0030d5c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0146b44db0030d5c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0146b44db0030d5c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0146b44db0030d5c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0146b44db0030d5c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0146b44db0030d5c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0146b44db0030d5c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0146b44db0030d5c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0146b44db0030d5c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0146b44db0030d5c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0146b44db0030d5c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0146b44db0030d5c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0146b44db0030d5c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0146b44db0030d5c)]
    fn reference_0146b44db0030d5c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0146b44db0030d5c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_66321e41b9a45914(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_66321E41B9A45914,
        GROUP_NAME,
        "count_rust_pattern_66321e41b9a45914"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_66321e41b9a45914)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_66321e41b9a45914)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_66321e41b9a45914)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_66321e41b9a45914)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_66321e41b9a45914)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_66321e41b9a45914)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_66321e41b9a45914)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_66321e41b9a45914)]
    #[bench::space_run(args = (8usize), setup = setup_rust_66321e41b9a45914)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_66321e41b9a45914)]
    #[bench::alternating(args = (10usize), setup = setup_rust_66321e41b9a45914)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_66321e41b9a45914)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_66321e41b9a45914)]
    fn rust_66321e41b9a45914(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_66321e41b9a45914"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_66321e41b9a45914(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_66321E41B9A45914,
        GROUP_NAME,
        "count_rust_pattern_66321e41b9a45914"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_66321e41b9a45914)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_66321e41b9a45914)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_66321e41b9a45914)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_66321e41b9a45914)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_66321e41b9a45914)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_66321e41b9a45914)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_66321e41b9a45914)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_66321e41b9a45914)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_66321e41b9a45914)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_66321e41b9a45914)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_66321e41b9a45914)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_66321e41b9a45914)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_66321e41b9a45914)]
    fn reference_66321e41b9a45914(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_66321e41b9a45914"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6941de24b701e486(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6941DE24B701E486,
        GROUP_NAME,
        "count_javascript_export_s_6941de24b701e486"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6941de24b701e486)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6941de24b701e486)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6941de24b701e486)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6941de24b701e486)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6941de24b701e486)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6941de24b701e486)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6941de24b701e486)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6941de24b701e486)]
    #[bench::space_run(args = (8usize), setup = setup_native_6941de24b701e486)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6941de24b701e486)]
    #[bench::alternating(args = (10usize), setup = setup_native_6941de24b701e486)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6941de24b701e486)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6941de24b701e486)]
    fn native_6941de24b701e486(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6941de24b701e486"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6941de24b701e486(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6941DE24B701E486,
        GROUP_NAME,
        "count_rust_export_s_6941de24b701e486"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6941de24b701e486)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6941de24b701e486)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6941de24b701e486)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6941de24b701e486)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6941de24b701e486)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6941de24b701e486)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6941de24b701e486)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6941de24b701e486)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6941de24b701e486)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6941de24b701e486)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6941de24b701e486)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6941de24b701e486)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6941de24b701e486)]
    fn rust_6941de24b701e486(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6941de24b701e486"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6941de24b701e486(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6941DE24B701E486,
        GROUP_NAME,
        "count_rust_export_s_6941de24b701e486"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6941de24b701e486)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6941de24b701e486)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6941de24b701e486)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6941de24b701e486)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6941de24b701e486)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6941de24b701e486)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6941de24b701e486)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6941de24b701e486)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6941de24b701e486)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6941de24b701e486)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6941de24b701e486)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6941de24b701e486)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6941de24b701e486)]
    fn reference_6941de24b701e486(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6941de24b701e486"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7e33be0a5f6f850d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7E33BE0A5F6F850D,
        GROUP_NAME,
        "count_javascript_import_s_7e33be0a5f6f850d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7e33be0a5f6f850d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7e33be0a5f6f850d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7e33be0a5f6f850d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7e33be0a5f6f850d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7e33be0a5f6f850d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7e33be0a5f6f850d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7e33be0a5f6f850d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7e33be0a5f6f850d)]
    #[bench::space_run(args = (8usize), setup = setup_native_7e33be0a5f6f850d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7e33be0a5f6f850d)]
    #[bench::alternating(args = (10usize), setup = setup_native_7e33be0a5f6f850d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7e33be0a5f6f850d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7e33be0a5f6f850d)]
    fn native_7e33be0a5f6f850d(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7e33be0a5f6f850d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7e33be0a5f6f850d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7E33BE0A5F6F850D,
        GROUP_NAME,
        "count_rust_import_s_7e33be0a5f6f850d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7e33be0a5f6f850d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7e33be0a5f6f850d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7e33be0a5f6f850d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7e33be0a5f6f850d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7e33be0a5f6f850d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7e33be0a5f6f850d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7e33be0a5f6f850d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7e33be0a5f6f850d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7e33be0a5f6f850d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7e33be0a5f6f850d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7e33be0a5f6f850d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7e33be0a5f6f850d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7e33be0a5f6f850d)]
    fn rust_7e33be0a5f6f850d(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7e33be0a5f6f850d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7e33be0a5f6f850d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7E33BE0A5F6F850D,
        GROUP_NAME,
        "count_rust_import_s_7e33be0a5f6f850d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7e33be0a5f6f850d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7e33be0a5f6f850d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7e33be0a5f6f850d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7e33be0a5f6f850d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7e33be0a5f6f850d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7e33be0a5f6f850d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7e33be0a5f6f850d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7e33be0a5f6f850d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7e33be0a5f6f850d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7e33be0a5f6f850d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7e33be0a5f6f850d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7e33be0a5f6f850d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7e33be0a5f6f850d)]
    fn reference_7e33be0a5f6f850d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7e33be0a5f6f850d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aaa8154d7ef36a8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AAA8154D7EF36A8B,
        GROUP_NAME,
        "count_javascript_0_d_aaa8154d7ef36a8b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aaa8154d7ef36a8b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aaa8154d7ef36a8b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aaa8154d7ef36a8b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aaa8154d7ef36a8b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aaa8154d7ef36a8b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aaa8154d7ef36a8b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aaa8154d7ef36a8b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aaa8154d7ef36a8b)]
    #[bench::space_run(args = (8usize), setup = setup_native_aaa8154d7ef36a8b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aaa8154d7ef36a8b)]
    #[bench::alternating(args = (10usize), setup = setup_native_aaa8154d7ef36a8b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aaa8154d7ef36a8b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aaa8154d7ef36a8b)]
    fn native_aaa8154d7ef36a8b(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aaa8154d7ef36a8b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aaa8154d7ef36a8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AAA8154D7EF36A8B, GROUP_NAME, "count_rust_0_d_aaa8154d7ef36a8b")]
    #[bench::empty(args = (0usize), setup = setup_rust_aaa8154d7ef36a8b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aaa8154d7ef36a8b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aaa8154d7ef36a8b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aaa8154d7ef36a8b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aaa8154d7ef36a8b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aaa8154d7ef36a8b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aaa8154d7ef36a8b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aaa8154d7ef36a8b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aaa8154d7ef36a8b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aaa8154d7ef36a8b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aaa8154d7ef36a8b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aaa8154d7ef36a8b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aaa8154d7ef36a8b)]
    fn rust_aaa8154d7ef36a8b(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aaa8154d7ef36a8b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aaa8154d7ef36a8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AAA8154D7EF36A8B,
        GROUP_NAME,
        "count_rust_0_d_aaa8154d7ef36a8b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aaa8154d7ef36a8b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aaa8154d7ef36a8b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aaa8154d7ef36a8b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aaa8154d7ef36a8b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aaa8154d7ef36a8b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aaa8154d7ef36a8b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aaa8154d7ef36a8b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aaa8154d7ef36a8b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aaa8154d7ef36a8b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aaa8154d7ef36a8b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aaa8154d7ef36a8b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aaa8154d7ef36a8b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aaa8154d7ef36a8b)]
    fn reference_aaa8154d7ef36a8b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aaa8154d7ef36a8b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c5d1438dac141859(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C5D1438DAC141859,
        GROUP_NAME,
        "count_rust_pattern_c5d1438dac141859"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c5d1438dac141859)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c5d1438dac141859)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c5d1438dac141859)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c5d1438dac141859)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c5d1438dac141859)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c5d1438dac141859)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c5d1438dac141859)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c5d1438dac141859)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c5d1438dac141859)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c5d1438dac141859)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c5d1438dac141859)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c5d1438dac141859)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c5d1438dac141859)]
    fn rust_c5d1438dac141859(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c5d1438dac141859"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c5d1438dac141859(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C5D1438DAC141859,
        GROUP_NAME,
        "count_rust_pattern_c5d1438dac141859"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c5d1438dac141859)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c5d1438dac141859)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c5d1438dac141859)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c5d1438dac141859)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c5d1438dac141859)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c5d1438dac141859)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c5d1438dac141859)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c5d1438dac141859)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c5d1438dac141859)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c5d1438dac141859)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c5d1438dac141859)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c5d1438dac141859)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c5d1438dac141859)]
    fn reference_c5d1438dac141859(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c5d1438dac141859"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ddcd3e6a1501273f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DDCD3E6A1501273F,
        GROUP_NAME,
        "count_javascript_if_s_ddcd3e6a1501273f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ddcd3e6a1501273f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ddcd3e6a1501273f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ddcd3e6a1501273f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ddcd3e6a1501273f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ddcd3e6a1501273f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ddcd3e6a1501273f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ddcd3e6a1501273f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ddcd3e6a1501273f)]
    #[bench::space_run(args = (8usize), setup = setup_native_ddcd3e6a1501273f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ddcd3e6a1501273f)]
    #[bench::alternating(args = (10usize), setup = setup_native_ddcd3e6a1501273f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ddcd3e6a1501273f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ddcd3e6a1501273f)]
    fn native_ddcd3e6a1501273f(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ddcd3e6a1501273f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ddcd3e6a1501273f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DDCD3E6A1501273F, GROUP_NAME, "count_rust_if_s_ddcd3e6a1501273f")]
    #[bench::empty(args = (0usize), setup = setup_rust_ddcd3e6a1501273f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ddcd3e6a1501273f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ddcd3e6a1501273f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ddcd3e6a1501273f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ddcd3e6a1501273f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ddcd3e6a1501273f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ddcd3e6a1501273f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ddcd3e6a1501273f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ddcd3e6a1501273f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ddcd3e6a1501273f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ddcd3e6a1501273f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ddcd3e6a1501273f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ddcd3e6a1501273f)]
    fn rust_ddcd3e6a1501273f(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ddcd3e6a1501273f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ddcd3e6a1501273f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DDCD3E6A1501273F,
        GROUP_NAME,
        "count_rust_if_s_ddcd3e6a1501273f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ddcd3e6a1501273f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ddcd3e6a1501273f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ddcd3e6a1501273f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ddcd3e6a1501273f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ddcd3e6a1501273f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ddcd3e6a1501273f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ddcd3e6a1501273f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ddcd3e6a1501273f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ddcd3e6a1501273f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ddcd3e6a1501273f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ddcd3e6a1501273f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ddcd3e6a1501273f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ddcd3e6a1501273f)]
    fn reference_ddcd3e6a1501273f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ddcd3e6a1501273f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f619a0e7aaf96124(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F619A0E7AAF96124,
        GROUP_NAME,
        "count_javascript_w_f619a0e7aaf96124"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f619a0e7aaf96124)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f619a0e7aaf96124)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f619a0e7aaf96124)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f619a0e7aaf96124)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f619a0e7aaf96124)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f619a0e7aaf96124)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f619a0e7aaf96124)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f619a0e7aaf96124)]
    #[bench::space_run(args = (8usize), setup = setup_native_f619a0e7aaf96124)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f619a0e7aaf96124)]
    #[bench::alternating(args = (10usize), setup = setup_native_f619a0e7aaf96124)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f619a0e7aaf96124)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f619a0e7aaf96124)]
    fn native_f619a0e7aaf96124(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f619a0e7aaf96124"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f619a0e7aaf96124(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F619A0E7AAF96124, GROUP_NAME, "count_rust_w_f619a0e7aaf96124")]
    #[bench::empty(args = (0usize), setup = setup_rust_f619a0e7aaf96124)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f619a0e7aaf96124)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f619a0e7aaf96124)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f619a0e7aaf96124)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f619a0e7aaf96124)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f619a0e7aaf96124)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f619a0e7aaf96124)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f619a0e7aaf96124)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f619a0e7aaf96124)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f619a0e7aaf96124)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f619a0e7aaf96124)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f619a0e7aaf96124)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f619a0e7aaf96124)]
    fn rust_f619a0e7aaf96124(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f619a0e7aaf96124"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f619a0e7aaf96124(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F619A0E7AAF96124,
        GROUP_NAME,
        "count_rust_w_f619a0e7aaf96124"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f619a0e7aaf96124)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f619a0e7aaf96124)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f619a0e7aaf96124)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f619a0e7aaf96124)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f619a0e7aaf96124)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f619a0e7aaf96124)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f619a0e7aaf96124)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f619a0e7aaf96124)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f619a0e7aaf96124)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f619a0e7aaf96124)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f619a0e7aaf96124)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f619a0e7aaf96124)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f619a0e7aaf96124)]
    fn reference_f619a0e7aaf96124(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f619a0e7aaf96124"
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
                criterion::BenchmarkId::new(RUST_A23D42DFDE5AB2D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a23d42dfde5ab2d2(regime);
                    bencher.iter(|| rust_a23d42dfde5ab2d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A23D42DFDE5AB2D2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a23d42dfde5ab2d2(regime);
                    bencher.iter(|| reference_a23d42dfde5ab2d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_07B81A07B48358C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_07b81a07b48358c7(regime);
                    bencher.iter(|| rust_07b81a07b48358c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_07B81A07B48358C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_07b81a07b48358c7(regime);
                    bencher.iter(|| reference_07b81a07b48358c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F19217941702C162.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f19217941702c162(regime);
                    bencher.iter(|| rust_f19217941702c162(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F19217941702C162.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f19217941702c162(regime);
                    bencher.iter(|| reference_f19217941702c162(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8F4081B325FDB24D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8f4081b325fdb24d(regime);
                    bencher.iter(|| rust_8f4081b325fdb24d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8F4081B325FDB24D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8f4081b325fdb24d(regime);
                    bencher.iter(|| reference_8f4081b325fdb24d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_063B95EA4E2C1E3A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_063b95ea4e2c1e3a(regime);
                    bencher.iter(|| rust_063b95ea4e2c1e3a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_063B95EA4E2C1E3A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_063b95ea4e2c1e3a(regime);
                    bencher.iter(|| reference_063b95ea4e2c1e3a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_41F1CE4A0D504F56.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_41f1ce4a0d504f56(regime);
                    bencher.iter(|| rust_41f1ce4a0d504f56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_41F1CE4A0D504F56.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_41f1ce4a0d504f56(regime);
                    bencher.iter(|| reference_41f1ce4a0d504f56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6C839442F1685C73.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6c839442f1685c73(regime);
                    bencher.iter(|| rust_6c839442f1685c73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C839442F1685C73.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c839442f1685c73(regime);
                    bencher.iter(|| reference_6c839442f1685c73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8554798CBA6B05FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8554798cba6b05fd(regime);
                    bencher.iter(|| rust_8554798cba6b05fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8554798CBA6B05FD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8554798cba6b05fd(regime);
                    bencher.iter(|| reference_8554798cba6b05fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A3E60ED7EE863F04.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a3e60ed7ee863f04(regime);
                    bencher.iter(|| rust_a3e60ed7ee863f04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A3E60ED7EE863F04.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a3e60ed7ee863f04(regime);
                    bencher.iter(|| reference_a3e60ed7ee863f04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AD1AE20406C89FF8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ad1ae20406c89ff8(regime);
                    bencher.iter(|| rust_ad1ae20406c89ff8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD1AE20406C89FF8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad1ae20406c89ff8(regime);
                    bencher.iter(|| reference_ad1ae20406c89ff8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AD32A60406DCCBE5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ad32a60406dccbe5(regime);
                    bencher.iter(|| rust_ad32a60406dccbe5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD32A60406DCCBE5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad32a60406dccbe5(regime);
                    bencher.iter(|| reference_ad32a60406dccbe5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AD36A20406E0ADF0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ad36a20406e0adf0(regime);
                    bencher.iter(|| rust_ad36a20406e0adf0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD36A20406E0ADF0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad36a20406e0adf0(regime);
                    bencher.iter(|| reference_ad36a20406e0adf0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BA93027B99E85A75.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ba93027b99e85a75(regime);
                    bencher.iter(|| rust_ba93027b99e85a75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BA93027B99E85A75.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ba93027b99e85a75(regime);
                    bencher.iter(|| reference_ba93027b99e85a75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C375681A1308FC39.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c375681a1308fc39(regime);
                    bencher.iter(|| native_c375681a1308fc39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C375681A1308FC39.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c375681a1308fc39(regime);
                    bencher.iter(|| rust_c375681a1308fc39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C375681A1308FC39.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c375681a1308fc39(regime);
                    bencher.iter(|| reference_c375681a1308fc39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C375751A13091250.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c375751a13091250(regime);
                    bencher.iter(|| native_c375751a13091250(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C375751A13091250.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c375751a13091250(regime);
                    bencher.iter(|| rust_c375751a13091250(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C375751A13091250.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c375751a13091250(regime);
                    bencher.iter(|| reference_c375751a13091250(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C375791A1309191C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c375791a1309191c(regime);
                    bencher.iter(|| native_c375791a1309191c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C375791A1309191C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c375791a1309191c(regime);
                    bencher.iter(|| rust_c375791a1309191c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C375791A1309191C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c375791a1309191c(regime);
                    bencher.iter(|| reference_c375791a1309191c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D4CAFAD77970A1A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d4cafad77970a1a5(regime);
                    bencher.iter(|| rust_d4cafad77970a1a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D4CAFAD77970A1A5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d4cafad77970a1a5(regime);
                    bencher.iter(|| reference_d4cafad77970a1a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_29B5FF4E5875DA28.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_29b5ff4e5875da28(regime);
                    bencher.iter(|| native_29b5ff4e5875da28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_29B5FF4E5875DA28.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_29b5ff4e5875da28(regime);
                    bencher.iter(|| rust_29b5ff4e5875da28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_29B5FF4E5875DA28.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_29b5ff4e5875da28(regime);
                    bencher.iter(|| reference_29b5ff4e5875da28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_445A9142206C9F44.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_445a9142206c9f44(regime);
                    bencher.iter(|| rust_445a9142206c9f44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_445A9142206C9F44.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_445a9142206c9f44(regime);
                    bencher.iter(|| reference_445a9142206c9f44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_663DE9EEE119B1E0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_663de9eee119b1e0(regime);
                    bencher.iter(|| native_663de9eee119b1e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_663DE9EEE119B1E0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_663de9eee119b1e0(regime);
                    bencher.iter(|| rust_663de9eee119b1e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_663DE9EEE119B1E0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_663de9eee119b1e0(regime);
                    bencher.iter(|| reference_663de9eee119b1e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8901A431ED30032E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8901a431ed30032e(regime);
                    bencher.iter(|| rust_8901a431ed30032e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8901A431ED30032E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8901a431ed30032e(regime);
                    bencher.iter(|| reference_8901a431ed30032e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7BEADF570F9E7854.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7beadf570f9e7854(regime);
                    bencher.iter(|| native_7beadf570f9e7854(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7BEADF570F9E7854.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7beadf570f9e7854(regime);
                    bencher.iter(|| rust_7beadf570f9e7854(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7BEADF570F9E7854.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7beadf570f9e7854(regime);
                    bencher.iter(|| reference_7beadf570f9e7854(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_353BB5F9CAF290E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_353bb5f9caf290e5(regime);
                    bencher.iter(|| native_353bb5f9caf290e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_353BB5F9CAF290E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_353bb5f9caf290e5(regime);
                    bencher.iter(|| rust_353bb5f9caf290e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_353BB5F9CAF290E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_353bb5f9caf290e5(regime);
                    bencher.iter(|| reference_353bb5f9caf290e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_43F7F84470585AA1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_43f7f84470585aa1(regime);
                    bencher.iter(|| native_43f7f84470585aa1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_43F7F84470585AA1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_43f7f84470585aa1(regime);
                    bencher.iter(|| rust_43f7f84470585aa1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_43F7F84470585AA1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_43f7f84470585aa1(regime);
                    bencher.iter(|| reference_43f7f84470585aa1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0146B44DB0030D5C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0146b44db0030d5c(regime);
                    bencher.iter(|| native_0146b44db0030d5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0146B44DB0030D5C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0146b44db0030d5c(regime);
                    bencher.iter(|| rust_0146b44db0030d5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0146B44DB0030D5C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0146b44db0030d5c(regime);
                    bencher.iter(|| reference_0146b44db0030d5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_66321E41B9A45914.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_66321e41b9a45914(regime);
                    bencher.iter(|| rust_66321e41b9a45914(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_66321E41B9A45914.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_66321e41b9a45914(regime);
                    bencher.iter(|| reference_66321e41b9a45914(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6941DE24B701E486.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6941de24b701e486(regime);
                    bencher.iter(|| native_6941de24b701e486(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6941DE24B701E486.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6941de24b701e486(regime);
                    bencher.iter(|| rust_6941de24b701e486(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6941DE24B701E486.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6941de24b701e486(regime);
                    bencher.iter(|| reference_6941de24b701e486(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7E33BE0A5F6F850D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7e33be0a5f6f850d(regime);
                    bencher.iter(|| native_7e33be0a5f6f850d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7E33BE0A5F6F850D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7e33be0a5f6f850d(regime);
                    bencher.iter(|| rust_7e33be0a5f6f850d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7E33BE0A5F6F850D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7e33be0a5f6f850d(regime);
                    bencher.iter(|| reference_7e33be0a5f6f850d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AAA8154D7EF36A8B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aaa8154d7ef36a8b(regime);
                    bencher.iter(|| native_aaa8154d7ef36a8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AAA8154D7EF36A8B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aaa8154d7ef36a8b(regime);
                    bencher.iter(|| rust_aaa8154d7ef36a8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AAA8154D7EF36A8B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aaa8154d7ef36a8b(regime);
                    bencher.iter(|| reference_aaa8154d7ef36a8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C5D1438DAC141859.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c5d1438dac141859(regime);
                    bencher.iter(|| rust_c5d1438dac141859(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C5D1438DAC141859.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c5d1438dac141859(regime);
                    bencher.iter(|| reference_c5d1438dac141859(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DDCD3E6A1501273F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ddcd3e6a1501273f(regime);
                    bencher.iter(|| native_ddcd3e6a1501273f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DDCD3E6A1501273F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ddcd3e6a1501273f(regime);
                    bencher.iter(|| rust_ddcd3e6a1501273f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DDCD3E6A1501273F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ddcd3e6a1501273f(regime);
                    bencher.iter(|| reference_ddcd3e6a1501273f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F619A0E7AAF96124.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f619a0e7aaf96124(regime);
                    bencher.iter(|| native_f619a0e7aaf96124(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F619A0E7AAF96124.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f619a0e7aaf96124(regime);
                    bencher.iter(|| rust_f619a0e7aaf96124(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F619A0E7AAF96124.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f619a0e7aaf96124(regime);
                    bencher.iter(|| reference_f619a0e7aaf96124(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_A23D42DFDE5AB2D2 , REFERENCE_A23D42DFDE5AB2D2 , RUST_07B81A07B48358C7 , REFERENCE_07B81A07B48358C7 , RUST_F19217941702C162 , REFERENCE_F19217941702C162 , RUST_8F4081B325FDB24D , REFERENCE_8F4081B325FDB24D , RUST_063B95EA4E2C1E3A , REFERENCE_063B95EA4E2C1E3A , RUST_41F1CE4A0D504F56 , REFERENCE_41F1CE4A0D504F56 , RUST_6C839442F1685C73 , REFERENCE_6C839442F1685C73 , RUST_8554798CBA6B05FD , REFERENCE_8554798CBA6B05FD , RUST_A3E60ED7EE863F04 , REFERENCE_A3E60ED7EE863F04 , RUST_AD1AE20406C89FF8 , REFERENCE_AD1AE20406C89FF8 , RUST_AD32A60406DCCBE5 , REFERENCE_AD32A60406DCCBE5 , RUST_AD36A20406E0ADF0 , REFERENCE_AD36A20406E0ADF0 , RUST_BA93027B99E85A75 , REFERENCE_BA93027B99E85A75 , NATIVE_C375681A1308FC39 , RUST_C375681A1308FC39 , REFERENCE_C375681A1308FC39 , NATIVE_C375751A13091250 , RUST_C375751A13091250 , REFERENCE_C375751A13091250 , NATIVE_C375791A1309191C , RUST_C375791A1309191C , REFERENCE_C375791A1309191C , RUST_D4CAFAD77970A1A5 , REFERENCE_D4CAFAD77970A1A5 , NATIVE_29B5FF4E5875DA28 , RUST_29B5FF4E5875DA28 , REFERENCE_29B5FF4E5875DA28 , RUST_445A9142206C9F44 , REFERENCE_445A9142206C9F44 , NATIVE_663DE9EEE119B1E0 , RUST_663DE9EEE119B1E0 , REFERENCE_663DE9EEE119B1E0 , RUST_8901A431ED30032E , REFERENCE_8901A431ED30032E , NATIVE_7BEADF570F9E7854 , RUST_7BEADF570F9E7854 , REFERENCE_7BEADF570F9E7854 , NATIVE_353BB5F9CAF290E5 , RUST_353BB5F9CAF290E5 , REFERENCE_353BB5F9CAF290E5 , NATIVE_43F7F84470585AA1 , RUST_43F7F84470585AA1 , REFERENCE_43F7F84470585AA1 , NATIVE_0146B44DB0030D5C , RUST_0146B44DB0030D5C , REFERENCE_0146B44DB0030D5C , RUST_66321E41B9A45914 , REFERENCE_66321E41B9A45914 , NATIVE_6941DE24B701E486 , RUST_6941DE24B701E486 , REFERENCE_6941DE24B701E486 , NATIVE_7E33BE0A5F6F850D , RUST_7E33BE0A5F6F850D , REFERENCE_7E33BE0A5F6F850D , NATIVE_AAA8154D7EF36A8B , RUST_AAA8154D7EF36A8B , REFERENCE_AAA8154D7EF36A8B , RUST_C5D1438DAC141859 , REFERENCE_C5D1438DAC141859 , NATIVE_DDCD3E6A1501273F , RUST_DDCD3E6A1501273F , REFERENCE_DDCD3E6A1501273F , NATIVE_F619A0E7AAF96124 , RUST_F619A0E7AAF96124 , REFERENCE_F619A0E7AAF96124] , } , } ,);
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
