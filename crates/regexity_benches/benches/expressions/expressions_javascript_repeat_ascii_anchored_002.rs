//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_repeat_ascii_anchored_002";
regexity::regex!(Native0, "^(?:\\.\\.\\/)+", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^(?:\\.\\.\\/)+", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^\\/{2,}$", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^\\/{2,}$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^-{2,}$", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^-{2,}$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^0+$", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^0+$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^ +at ", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^ +at ", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^[0-9a-fA-F.:]{1,45}$", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^[0-9a-fA-F.:]{1,45}$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^[0-9A-Fa-f]{2}$", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^[0-9A-Fa-f]{2}$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^[0-9a-f]{7,40}$", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^[0-9a-f]{7,40}$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^[a-f0-9]{40}$", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^[a-f0-9]{40}$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^[0-9a-f]{1,4}$", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^[0-9a-f]{1,4}$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^[0-9a-f]{40}$", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^[0-9a-f]{40}$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^[a-f0-9]{64}$", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^[a-f0-9]{64}$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^[0-9a-fA-F]{2}$", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^[0-9a-fA-F]{2}$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^[a-fA-F0-9]{40,64}$", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^[a-fA-F0-9]{40,64}$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^[0-9a-fA-F]{4}$", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^[0-9a-fA-F]{4}$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^[a-f0-9]{16}\\.txt$", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^[a-f0-9]{16}\\.txt$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$",
    dialect = JavaScript
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$",
    dialect = JavaScript
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^ {4}", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^ {4}", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^0{1,4}$", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^0{1,4}$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^\\.{1,2}\\/", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^\\.{1,2}\\/", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^#{4} [a-z]", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^#{4} [a-z]", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^(\\.\\.\\/)*\\.\\.$", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^(\\.\\.\\/)*\\.\\.$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^[ \\t]*", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^[ \\t]*", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^[\\t ]*", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^[\\t ]*", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^[A-Za-z0-9+/]*$", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^[A-Za-z0-9+/]*$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^[ \\t]*$", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^[ \\t]*$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^[,) \\t]*$", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^[,) \\t]*$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^[\\u0000-\\u007f]*$", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^[\\u0000-\\u007f]*$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^[\\t\\f\\r ]*\\n", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^[\\t\\f\\r ]*\\n", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^ *$", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^ *$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^\\(*\\/\\/", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^\\(*\\/\\/", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 9175usize,
        id: "e044ebd88fdbb6d3",
        pattern: "^(?:\\.\\.\\/)+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/TemplatedPathPlugin.js",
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
        index: 11849usize,
        id: "5b8ebdad8bb5e13e",
        pattern: "^\\/{2,}$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/internal-helpers/src/path.ts",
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
        index: 10368usize,
        id: "7c815ae6f264c18a",
        pattern: "^-{2,}$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/tools/internal-rules/multiline-comment-style.js",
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
        index: 10493usize,
        id: "ab9ff34d7fc5d214",
        pattern: "^0+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/helpers/shouldBypassProxy.js",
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
        index: 8595usize,
        id: "c6e51b9adbbe8eb7",
        pattern: "^ +at ",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rule-tester/rule-tester.js",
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
        index: 11080usize,
        id: "0b02269999023a5b",
        pattern: "^[0-9a-fA-F.:]{1,45}$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/internal-helpers/src/request.ts",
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
        index: 11028usize,
        id: "223a10c8f6dd60af",
        pattern: "^[0-9A-Fa-f]{2}$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-runtime/src/internals/dataUri.ts",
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
        index: 11104usize,
        id: "36a3b1898e46fe4a",
        pattern: "^[0-9a-f]{7,40}$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/resolving/git-resolver/src/index.ts",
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
        index: 11425usize,
        id: "62665236fdec1a41",
        pattern: "^[a-f0-9]{40}$",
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
        index: 11094usize,
        id: "9e9397168203ac2e",
        pattern: "^[0-9a-f]{1,4}$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/helpers/shouldBypassProxy.js",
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
        index: 11100usize,
        id: "a3835e2fbe3f1099",
        pattern: "^[0-9a-f]{40}$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/deps/github-actions/src/index.ts",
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
        index: 11426usize,
        id: "a8461648cf2e3687",
        pattern: "^[a-f0-9]{64}$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/crypto/shasums-file/src/index.ts",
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
        index: 11084usize,
        id: "ce564c98474a9eaf",
        pattern: "^[0-9a-fA-F]{2}$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/FileSystemInfo.js",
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
        index: 11428usize,
        id: "dd5b798072d13173",
        pattern: "^[a-fA-F0-9]{40,64}$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/arborist/lib/dep-valid.js",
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
        index: 11087usize,
        id: "e04ca29851a5a075",
        pattern: "^[0-9a-fA-F]{4}$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/FileSystemInfo.js",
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
        index: 11423usize,
        id: "c012f3837a691f20",
        pattern: "^[a-f0-9]{16}\\.txt$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/content/consts.ts",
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
        index: 11108usize,
        id: "549157a9499c0000",
        pattern: "^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/session/runtime.ts",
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
        index: 11109usize,
        id: "52d4b79c64d0d072",
        pattern: "^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/utils/validate-uuid.js",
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
        index: 8605usize,
        id: "0682252ba5193cfb",
        pattern: "^ {4}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-sdks/sources/generateSdk.ts",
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
        index: 10510usize,
        id: "bffc1a51b61050ca",
        pattern: "^0{1,4}$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/helpers/shouldBypassProxy.js",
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
        index: 11803usize,
        id: "ebfbe9aaf4d62c91",
        pattern: "^\\.{1,2}\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/dynamicImportVars.ts",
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
        index: 8700usize,
        id: "7b9fa693623a76ea",
        pattern: "^#{4} [a-z]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/scripts/utilities/changelog.js",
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
        index: 9899usize,
        id: "bf9a44b14ee8f43b",
        pattern: "^(\\.\\.\\/)*\\.\\.$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/src/utils/relativeId.ts",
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
        index: 10915usize,
        id: "1dc1416bdaf14585",
        pattern: "^[ \\t]*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-markdown/print/list.js",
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
        index: 11278usize,
        id: "e4e34683e006ac35",
        pattern: "^[\\t ]*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/utilities/get-indent-size.js",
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
        index: 11168usize,
        id: "566e09f156aac43f",
        pattern: "^[A-Za-z0-9+/]*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-runtime/src/internals/dataUri.ts",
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
        index: 10918usize,
        id: "80a7cb4507f95093",
        pattern: "^[ \\t]*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-js/comments/attach/union-type.js",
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
        index: 10983usize,
        id: "e886e3cb63c72ed0",
        pattern: "^[,) \\t]*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/1-parse/acorn.js",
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
        index: 11282usize,
        id: "eed44c3646919903",
        pattern: "^[\\u0000-\\u007f]*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/shared/string-utils.js",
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
        index: 11280usize,
        id: "0ae6a1d2f6094ba3",
        pattern: "^[\\t\\f\\r ]*\\n",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-html/utilities/index.js",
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
        index: 8586usize,
        id: "210be94d3149374d",
        pattern: "^ *$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-css/print/css-declaration.js",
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
        index: 11727usize,
        id: "e9ee30e7e8cb69ed",
        pattern: "^\\(*\\/\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/selectorParser.ts",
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
    fn setup_rust_e044ebd88fdbb6d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E044EBD88FDBB6D3,
        GROUP_NAME,
        "count_rust_pattern_e044ebd88fdbb6d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e044ebd88fdbb6d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e044ebd88fdbb6d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e044ebd88fdbb6d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e044ebd88fdbb6d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e044ebd88fdbb6d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e044ebd88fdbb6d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e044ebd88fdbb6d3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e044ebd88fdbb6d3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e044ebd88fdbb6d3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e044ebd88fdbb6d3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e044ebd88fdbb6d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e044ebd88fdbb6d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e044ebd88fdbb6d3)]
    fn rust_e044ebd88fdbb6d3(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e044ebd88fdbb6d3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e044ebd88fdbb6d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E044EBD88FDBB6D3,
        GROUP_NAME,
        "count_rust_pattern_e044ebd88fdbb6d3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e044ebd88fdbb6d3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e044ebd88fdbb6d3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e044ebd88fdbb6d3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e044ebd88fdbb6d3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e044ebd88fdbb6d3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e044ebd88fdbb6d3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e044ebd88fdbb6d3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e044ebd88fdbb6d3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e044ebd88fdbb6d3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e044ebd88fdbb6d3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e044ebd88fdbb6d3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e044ebd88fdbb6d3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e044ebd88fdbb6d3)]
    fn reference_e044ebd88fdbb6d3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e044ebd88fdbb6d3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5b8ebdad8bb5e13e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5B8EBDAD8BB5E13E, GROUP_NAME, "count_rust_2_5b8ebdad8bb5e13e")]
    #[bench::empty(args = (0usize), setup = setup_rust_5b8ebdad8bb5e13e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5b8ebdad8bb5e13e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5b8ebdad8bb5e13e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5b8ebdad8bb5e13e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5b8ebdad8bb5e13e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5b8ebdad8bb5e13e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5b8ebdad8bb5e13e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5b8ebdad8bb5e13e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5b8ebdad8bb5e13e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5b8ebdad8bb5e13e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5b8ebdad8bb5e13e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5b8ebdad8bb5e13e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5b8ebdad8bb5e13e)]
    fn rust_5b8ebdad8bb5e13e(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5b8ebdad8bb5e13e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5b8ebdad8bb5e13e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5B8EBDAD8BB5E13E,
        GROUP_NAME,
        "count_rust_2_5b8ebdad8bb5e13e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5b8ebdad8bb5e13e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5b8ebdad8bb5e13e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5b8ebdad8bb5e13e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5b8ebdad8bb5e13e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5b8ebdad8bb5e13e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5b8ebdad8bb5e13e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5b8ebdad8bb5e13e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5b8ebdad8bb5e13e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5b8ebdad8bb5e13e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5b8ebdad8bb5e13e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5b8ebdad8bb5e13e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5b8ebdad8bb5e13e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5b8ebdad8bb5e13e)]
    fn reference_5b8ebdad8bb5e13e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5b8ebdad8bb5e13e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7c815ae6f264c18a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7C815AE6F264C18A, GROUP_NAME, "count_rust_2_7c815ae6f264c18a")]
    #[bench::empty(args = (0usize), setup = setup_rust_7c815ae6f264c18a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7c815ae6f264c18a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7c815ae6f264c18a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7c815ae6f264c18a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7c815ae6f264c18a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7c815ae6f264c18a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7c815ae6f264c18a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7c815ae6f264c18a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7c815ae6f264c18a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7c815ae6f264c18a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7c815ae6f264c18a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7c815ae6f264c18a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7c815ae6f264c18a)]
    fn rust_7c815ae6f264c18a(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7c815ae6f264c18a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7c815ae6f264c18a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7C815AE6F264C18A,
        GROUP_NAME,
        "count_rust_2_7c815ae6f264c18a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7c815ae6f264c18a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7c815ae6f264c18a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7c815ae6f264c18a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7c815ae6f264c18a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7c815ae6f264c18a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7c815ae6f264c18a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7c815ae6f264c18a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7c815ae6f264c18a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7c815ae6f264c18a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7c815ae6f264c18a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7c815ae6f264c18a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7c815ae6f264c18a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7c815ae6f264c18a)]
    fn reference_7c815ae6f264c18a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7c815ae6f264c18a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ab9ff34d7fc5d214(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AB9FF34D7FC5D214, GROUP_NAME, "count_rust_0_ab9ff34d7fc5d214")]
    #[bench::empty(args = (0usize), setup = setup_rust_ab9ff34d7fc5d214)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ab9ff34d7fc5d214)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ab9ff34d7fc5d214)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ab9ff34d7fc5d214)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ab9ff34d7fc5d214)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ab9ff34d7fc5d214)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ab9ff34d7fc5d214)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ab9ff34d7fc5d214)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ab9ff34d7fc5d214)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ab9ff34d7fc5d214)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ab9ff34d7fc5d214)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ab9ff34d7fc5d214)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ab9ff34d7fc5d214)]
    fn rust_ab9ff34d7fc5d214(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ab9ff34d7fc5d214"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ab9ff34d7fc5d214(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AB9FF34D7FC5D214,
        GROUP_NAME,
        "count_rust_0_ab9ff34d7fc5d214"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ab9ff34d7fc5d214)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ab9ff34d7fc5d214)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ab9ff34d7fc5d214)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ab9ff34d7fc5d214)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ab9ff34d7fc5d214)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ab9ff34d7fc5d214)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ab9ff34d7fc5d214)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ab9ff34d7fc5d214)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ab9ff34d7fc5d214)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ab9ff34d7fc5d214)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ab9ff34d7fc5d214)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ab9ff34d7fc5d214)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ab9ff34d7fc5d214)]
    fn reference_ab9ff34d7fc5d214(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ab9ff34d7fc5d214"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c6e51b9adbbe8eb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C6E51B9ADBBE8EB7, GROUP_NAME, "count_rust_at_c6e51b9adbbe8eb7")]
    #[bench::empty(args = (0usize), setup = setup_rust_c6e51b9adbbe8eb7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c6e51b9adbbe8eb7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c6e51b9adbbe8eb7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c6e51b9adbbe8eb7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c6e51b9adbbe8eb7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c6e51b9adbbe8eb7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c6e51b9adbbe8eb7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c6e51b9adbbe8eb7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c6e51b9adbbe8eb7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c6e51b9adbbe8eb7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c6e51b9adbbe8eb7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c6e51b9adbbe8eb7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c6e51b9adbbe8eb7)]
    fn rust_c6e51b9adbbe8eb7(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c6e51b9adbbe8eb7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c6e51b9adbbe8eb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C6E51B9ADBBE8EB7,
        GROUP_NAME,
        "count_rust_at_c6e51b9adbbe8eb7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c6e51b9adbbe8eb7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c6e51b9adbbe8eb7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c6e51b9adbbe8eb7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c6e51b9adbbe8eb7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c6e51b9adbbe8eb7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c6e51b9adbbe8eb7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c6e51b9adbbe8eb7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c6e51b9adbbe8eb7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c6e51b9adbbe8eb7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c6e51b9adbbe8eb7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c6e51b9adbbe8eb7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c6e51b9adbbe8eb7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c6e51b9adbbe8eb7)]
    fn reference_c6e51b9adbbe8eb7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c6e51b9adbbe8eb7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0b02269999023a5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0B02269999023A5B,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_0b02269999023a5b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0b02269999023a5b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0b02269999023a5b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0b02269999023a5b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0b02269999023a5b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0b02269999023a5b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0b02269999023a5b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0b02269999023a5b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0b02269999023a5b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0b02269999023a5b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0b02269999023a5b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0b02269999023a5b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0b02269999023a5b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0b02269999023a5b)]
    fn rust_0b02269999023a5b(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0b02269999023a5b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0b02269999023a5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0B02269999023A5B,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_0b02269999023a5b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0b02269999023a5b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0b02269999023a5b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0b02269999023a5b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0b02269999023a5b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0b02269999023a5b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0b02269999023a5b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0b02269999023a5b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0b02269999023a5b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0b02269999023a5b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0b02269999023a5b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0b02269999023a5b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0b02269999023a5b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0b02269999023a5b)]
    fn reference_0b02269999023a5b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0b02269999023a5b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_223a10c8f6dd60af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_223A10C8F6DD60AF,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_223a10c8f6dd60af"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_223a10c8f6dd60af)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_223a10c8f6dd60af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_223a10c8f6dd60af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_223a10c8f6dd60af)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_223a10c8f6dd60af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_223a10c8f6dd60af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_223a10c8f6dd60af)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_223a10c8f6dd60af)]
    #[bench::space_run(args = (8usize), setup = setup_rust_223a10c8f6dd60af)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_223a10c8f6dd60af)]
    #[bench::alternating(args = (10usize), setup = setup_rust_223a10c8f6dd60af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_223a10c8f6dd60af)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_223a10c8f6dd60af)]
    fn rust_223a10c8f6dd60af(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_223a10c8f6dd60af"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_223a10c8f6dd60af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_223A10C8F6DD60AF,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_223a10c8f6dd60af"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_223a10c8f6dd60af)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_223a10c8f6dd60af)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_223a10c8f6dd60af)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_223a10c8f6dd60af)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_223a10c8f6dd60af)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_223a10c8f6dd60af)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_223a10c8f6dd60af)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_223a10c8f6dd60af)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_223a10c8f6dd60af)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_223a10c8f6dd60af)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_223a10c8f6dd60af)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_223a10c8f6dd60af)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_223a10c8f6dd60af)]
    fn reference_223a10c8f6dd60af(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_223a10c8f6dd60af"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_36a3b1898e46fe4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_36A3B1898E46FE4A,
        GROUP_NAME,
        "count_rust_0_9a_f_7_36a3b1898e46fe4a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_36a3b1898e46fe4a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_36a3b1898e46fe4a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_36a3b1898e46fe4a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_36a3b1898e46fe4a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_36a3b1898e46fe4a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_36a3b1898e46fe4a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_36a3b1898e46fe4a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_36a3b1898e46fe4a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_36a3b1898e46fe4a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_36a3b1898e46fe4a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_36a3b1898e46fe4a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_36a3b1898e46fe4a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_36a3b1898e46fe4a)]
    fn rust_36a3b1898e46fe4a(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_36a3b1898e46fe4a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_36a3b1898e46fe4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_36A3B1898E46FE4A,
        GROUP_NAME,
        "count_rust_0_9a_f_7_36a3b1898e46fe4a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_36a3b1898e46fe4a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_36a3b1898e46fe4a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_36a3b1898e46fe4a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_36a3b1898e46fe4a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_36a3b1898e46fe4a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_36a3b1898e46fe4a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_36a3b1898e46fe4a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_36a3b1898e46fe4a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_36a3b1898e46fe4a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_36a3b1898e46fe4a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_36a3b1898e46fe4a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_36a3b1898e46fe4a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_36a3b1898e46fe4a)]
    fn reference_36a3b1898e46fe4a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_36a3b1898e46fe4a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_62665236fdec1a41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_62665236FDEC1A41,
        GROUP_NAME,
        "count_rust_a_f0_9_40_62665236fdec1a41"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_62665236fdec1a41)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_62665236fdec1a41)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_62665236fdec1a41)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_62665236fdec1a41)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_62665236fdec1a41)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_62665236fdec1a41)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_62665236fdec1a41)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_62665236fdec1a41)]
    #[bench::space_run(args = (8usize), setup = setup_rust_62665236fdec1a41)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_62665236fdec1a41)]
    #[bench::alternating(args = (10usize), setup = setup_rust_62665236fdec1a41)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_62665236fdec1a41)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_62665236fdec1a41)]
    fn rust_62665236fdec1a41(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_62665236fdec1a41"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_62665236fdec1a41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_62665236FDEC1A41,
        GROUP_NAME,
        "count_rust_a_f0_9_40_62665236fdec1a41"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_62665236fdec1a41)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_62665236fdec1a41)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_62665236fdec1a41)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_62665236fdec1a41)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_62665236fdec1a41)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_62665236fdec1a41)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_62665236fdec1a41)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_62665236fdec1a41)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_62665236fdec1a41)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_62665236fdec1a41)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_62665236fdec1a41)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_62665236fdec1a41)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_62665236fdec1a41)]
    fn reference_62665236fdec1a41(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_62665236fdec1a41"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9e9397168203ac2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9E9397168203AC2E,
        GROUP_NAME,
        "count_rust_0_9a_f_1_9e9397168203ac2e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9e9397168203ac2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9e9397168203ac2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9e9397168203ac2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9e9397168203ac2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9e9397168203ac2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9e9397168203ac2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9e9397168203ac2e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9e9397168203ac2e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9e9397168203ac2e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9e9397168203ac2e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9e9397168203ac2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9e9397168203ac2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9e9397168203ac2e)]
    fn rust_9e9397168203ac2e(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9e9397168203ac2e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9e9397168203ac2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9E9397168203AC2E,
        GROUP_NAME,
        "count_rust_0_9a_f_1_9e9397168203ac2e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9e9397168203ac2e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9e9397168203ac2e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9e9397168203ac2e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9e9397168203ac2e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9e9397168203ac2e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9e9397168203ac2e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9e9397168203ac2e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9e9397168203ac2e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9e9397168203ac2e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9e9397168203ac2e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9e9397168203ac2e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9e9397168203ac2e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9e9397168203ac2e)]
    fn reference_9e9397168203ac2e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9e9397168203ac2e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a3835e2fbe3f1099(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A3835E2FBE3F1099,
        GROUP_NAME,
        "count_rust_0_9a_f_40_a3835e2fbe3f1099"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a3835e2fbe3f1099)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a3835e2fbe3f1099)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a3835e2fbe3f1099)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a3835e2fbe3f1099)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a3835e2fbe3f1099)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a3835e2fbe3f1099)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a3835e2fbe3f1099)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a3835e2fbe3f1099)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a3835e2fbe3f1099)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a3835e2fbe3f1099)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a3835e2fbe3f1099)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a3835e2fbe3f1099)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a3835e2fbe3f1099)]
    fn rust_a3835e2fbe3f1099(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a3835e2fbe3f1099"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a3835e2fbe3f1099(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A3835E2FBE3F1099,
        GROUP_NAME,
        "count_rust_0_9a_f_40_a3835e2fbe3f1099"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a3835e2fbe3f1099)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a3835e2fbe3f1099)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a3835e2fbe3f1099)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a3835e2fbe3f1099)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a3835e2fbe3f1099)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a3835e2fbe3f1099)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a3835e2fbe3f1099)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a3835e2fbe3f1099)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a3835e2fbe3f1099)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a3835e2fbe3f1099)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a3835e2fbe3f1099)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a3835e2fbe3f1099)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a3835e2fbe3f1099)]
    fn reference_a3835e2fbe3f1099(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a3835e2fbe3f1099"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a8461648cf2e3687(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A8461648CF2E3687,
        GROUP_NAME,
        "count_rust_a_f0_9_64_a8461648cf2e3687"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a8461648cf2e3687)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a8461648cf2e3687)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a8461648cf2e3687)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a8461648cf2e3687)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a8461648cf2e3687)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a8461648cf2e3687)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a8461648cf2e3687)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a8461648cf2e3687)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a8461648cf2e3687)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a8461648cf2e3687)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a8461648cf2e3687)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a8461648cf2e3687)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a8461648cf2e3687)]
    fn rust_a8461648cf2e3687(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a8461648cf2e3687"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a8461648cf2e3687(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A8461648CF2E3687,
        GROUP_NAME,
        "count_rust_a_f0_9_64_a8461648cf2e3687"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a8461648cf2e3687)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a8461648cf2e3687)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a8461648cf2e3687)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a8461648cf2e3687)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a8461648cf2e3687)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a8461648cf2e3687)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a8461648cf2e3687)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a8461648cf2e3687)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a8461648cf2e3687)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a8461648cf2e3687)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a8461648cf2e3687)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a8461648cf2e3687)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a8461648cf2e3687)]
    fn reference_a8461648cf2e3687(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a8461648cf2e3687"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ce564c98474a9eaf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CE564C98474A9EAF,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_ce564c98474a9eaf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ce564c98474a9eaf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ce564c98474a9eaf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ce564c98474a9eaf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ce564c98474a9eaf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ce564c98474a9eaf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ce564c98474a9eaf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ce564c98474a9eaf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ce564c98474a9eaf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ce564c98474a9eaf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ce564c98474a9eaf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ce564c98474a9eaf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ce564c98474a9eaf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ce564c98474a9eaf)]
    fn rust_ce564c98474a9eaf(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ce564c98474a9eaf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ce564c98474a9eaf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CE564C98474A9EAF,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_ce564c98474a9eaf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ce564c98474a9eaf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ce564c98474a9eaf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ce564c98474a9eaf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ce564c98474a9eaf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ce564c98474a9eaf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ce564c98474a9eaf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ce564c98474a9eaf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ce564c98474a9eaf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ce564c98474a9eaf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ce564c98474a9eaf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ce564c98474a9eaf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ce564c98474a9eaf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ce564c98474a9eaf)]
    fn reference_ce564c98474a9eaf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ce564c98474a9eaf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dd5b798072d13173(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DD5B798072D13173,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_dd5b798072d13173"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dd5b798072d13173)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dd5b798072d13173)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dd5b798072d13173)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dd5b798072d13173)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dd5b798072d13173)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dd5b798072d13173)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dd5b798072d13173)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dd5b798072d13173)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dd5b798072d13173)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dd5b798072d13173)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dd5b798072d13173)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dd5b798072d13173)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dd5b798072d13173)]
    fn rust_dd5b798072d13173(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dd5b798072d13173"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dd5b798072d13173(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DD5B798072D13173,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_dd5b798072d13173"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dd5b798072d13173)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dd5b798072d13173)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dd5b798072d13173)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dd5b798072d13173)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dd5b798072d13173)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dd5b798072d13173)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dd5b798072d13173)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dd5b798072d13173)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dd5b798072d13173)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dd5b798072d13173)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dd5b798072d13173)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dd5b798072d13173)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dd5b798072d13173)]
    fn reference_dd5b798072d13173(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dd5b798072d13173"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e04ca29851a5a075(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E04CA29851A5A075,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_e04ca29851a5a075"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e04ca29851a5a075)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e04ca29851a5a075)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e04ca29851a5a075)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e04ca29851a5a075)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e04ca29851a5a075)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e04ca29851a5a075)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e04ca29851a5a075)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e04ca29851a5a075)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e04ca29851a5a075)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e04ca29851a5a075)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e04ca29851a5a075)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e04ca29851a5a075)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e04ca29851a5a075)]
    fn rust_e04ca29851a5a075(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e04ca29851a5a075"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e04ca29851a5a075(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E04CA29851A5A075,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_e04ca29851a5a075"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e04ca29851a5a075)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e04ca29851a5a075)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e04ca29851a5a075)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e04ca29851a5a075)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e04ca29851a5a075)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e04ca29851a5a075)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e04ca29851a5a075)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e04ca29851a5a075)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e04ca29851a5a075)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e04ca29851a5a075)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e04ca29851a5a075)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e04ca29851a5a075)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e04ca29851a5a075)]
    fn reference_e04ca29851a5a075(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e04ca29851a5a075"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c012f3837a691f20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C012F3837A691F20,
        GROUP_NAME,
        "count_rust_a_f0_9_16_c012f3837a691f20"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c012f3837a691f20)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c012f3837a691f20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c012f3837a691f20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c012f3837a691f20)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c012f3837a691f20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c012f3837a691f20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c012f3837a691f20)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c012f3837a691f20)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c012f3837a691f20)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c012f3837a691f20)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c012f3837a691f20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c012f3837a691f20)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c012f3837a691f20)]
    fn rust_c012f3837a691f20(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c012f3837a691f20"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c012f3837a691f20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C012F3837A691F20,
        GROUP_NAME,
        "count_rust_a_f0_9_16_c012f3837a691f20"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c012f3837a691f20)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c012f3837a691f20)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c012f3837a691f20)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c012f3837a691f20)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c012f3837a691f20)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c012f3837a691f20)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c012f3837a691f20)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c012f3837a691f20)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c012f3837a691f20)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c012f3837a691f20)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c012f3837a691f20)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c012f3837a691f20)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c012f3837a691f20)]
    fn reference_c012f3837a691f20(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c012f3837a691f20"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_549157a9499c0000(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_549157A9499C0000,
        GROUP_NAME,
        "count_rust_0_9a_f_8_549157a9499c0000"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_549157a9499c0000)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_549157a9499c0000)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_549157a9499c0000)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_549157a9499c0000)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_549157a9499c0000)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_549157a9499c0000)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_549157a9499c0000)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_549157a9499c0000)]
    #[bench::space_run(args = (8usize), setup = setup_rust_549157a9499c0000)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_549157a9499c0000)]
    #[bench::alternating(args = (10usize), setup = setup_rust_549157a9499c0000)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_549157a9499c0000)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_549157a9499c0000)]
    fn rust_549157a9499c0000(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_549157a9499c0000"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_549157a9499c0000(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_549157A9499C0000,
        GROUP_NAME,
        "count_rust_0_9a_f_8_549157a9499c0000"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_549157a9499c0000)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_549157a9499c0000)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_549157a9499c0000)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_549157a9499c0000)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_549157a9499c0000)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_549157a9499c0000)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_549157a9499c0000)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_549157a9499c0000)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_549157a9499c0000)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_549157a9499c0000)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_549157a9499c0000)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_549157a9499c0000)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_549157a9499c0000)]
    fn reference_549157a9499c0000(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_549157a9499c0000"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_52d4b79c64d0d072(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_52D4B79C64D0D072,
        GROUP_NAME,
        "count_rust_0_9a_f_8_52d4b79c64d0d072"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_52d4b79c64d0d072)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_52d4b79c64d0d072)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_52d4b79c64d0d072)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_52d4b79c64d0d072)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_52d4b79c64d0d072)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_52d4b79c64d0d072)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_52d4b79c64d0d072)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_52d4b79c64d0d072)]
    #[bench::space_run(args = (8usize), setup = setup_rust_52d4b79c64d0d072)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_52d4b79c64d0d072)]
    #[bench::alternating(args = (10usize), setup = setup_rust_52d4b79c64d0d072)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_52d4b79c64d0d072)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_52d4b79c64d0d072)]
    fn rust_52d4b79c64d0d072(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_52d4b79c64d0d072"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_52d4b79c64d0d072(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_52D4B79C64D0D072,
        GROUP_NAME,
        "count_rust_0_9a_f_8_52d4b79c64d0d072"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_52d4b79c64d0d072)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_52d4b79c64d0d072)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_52d4b79c64d0d072)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_52d4b79c64d0d072)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_52d4b79c64d0d072)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_52d4b79c64d0d072)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_52d4b79c64d0d072)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_52d4b79c64d0d072)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_52d4b79c64d0d072)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_52d4b79c64d0d072)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_52d4b79c64d0d072)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_52d4b79c64d0d072)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_52d4b79c64d0d072)]
    fn reference_52d4b79c64d0d072(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_52d4b79c64d0d072"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0682252ba5193cfb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0682252BA5193CFB, GROUP_NAME, "count_rust_4_0682252ba5193cfb")]
    #[bench::empty(args = (0usize), setup = setup_rust_0682252ba5193cfb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0682252ba5193cfb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0682252ba5193cfb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0682252ba5193cfb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0682252ba5193cfb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0682252ba5193cfb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0682252ba5193cfb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0682252ba5193cfb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0682252ba5193cfb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0682252ba5193cfb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0682252ba5193cfb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0682252ba5193cfb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0682252ba5193cfb)]
    fn rust_0682252ba5193cfb(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0682252ba5193cfb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0682252ba5193cfb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0682252BA5193CFB,
        GROUP_NAME,
        "count_rust_4_0682252ba5193cfb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0682252ba5193cfb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0682252ba5193cfb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0682252ba5193cfb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0682252ba5193cfb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0682252ba5193cfb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0682252ba5193cfb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0682252ba5193cfb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0682252ba5193cfb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0682252ba5193cfb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0682252ba5193cfb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0682252ba5193cfb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0682252ba5193cfb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0682252ba5193cfb)]
    fn reference_0682252ba5193cfb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0682252ba5193cfb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bffc1a51b61050ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BFFC1A51B61050CA, GROUP_NAME, "count_rust_0_1_4_bffc1a51b61050ca")]
    #[bench::empty(args = (0usize), setup = setup_rust_bffc1a51b61050ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bffc1a51b61050ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bffc1a51b61050ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bffc1a51b61050ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bffc1a51b61050ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bffc1a51b61050ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bffc1a51b61050ca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bffc1a51b61050ca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bffc1a51b61050ca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bffc1a51b61050ca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bffc1a51b61050ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bffc1a51b61050ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bffc1a51b61050ca)]
    fn rust_bffc1a51b61050ca(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bffc1a51b61050ca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bffc1a51b61050ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BFFC1A51B61050CA,
        GROUP_NAME,
        "count_rust_0_1_4_bffc1a51b61050ca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bffc1a51b61050ca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bffc1a51b61050ca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bffc1a51b61050ca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bffc1a51b61050ca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bffc1a51b61050ca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bffc1a51b61050ca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bffc1a51b61050ca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bffc1a51b61050ca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bffc1a51b61050ca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bffc1a51b61050ca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bffc1a51b61050ca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bffc1a51b61050ca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bffc1a51b61050ca)]
    fn reference_bffc1a51b61050ca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bffc1a51b61050ca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ebfbe9aaf4d62c91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EBFBE9AAF4D62C91, GROUP_NAME, "count_rust_1_2_ebfbe9aaf4d62c91")]
    #[bench::empty(args = (0usize), setup = setup_rust_ebfbe9aaf4d62c91)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ebfbe9aaf4d62c91)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ebfbe9aaf4d62c91)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ebfbe9aaf4d62c91)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ebfbe9aaf4d62c91)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ebfbe9aaf4d62c91)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ebfbe9aaf4d62c91)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ebfbe9aaf4d62c91)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ebfbe9aaf4d62c91)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ebfbe9aaf4d62c91)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ebfbe9aaf4d62c91)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ebfbe9aaf4d62c91)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ebfbe9aaf4d62c91)]
    fn rust_ebfbe9aaf4d62c91(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ebfbe9aaf4d62c91"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ebfbe9aaf4d62c91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EBFBE9AAF4D62C91,
        GROUP_NAME,
        "count_rust_1_2_ebfbe9aaf4d62c91"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ebfbe9aaf4d62c91)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ebfbe9aaf4d62c91)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ebfbe9aaf4d62c91)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ebfbe9aaf4d62c91)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ebfbe9aaf4d62c91)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ebfbe9aaf4d62c91)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ebfbe9aaf4d62c91)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ebfbe9aaf4d62c91)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ebfbe9aaf4d62c91)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ebfbe9aaf4d62c91)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ebfbe9aaf4d62c91)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ebfbe9aaf4d62c91)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ebfbe9aaf4d62c91)]
    fn reference_ebfbe9aaf4d62c91(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ebfbe9aaf4d62c91"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b9fa693623a76ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7B9FA693623A76EA, GROUP_NAME, "count_rust_4_a_z_7b9fa693623a76ea")]
    #[bench::empty(args = (0usize), setup = setup_rust_7b9fa693623a76ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b9fa693623a76ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b9fa693623a76ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b9fa693623a76ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b9fa693623a76ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b9fa693623a76ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b9fa693623a76ea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b9fa693623a76ea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b9fa693623a76ea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b9fa693623a76ea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b9fa693623a76ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b9fa693623a76ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b9fa693623a76ea)]
    fn rust_7b9fa693623a76ea(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b9fa693623a76ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b9fa693623a76ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B9FA693623A76EA,
        GROUP_NAME,
        "count_rust_4_a_z_7b9fa693623a76ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b9fa693623a76ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b9fa693623a76ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b9fa693623a76ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b9fa693623a76ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b9fa693623a76ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b9fa693623a76ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b9fa693623a76ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b9fa693623a76ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b9fa693623a76ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b9fa693623a76ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b9fa693623a76ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b9fa693623a76ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b9fa693623a76ea)]
    fn reference_7b9fa693623a76ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b9fa693623a76ea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bf9a44b14ee8f43b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BF9A44B14EE8F43B,
        GROUP_NAME,
        "count_rust_pattern_bf9a44b14ee8f43b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bf9a44b14ee8f43b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bf9a44b14ee8f43b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bf9a44b14ee8f43b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bf9a44b14ee8f43b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bf9a44b14ee8f43b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bf9a44b14ee8f43b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bf9a44b14ee8f43b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bf9a44b14ee8f43b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bf9a44b14ee8f43b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bf9a44b14ee8f43b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bf9a44b14ee8f43b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bf9a44b14ee8f43b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bf9a44b14ee8f43b)]
    fn rust_bf9a44b14ee8f43b(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bf9a44b14ee8f43b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bf9a44b14ee8f43b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BF9A44B14EE8F43B,
        GROUP_NAME,
        "count_rust_pattern_bf9a44b14ee8f43b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bf9a44b14ee8f43b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bf9a44b14ee8f43b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bf9a44b14ee8f43b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bf9a44b14ee8f43b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bf9a44b14ee8f43b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bf9a44b14ee8f43b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bf9a44b14ee8f43b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bf9a44b14ee8f43b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bf9a44b14ee8f43b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bf9a44b14ee8f43b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bf9a44b14ee8f43b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bf9a44b14ee8f43b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bf9a44b14ee8f43b)]
    fn reference_bf9a44b14ee8f43b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bf9a44b14ee8f43b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1dc1416bdaf14585(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1DC1416BDAF14585, GROUP_NAME, "count_rust_t_1dc1416bdaf14585")]
    #[bench::empty(args = (0usize), setup = setup_rust_1dc1416bdaf14585)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1dc1416bdaf14585)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1dc1416bdaf14585)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1dc1416bdaf14585)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1dc1416bdaf14585)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1dc1416bdaf14585)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1dc1416bdaf14585)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1dc1416bdaf14585)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1dc1416bdaf14585)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1dc1416bdaf14585)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1dc1416bdaf14585)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1dc1416bdaf14585)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1dc1416bdaf14585)]
    fn rust_1dc1416bdaf14585(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1dc1416bdaf14585"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1dc1416bdaf14585(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1DC1416BDAF14585,
        GROUP_NAME,
        "count_rust_t_1dc1416bdaf14585"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1dc1416bdaf14585)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1dc1416bdaf14585)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1dc1416bdaf14585)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1dc1416bdaf14585)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1dc1416bdaf14585)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1dc1416bdaf14585)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1dc1416bdaf14585)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1dc1416bdaf14585)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1dc1416bdaf14585)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1dc1416bdaf14585)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1dc1416bdaf14585)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1dc1416bdaf14585)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1dc1416bdaf14585)]
    fn reference_1dc1416bdaf14585(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1dc1416bdaf14585"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e4e34683e006ac35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E4E34683E006AC35, GROUP_NAME, "count_rust_t_e4e34683e006ac35")]
    #[bench::empty(args = (0usize), setup = setup_rust_e4e34683e006ac35)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e4e34683e006ac35)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e4e34683e006ac35)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e4e34683e006ac35)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e4e34683e006ac35)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e4e34683e006ac35)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e4e34683e006ac35)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e4e34683e006ac35)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e4e34683e006ac35)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e4e34683e006ac35)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e4e34683e006ac35)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e4e34683e006ac35)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e4e34683e006ac35)]
    fn rust_e4e34683e006ac35(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e4e34683e006ac35"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e4e34683e006ac35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E4E34683E006AC35,
        GROUP_NAME,
        "count_rust_t_e4e34683e006ac35"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e4e34683e006ac35)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e4e34683e006ac35)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e4e34683e006ac35)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e4e34683e006ac35)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e4e34683e006ac35)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e4e34683e006ac35)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e4e34683e006ac35)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e4e34683e006ac35)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e4e34683e006ac35)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e4e34683e006ac35)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e4e34683e006ac35)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e4e34683e006ac35)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e4e34683e006ac35)]
    fn reference_e4e34683e006ac35(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e4e34683e006ac35"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_566e09f156aac43f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_566E09F156AAC43F,
        GROUP_NAME,
        "count_rust_a_za_z0_9_566e09f156aac43f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_566e09f156aac43f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_566e09f156aac43f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_566e09f156aac43f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_566e09f156aac43f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_566e09f156aac43f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_566e09f156aac43f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_566e09f156aac43f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_566e09f156aac43f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_566e09f156aac43f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_566e09f156aac43f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_566e09f156aac43f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_566e09f156aac43f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_566e09f156aac43f)]
    fn rust_566e09f156aac43f(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_566e09f156aac43f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_566e09f156aac43f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_566E09F156AAC43F,
        GROUP_NAME,
        "count_rust_a_za_z0_9_566e09f156aac43f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_566e09f156aac43f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_566e09f156aac43f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_566e09f156aac43f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_566e09f156aac43f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_566e09f156aac43f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_566e09f156aac43f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_566e09f156aac43f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_566e09f156aac43f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_566e09f156aac43f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_566e09f156aac43f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_566e09f156aac43f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_566e09f156aac43f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_566e09f156aac43f)]
    fn reference_566e09f156aac43f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_566e09f156aac43f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_80a7cb4507f95093(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_80A7CB4507F95093, GROUP_NAME, "count_rust_t_80a7cb4507f95093")]
    #[bench::empty(args = (0usize), setup = setup_rust_80a7cb4507f95093)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_80a7cb4507f95093)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_80a7cb4507f95093)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_80a7cb4507f95093)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_80a7cb4507f95093)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_80a7cb4507f95093)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_80a7cb4507f95093)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_80a7cb4507f95093)]
    #[bench::space_run(args = (8usize), setup = setup_rust_80a7cb4507f95093)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_80a7cb4507f95093)]
    #[bench::alternating(args = (10usize), setup = setup_rust_80a7cb4507f95093)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_80a7cb4507f95093)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_80a7cb4507f95093)]
    fn rust_80a7cb4507f95093(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_80a7cb4507f95093"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_80a7cb4507f95093(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_80A7CB4507F95093,
        GROUP_NAME,
        "count_rust_t_80a7cb4507f95093"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_80a7cb4507f95093)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_80a7cb4507f95093)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_80a7cb4507f95093)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_80a7cb4507f95093)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_80a7cb4507f95093)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_80a7cb4507f95093)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_80a7cb4507f95093)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_80a7cb4507f95093)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_80a7cb4507f95093)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_80a7cb4507f95093)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_80a7cb4507f95093)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_80a7cb4507f95093)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_80a7cb4507f95093)]
    fn reference_80a7cb4507f95093(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_80a7cb4507f95093"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e886e3cb63c72ed0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E886E3CB63C72ED0, GROUP_NAME, "count_rust_t_e886e3cb63c72ed0")]
    #[bench::empty(args = (0usize), setup = setup_rust_e886e3cb63c72ed0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e886e3cb63c72ed0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e886e3cb63c72ed0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e886e3cb63c72ed0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e886e3cb63c72ed0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e886e3cb63c72ed0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e886e3cb63c72ed0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e886e3cb63c72ed0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e886e3cb63c72ed0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e886e3cb63c72ed0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e886e3cb63c72ed0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e886e3cb63c72ed0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e886e3cb63c72ed0)]
    fn rust_e886e3cb63c72ed0(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e886e3cb63c72ed0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e886e3cb63c72ed0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E886E3CB63C72ED0,
        GROUP_NAME,
        "count_rust_t_e886e3cb63c72ed0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e886e3cb63c72ed0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e886e3cb63c72ed0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e886e3cb63c72ed0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e886e3cb63c72ed0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e886e3cb63c72ed0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e886e3cb63c72ed0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e886e3cb63c72ed0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e886e3cb63c72ed0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e886e3cb63c72ed0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e886e3cb63c72ed0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e886e3cb63c72ed0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e886e3cb63c72ed0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e886e3cb63c72ed0)]
    fn reference_e886e3cb63c72ed0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e886e3cb63c72ed0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eed44c3646919903(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EED44C3646919903,
        GROUP_NAME,
        "count_rust_u0000_u007f_eed44c3646919903"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eed44c3646919903)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eed44c3646919903)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eed44c3646919903)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eed44c3646919903)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eed44c3646919903)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eed44c3646919903)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eed44c3646919903)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eed44c3646919903)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eed44c3646919903)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eed44c3646919903)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eed44c3646919903)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eed44c3646919903)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eed44c3646919903)]
    fn rust_eed44c3646919903(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eed44c3646919903"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eed44c3646919903(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EED44C3646919903,
        GROUP_NAME,
        "count_rust_u0000_u007f_eed44c3646919903"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eed44c3646919903)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eed44c3646919903)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eed44c3646919903)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eed44c3646919903)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eed44c3646919903)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eed44c3646919903)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eed44c3646919903)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eed44c3646919903)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eed44c3646919903)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eed44c3646919903)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eed44c3646919903)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eed44c3646919903)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eed44c3646919903)]
    fn reference_eed44c3646919903(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eed44c3646919903"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0ae6a1d2f6094ba3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0AE6A1D2F6094BA3,
        GROUP_NAME,
        "count_rust_t_f_r_n_0ae6a1d2f6094ba3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0ae6a1d2f6094ba3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0ae6a1d2f6094ba3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0ae6a1d2f6094ba3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0ae6a1d2f6094ba3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0ae6a1d2f6094ba3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0ae6a1d2f6094ba3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0ae6a1d2f6094ba3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0ae6a1d2f6094ba3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0ae6a1d2f6094ba3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0ae6a1d2f6094ba3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0ae6a1d2f6094ba3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0ae6a1d2f6094ba3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0ae6a1d2f6094ba3)]
    fn rust_0ae6a1d2f6094ba3(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0ae6a1d2f6094ba3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0ae6a1d2f6094ba3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0AE6A1D2F6094BA3,
        GROUP_NAME,
        "count_rust_t_f_r_n_0ae6a1d2f6094ba3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0ae6a1d2f6094ba3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0ae6a1d2f6094ba3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0ae6a1d2f6094ba3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0ae6a1d2f6094ba3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0ae6a1d2f6094ba3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0ae6a1d2f6094ba3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0ae6a1d2f6094ba3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0ae6a1d2f6094ba3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0ae6a1d2f6094ba3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0ae6a1d2f6094ba3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0ae6a1d2f6094ba3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0ae6a1d2f6094ba3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0ae6a1d2f6094ba3)]
    fn reference_0ae6a1d2f6094ba3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0ae6a1d2f6094ba3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_210be94d3149374d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_210BE94D3149374D,
        GROUP_NAME,
        "count_rust_pattern_210be94d3149374d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_210be94d3149374d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_210be94d3149374d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_210be94d3149374d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_210be94d3149374d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_210be94d3149374d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_210be94d3149374d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_210be94d3149374d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_210be94d3149374d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_210be94d3149374d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_210be94d3149374d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_210be94d3149374d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_210be94d3149374d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_210be94d3149374d)]
    fn rust_210be94d3149374d(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_210be94d3149374d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_210be94d3149374d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_210BE94D3149374D,
        GROUP_NAME,
        "count_rust_pattern_210be94d3149374d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_210be94d3149374d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_210be94d3149374d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_210be94d3149374d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_210be94d3149374d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_210be94d3149374d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_210be94d3149374d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_210be94d3149374d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_210be94d3149374d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_210be94d3149374d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_210be94d3149374d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_210be94d3149374d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_210be94d3149374d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_210be94d3149374d)]
    fn reference_210be94d3149374d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_210be94d3149374d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e9ee30e7e8cb69ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E9EE30E7E8CB69ED,
        GROUP_NAME,
        "count_rust_pattern_e9ee30e7e8cb69ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e9ee30e7e8cb69ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e9ee30e7e8cb69ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e9ee30e7e8cb69ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e9ee30e7e8cb69ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e9ee30e7e8cb69ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e9ee30e7e8cb69ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e9ee30e7e8cb69ed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e9ee30e7e8cb69ed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e9ee30e7e8cb69ed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e9ee30e7e8cb69ed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e9ee30e7e8cb69ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e9ee30e7e8cb69ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e9ee30e7e8cb69ed)]
    fn rust_e9ee30e7e8cb69ed(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e9ee30e7e8cb69ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9ee30e7e8cb69ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9EE30E7E8CB69ED,
        GROUP_NAME,
        "count_rust_pattern_e9ee30e7e8cb69ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9ee30e7e8cb69ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9ee30e7e8cb69ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9ee30e7e8cb69ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9ee30e7e8cb69ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9ee30e7e8cb69ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9ee30e7e8cb69ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9ee30e7e8cb69ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9ee30e7e8cb69ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9ee30e7e8cb69ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9ee30e7e8cb69ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9ee30e7e8cb69ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9ee30e7e8cb69ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9ee30e7e8cb69ed)]
    fn reference_e9ee30e7e8cb69ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9ee30e7e8cb69ed"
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
                criterion::BenchmarkId::new(RUST_E044EBD88FDBB6D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e044ebd88fdbb6d3(regime);
                    bencher.iter(|| rust_e044ebd88fdbb6d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E044EBD88FDBB6D3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e044ebd88fdbb6d3(regime);
                    bencher.iter(|| reference_e044ebd88fdbb6d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5B8EBDAD8BB5E13E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5b8ebdad8bb5e13e(regime);
                    bencher.iter(|| rust_5b8ebdad8bb5e13e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5B8EBDAD8BB5E13E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5b8ebdad8bb5e13e(regime);
                    bencher.iter(|| reference_5b8ebdad8bb5e13e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7C815AE6F264C18A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7c815ae6f264c18a(regime);
                    bencher.iter(|| rust_7c815ae6f264c18a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7C815AE6F264C18A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7c815ae6f264c18a(regime);
                    bencher.iter(|| reference_7c815ae6f264c18a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AB9FF34D7FC5D214.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ab9ff34d7fc5d214(regime);
                    bencher.iter(|| rust_ab9ff34d7fc5d214(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AB9FF34D7FC5D214.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ab9ff34d7fc5d214(regime);
                    bencher.iter(|| reference_ab9ff34d7fc5d214(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C6E51B9ADBBE8EB7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c6e51b9adbbe8eb7(regime);
                    bencher.iter(|| rust_c6e51b9adbbe8eb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C6E51B9ADBBE8EB7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c6e51b9adbbe8eb7(regime);
                    bencher.iter(|| reference_c6e51b9adbbe8eb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0B02269999023A5B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0b02269999023a5b(regime);
                    bencher.iter(|| rust_0b02269999023a5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0B02269999023A5B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0b02269999023a5b(regime);
                    bencher.iter(|| reference_0b02269999023a5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_223A10C8F6DD60AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_223a10c8f6dd60af(regime);
                    bencher.iter(|| rust_223a10c8f6dd60af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_223A10C8F6DD60AF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_223a10c8f6dd60af(regime);
                    bencher.iter(|| reference_223a10c8f6dd60af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_36A3B1898E46FE4A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_36a3b1898e46fe4a(regime);
                    bencher.iter(|| rust_36a3b1898e46fe4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_36A3B1898E46FE4A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_36a3b1898e46fe4a(regime);
                    bencher.iter(|| reference_36a3b1898e46fe4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_62665236FDEC1A41.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_62665236fdec1a41(regime);
                    bencher.iter(|| rust_62665236fdec1a41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_62665236FDEC1A41.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_62665236fdec1a41(regime);
                    bencher.iter(|| reference_62665236fdec1a41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9E9397168203AC2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9e9397168203ac2e(regime);
                    bencher.iter(|| rust_9e9397168203ac2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9E9397168203AC2E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9e9397168203ac2e(regime);
                    bencher.iter(|| reference_9e9397168203ac2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A3835E2FBE3F1099.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a3835e2fbe3f1099(regime);
                    bencher.iter(|| rust_a3835e2fbe3f1099(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A3835E2FBE3F1099.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a3835e2fbe3f1099(regime);
                    bencher.iter(|| reference_a3835e2fbe3f1099(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A8461648CF2E3687.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a8461648cf2e3687(regime);
                    bencher.iter(|| rust_a8461648cf2e3687(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A8461648CF2E3687.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a8461648cf2e3687(regime);
                    bencher.iter(|| reference_a8461648cf2e3687(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CE564C98474A9EAF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ce564c98474a9eaf(regime);
                    bencher.iter(|| rust_ce564c98474a9eaf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CE564C98474A9EAF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ce564c98474a9eaf(regime);
                    bencher.iter(|| reference_ce564c98474a9eaf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DD5B798072D13173.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dd5b798072d13173(regime);
                    bencher.iter(|| rust_dd5b798072d13173(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DD5B798072D13173.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dd5b798072d13173(regime);
                    bencher.iter(|| reference_dd5b798072d13173(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E04CA29851A5A075.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e04ca29851a5a075(regime);
                    bencher.iter(|| rust_e04ca29851a5a075(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E04CA29851A5A075.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e04ca29851a5a075(regime);
                    bencher.iter(|| reference_e04ca29851a5a075(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C012F3837A691F20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c012f3837a691f20(regime);
                    bencher.iter(|| rust_c012f3837a691f20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C012F3837A691F20.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c012f3837a691f20(regime);
                    bencher.iter(|| reference_c012f3837a691f20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_549157A9499C0000.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_549157a9499c0000(regime);
                    bencher.iter(|| rust_549157a9499c0000(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_549157A9499C0000.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_549157a9499c0000(regime);
                    bencher.iter(|| reference_549157a9499c0000(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_52D4B79C64D0D072.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_52d4b79c64d0d072(regime);
                    bencher.iter(|| rust_52d4b79c64d0d072(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_52D4B79C64D0D072.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_52d4b79c64d0d072(regime);
                    bencher.iter(|| reference_52d4b79c64d0d072(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0682252BA5193CFB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0682252ba5193cfb(regime);
                    bencher.iter(|| rust_0682252ba5193cfb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0682252BA5193CFB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0682252ba5193cfb(regime);
                    bencher.iter(|| reference_0682252ba5193cfb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BFFC1A51B61050CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bffc1a51b61050ca(regime);
                    bencher.iter(|| rust_bffc1a51b61050ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BFFC1A51B61050CA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bffc1a51b61050ca(regime);
                    bencher.iter(|| reference_bffc1a51b61050ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EBFBE9AAF4D62C91.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ebfbe9aaf4d62c91(regime);
                    bencher.iter(|| rust_ebfbe9aaf4d62c91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EBFBE9AAF4D62C91.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ebfbe9aaf4d62c91(regime);
                    bencher.iter(|| reference_ebfbe9aaf4d62c91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B9FA693623A76EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b9fa693623a76ea(regime);
                    bencher.iter(|| rust_7b9fa693623a76ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B9FA693623A76EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b9fa693623a76ea(regime);
                    bencher.iter(|| reference_7b9fa693623a76ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BF9A44B14EE8F43B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bf9a44b14ee8f43b(regime);
                    bencher.iter(|| rust_bf9a44b14ee8f43b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BF9A44B14EE8F43B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bf9a44b14ee8f43b(regime);
                    bencher.iter(|| reference_bf9a44b14ee8f43b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1DC1416BDAF14585.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1dc1416bdaf14585(regime);
                    bencher.iter(|| rust_1dc1416bdaf14585(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1DC1416BDAF14585.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1dc1416bdaf14585(regime);
                    bencher.iter(|| reference_1dc1416bdaf14585(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E4E34683E006AC35.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e4e34683e006ac35(regime);
                    bencher.iter(|| rust_e4e34683e006ac35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E4E34683E006AC35.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e4e34683e006ac35(regime);
                    bencher.iter(|| reference_e4e34683e006ac35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_566E09F156AAC43F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_566e09f156aac43f(regime);
                    bencher.iter(|| rust_566e09f156aac43f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_566E09F156AAC43F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_566e09f156aac43f(regime);
                    bencher.iter(|| reference_566e09f156aac43f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_80A7CB4507F95093.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_80a7cb4507f95093(regime);
                    bencher.iter(|| rust_80a7cb4507f95093(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_80A7CB4507F95093.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_80a7cb4507f95093(regime);
                    bencher.iter(|| reference_80a7cb4507f95093(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E886E3CB63C72ED0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e886e3cb63c72ed0(regime);
                    bencher.iter(|| rust_e886e3cb63c72ed0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E886E3CB63C72ED0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e886e3cb63c72ed0(regime);
                    bencher.iter(|| reference_e886e3cb63c72ed0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EED44C3646919903.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eed44c3646919903(regime);
                    bencher.iter(|| rust_eed44c3646919903(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EED44C3646919903.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eed44c3646919903(regime);
                    bencher.iter(|| reference_eed44c3646919903(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0AE6A1D2F6094BA3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0ae6a1d2f6094ba3(regime);
                    bencher.iter(|| rust_0ae6a1d2f6094ba3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0AE6A1D2F6094BA3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0ae6a1d2f6094ba3(regime);
                    bencher.iter(|| reference_0ae6a1d2f6094ba3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_210BE94D3149374D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_210be94d3149374d(regime);
                    bencher.iter(|| rust_210be94d3149374d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_210BE94D3149374D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_210be94d3149374d(regime);
                    bencher.iter(|| reference_210be94d3149374d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E9EE30E7E8CB69ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e9ee30e7e8cb69ed(regime);
                    bencher.iter(|| rust_e9ee30e7e8cb69ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9EE30E7E8CB69ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9ee30e7e8cb69ed(regime);
                    bencher.iter(|| reference_e9ee30e7e8cb69ed(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_E044EBD88FDBB6D3 , REFERENCE_E044EBD88FDBB6D3 , RUST_5B8EBDAD8BB5E13E , REFERENCE_5B8EBDAD8BB5E13E , RUST_7C815AE6F264C18A , REFERENCE_7C815AE6F264C18A , RUST_AB9FF34D7FC5D214 , REFERENCE_AB9FF34D7FC5D214 , RUST_C6E51B9ADBBE8EB7 , REFERENCE_C6E51B9ADBBE8EB7 , RUST_0B02269999023A5B , REFERENCE_0B02269999023A5B , RUST_223A10C8F6DD60AF , REFERENCE_223A10C8F6DD60AF , RUST_36A3B1898E46FE4A , REFERENCE_36A3B1898E46FE4A , RUST_62665236FDEC1A41 , REFERENCE_62665236FDEC1A41 , RUST_9E9397168203AC2E , REFERENCE_9E9397168203AC2E , RUST_A3835E2FBE3F1099 , REFERENCE_A3835E2FBE3F1099 , RUST_A8461648CF2E3687 , REFERENCE_A8461648CF2E3687 , RUST_CE564C98474A9EAF , REFERENCE_CE564C98474A9EAF , RUST_DD5B798072D13173 , REFERENCE_DD5B798072D13173 , RUST_E04CA29851A5A075 , REFERENCE_E04CA29851A5A075 , RUST_C012F3837A691F20 , REFERENCE_C012F3837A691F20 , RUST_549157A9499C0000 , REFERENCE_549157A9499C0000 , RUST_52D4B79C64D0D072 , REFERENCE_52D4B79C64D0D072 , RUST_0682252BA5193CFB , REFERENCE_0682252BA5193CFB , RUST_BFFC1A51B61050CA , REFERENCE_BFFC1A51B61050CA , RUST_EBFBE9AAF4D62C91 , REFERENCE_EBFBE9AAF4D62C91 , RUST_7B9FA693623A76EA , REFERENCE_7B9FA693623A76EA , RUST_BF9A44B14EE8F43B , REFERENCE_BF9A44B14EE8F43B , RUST_1DC1416BDAF14585 , REFERENCE_1DC1416BDAF14585 , RUST_E4E34683E006AC35 , REFERENCE_E4E34683E006AC35 , RUST_566E09F156AAC43F , REFERENCE_566E09F156AAC43F , RUST_80A7CB4507F95093 , REFERENCE_80A7CB4507F95093 , RUST_E886E3CB63C72ED0 , REFERENCE_E886E3CB63C72ED0 , RUST_EED44C3646919903 , REFERENCE_EED44C3646919903 , RUST_0AE6A1D2F6094BA3 , REFERENCE_0AE6A1D2F6094BA3 , RUST_210BE94D3149374D , REFERENCE_210BE94D3149374D , RUST_E9EE30E7E8CB69ED , REFERENCE_E9EE30E7E8CB69ED] , } , } ,);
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
