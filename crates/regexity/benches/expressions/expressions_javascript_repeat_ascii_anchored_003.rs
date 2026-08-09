//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_repeat_ascii_anchored_003";
regexity::regex!(Native0, "^0*1$", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^0*1$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^-*\\^$", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^-*\\^$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^([+-])?\\.", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^([+-])?\\.", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^(\\.\\.)?\\/", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^(\\.\\.)?\\/", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^(?:[a-z]:)?[\\\\/]", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^(?:[a-z]:)?[\\\\/]", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^[~@]?", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^[~@]?", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^(?:Error: )?(E[A-Z]+)", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^(?:Error: )?(E[A-Z]+)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^\\/?", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^\\/?", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^@?", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^@?", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^v?", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^v?", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^\\.{0,2}[\\\\/]", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^\\.{0,2}[\\\\/]", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^-?[a-z][a-zA-Z0-9_-]*", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^-?[a-z][a-zA-Z0-9_-]*", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^(?:__)?cov", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^(?:__)?cov", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^\\.?\\.\\/", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^\\.?\\.\\/", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^\\.{0,2}\\/", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^\\.{0,2}\\/", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^\\r?\\n", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^\\r?\\n", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^\\/?@vite\\/env", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^\\/?@vite\\/env", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^\\/?@vite\\/client", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^\\/?@vite\\/client", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^(?:repeating-)?linear-gradient\\(\\)$",
    dialect = JavaScript
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^(?:repeating-)?linear-gradient\\(\\)$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^(?:else-)?if$", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^(?:else-)?if$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^(?:Arrow)?FunctionExpression$",
    dialect = JavaScript
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^(?:Arrow)?FunctionExpression$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^\\??prettify\\b", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^\\??prettify\\b", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^\\r?\\n\\r?\\n", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^\\r?\\n\\r?\\n", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^<'([a-z-]+)'>$", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^<'([a-z-]+)'>$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^<([a-z-]+)>$", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^<([a-z-]+)>$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^<([a-z-]+)>[#?*+]*$", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^<([a-z-]+)>[#?*+]*$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^::ffff:([0-9a-f]{1,4}):([0-9a-f]{1,4})$",
    dialect = JavaScript
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^::ffff:([0-9a-f]{1,4}):([0-9a-f]{1,4})$",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^0[xX][0-9a-fA-F]+$", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^0[xX][0-9a-fA-F]+$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^@[a-z_$][a-z_$@0-9]*", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^@[a-z_$][a-z_$@0-9]*", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^0[0-9]+$", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^0[0-9]+$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^0b[01]+$", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^0b[01]+$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^0o[0-7]+$", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^0o[0-7]+$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 10491usize,
        id: "6f6b39b0222b7c3e",
        pattern: "^0*1$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/helpers/shouldBypassProxy.js",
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
        index: 10299usize,
        id: "8ffd03964a709390",
        pattern: "^-*\\^$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-handlebars/parser-glimmer.js",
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
        index: 9621usize,
        id: "28fc495aa0781ca1",
        pattern: "^([+-])?\\.",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/utilities/print-number.js",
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
        index: 9895usize,
        id: "7882acd8f86a1cbe",
        pattern: "^(\\.\\.)?\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-pack/sources/packUtils.ts",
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
        index: 9159usize,
        id: "05522eafeaef260b",
        pattern: "^(?:[a-z]:)?[\\\\/]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/util/identifier.js",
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
        index: 11688usize,
        id: "c6a793cd3af51b78",
        pattern: "^[~@]?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/commands/org.js",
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
        index: 9103usize,
        id: "c5c1627172dea159",
        pattern: "^(?:Error: )?(E[A-Z]+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/utils/error-message.js",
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
        index: 11818usize,
        id: "28b36a4e5799e725",
        pattern: "^\\/?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/partytown/src/index.ts",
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
        index: 10643usize,
        id: "c315bd1a12b74524",
        pattern: "^@?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/libnpmorg/lib/index.js",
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
        index: 12914usize,
        id: "c3cd3d1a135328fe",
        pattern: "^v?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/telemetry/src/system-info.ts",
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
        index: 11800usize,
        id: "40bc6e56d716bcee",
        pattern: "^\\.{0,2}[\\\\/]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-essentials/sources/commands/plugin/import.ts",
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
        index: 10346usize,
        id: "6727700765c7c00b",
        pattern: "^-?[a-z][a-zA-Z0-9_-]*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/tailwindcss/src/utilities.ts",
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
        index: 9233usize,
        id: "030aa8c1fbc73a48",
        pattern: "^(?:__)?cov",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/babel-plugin-jest-hoist/src/index.ts",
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
        index: 11780usize,
        id: "09efdae441d24c97",
        pattern: "^\\.?\\.\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/browser/src/path.ts",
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
        index: 11801usize,
        id: "4579822ea1d45b64",
        pattern: "^\\.{0,2}\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-mixed-requires.js",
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
        index: 12014usize,
        id: "5beb9df0cd9a2e7e",
        pattern: "^\\r?\\n",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/patterns.js",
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
        index: 11820usize,
        id: "7a2ee908ffe2352f",
        pattern: "^\\/?@vite\\/env",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/config.ts",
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
        index: 11819usize,
        id: "aaabcd2f80c758ef",
        pattern: "^\\/?@vite\\/client",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/config.ts",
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
        index: 9307usize,
        id: "4fe40e4fe0eafd2f",
        pattern: "^(?:repeating-)?linear-gradient\\(\\)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-css-data.js",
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
        index: 9259usize,
        id: "ec676abd5bc033d7",
        pattern: "^(?:else-)?if$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/compiler-core/src/transforms/vSlot.ts",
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
        index: 9089usize,
        id: "f264f95898a2c677",
        pattern: "^(?:Arrow)?FunctionExpression$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/array-callback-return.js",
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
        index: 11863usize,
        id: "ef639ed72b8cffea",
        pattern: "^\\??prettify\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
        index: 12015usize,
        id: "d01f5a5a43483603",
        pattern: "^\\r?\\n\\r?\\n",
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
        index: 10563usize,
        id: "9cfced889799b564",
        pattern: "^<'([a-z-]+)'>$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-css-data.js",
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
        index: 10571usize,
        id: "d2c71b2dbe5e2b72",
        pattern: "^<([a-z-]+)>$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-css-data.js",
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
        index: 10572usize,
        id: "97a5bfb796145303",
        pattern: "^<([a-z-]+)>[#?*+]*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-css-data.js",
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
        index: 10544usize,
        id: "f52202177295067b",
        pattern: "^::ffff:([0-9a-f]{1,4}):([0-9a-f]{1,4})$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/helpers/shouldBypassProxy.js",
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
        index: 10500usize,
        id: "f656899f57bf324e",
        pattern: "^0[xX][0-9a-fA-F]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/helpers/shouldBypassProxy.js",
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
        index: 10656usize,
        id: "4ff6e42f0a850063",
        pattern: "^@[a-z_$][a-z_$@0-9]*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
        index: 10499usize,
        id: "28189703d3fb0d52",
        pattern: "^0[0-9]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/helpers/shouldBypassProxy.js",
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
        index: 10502usize,
        id: "516e2ba77f321f5d",
        pattern: "^0b[01]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lodash.js",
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
        index: 10505usize,
        id: "643c0ab5b349befd",
        pattern: "^0o[0-7]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lodash.js",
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
    fn setup_rust_6f6b39b0222b7c3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6F6B39B0222B7C3E, GROUP_NAME, "count_rust_0_1_6f6b39b0222b7c3e")]
    #[bench::empty(args = (0usize), setup = setup_rust_6f6b39b0222b7c3e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6f6b39b0222b7c3e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6f6b39b0222b7c3e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6f6b39b0222b7c3e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6f6b39b0222b7c3e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6f6b39b0222b7c3e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6f6b39b0222b7c3e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6f6b39b0222b7c3e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6f6b39b0222b7c3e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6f6b39b0222b7c3e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6f6b39b0222b7c3e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6f6b39b0222b7c3e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6f6b39b0222b7c3e)]
    fn rust_6f6b39b0222b7c3e(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6f6b39b0222b7c3e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6f6b39b0222b7c3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6F6B39B0222B7C3E,
        GROUP_NAME,
        "count_rust_0_1_6f6b39b0222b7c3e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6f6b39b0222b7c3e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6f6b39b0222b7c3e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6f6b39b0222b7c3e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6f6b39b0222b7c3e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6f6b39b0222b7c3e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6f6b39b0222b7c3e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6f6b39b0222b7c3e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6f6b39b0222b7c3e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6f6b39b0222b7c3e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6f6b39b0222b7c3e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6f6b39b0222b7c3e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6f6b39b0222b7c3e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6f6b39b0222b7c3e)]
    fn reference_6f6b39b0222b7c3e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6f6b39b0222b7c3e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8ffd03964a709390(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8FFD03964A709390,
        GROUP_NAME,
        "count_rust_pattern_8ffd03964a709390"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8ffd03964a709390)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8ffd03964a709390)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8ffd03964a709390)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8ffd03964a709390)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8ffd03964a709390)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8ffd03964a709390)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8ffd03964a709390)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8ffd03964a709390)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8ffd03964a709390)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8ffd03964a709390)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8ffd03964a709390)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8ffd03964a709390)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8ffd03964a709390)]
    fn rust_8ffd03964a709390(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8ffd03964a709390"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8ffd03964a709390(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8FFD03964A709390,
        GROUP_NAME,
        "count_rust_pattern_8ffd03964a709390"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8ffd03964a709390)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8ffd03964a709390)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8ffd03964a709390)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8ffd03964a709390)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8ffd03964a709390)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8ffd03964a709390)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8ffd03964a709390)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8ffd03964a709390)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8ffd03964a709390)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8ffd03964a709390)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8ffd03964a709390)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8ffd03964a709390)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8ffd03964a709390)]
    fn reference_8ffd03964a709390(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8ffd03964a709390"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_28fc495aa0781ca1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_28FC495AA0781CA1,
        GROUP_NAME,
        "count_rust_pattern_28fc495aa0781ca1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_28fc495aa0781ca1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_28fc495aa0781ca1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_28fc495aa0781ca1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_28fc495aa0781ca1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_28fc495aa0781ca1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_28fc495aa0781ca1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_28fc495aa0781ca1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_28fc495aa0781ca1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_28fc495aa0781ca1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_28fc495aa0781ca1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_28fc495aa0781ca1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_28fc495aa0781ca1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_28fc495aa0781ca1)]
    fn rust_28fc495aa0781ca1(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_28fc495aa0781ca1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_28fc495aa0781ca1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_28FC495AA0781CA1,
        GROUP_NAME,
        "count_rust_pattern_28fc495aa0781ca1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_28fc495aa0781ca1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_28fc495aa0781ca1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_28fc495aa0781ca1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_28fc495aa0781ca1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_28fc495aa0781ca1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_28fc495aa0781ca1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_28fc495aa0781ca1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_28fc495aa0781ca1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_28fc495aa0781ca1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_28fc495aa0781ca1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_28fc495aa0781ca1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_28fc495aa0781ca1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_28fc495aa0781ca1)]
    fn reference_28fc495aa0781ca1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_28fc495aa0781ca1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7882acd8f86a1cbe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7882ACD8F86A1CBE,
        GROUP_NAME,
        "count_rust_pattern_7882acd8f86a1cbe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7882acd8f86a1cbe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7882acd8f86a1cbe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7882acd8f86a1cbe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7882acd8f86a1cbe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7882acd8f86a1cbe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7882acd8f86a1cbe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7882acd8f86a1cbe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7882acd8f86a1cbe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7882acd8f86a1cbe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7882acd8f86a1cbe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7882acd8f86a1cbe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7882acd8f86a1cbe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7882acd8f86a1cbe)]
    fn rust_7882acd8f86a1cbe(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7882acd8f86a1cbe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7882acd8f86a1cbe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7882ACD8F86A1CBE,
        GROUP_NAME,
        "count_rust_pattern_7882acd8f86a1cbe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7882acd8f86a1cbe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7882acd8f86a1cbe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7882acd8f86a1cbe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7882acd8f86a1cbe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7882acd8f86a1cbe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7882acd8f86a1cbe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7882acd8f86a1cbe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7882acd8f86a1cbe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7882acd8f86a1cbe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7882acd8f86a1cbe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7882acd8f86a1cbe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7882acd8f86a1cbe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7882acd8f86a1cbe)]
    fn reference_7882acd8f86a1cbe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7882acd8f86a1cbe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_05522eafeaef260b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_05522EAFEAEF260B, GROUP_NAME, "count_rust_a_z_05522eafeaef260b")]
    #[bench::empty(args = (0usize), setup = setup_rust_05522eafeaef260b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_05522eafeaef260b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_05522eafeaef260b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_05522eafeaef260b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_05522eafeaef260b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_05522eafeaef260b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_05522eafeaef260b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_05522eafeaef260b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_05522eafeaef260b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_05522eafeaef260b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_05522eafeaef260b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_05522eafeaef260b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_05522eafeaef260b)]
    fn rust_05522eafeaef260b(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_05522eafeaef260b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_05522eafeaef260b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_05522EAFEAEF260B,
        GROUP_NAME,
        "count_rust_a_z_05522eafeaef260b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_05522eafeaef260b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_05522eafeaef260b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_05522eafeaef260b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_05522eafeaef260b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_05522eafeaef260b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_05522eafeaef260b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_05522eafeaef260b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_05522eafeaef260b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_05522eafeaef260b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_05522eafeaef260b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_05522eafeaef260b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_05522eafeaef260b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_05522eafeaef260b)]
    fn reference_05522eafeaef260b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_05522eafeaef260b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c6a793cd3af51b78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C6A793CD3AF51B78,
        GROUP_NAME,
        "count_rust_pattern_c6a793cd3af51b78"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c6a793cd3af51b78)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c6a793cd3af51b78)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c6a793cd3af51b78)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c6a793cd3af51b78)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c6a793cd3af51b78)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c6a793cd3af51b78)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c6a793cd3af51b78)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c6a793cd3af51b78)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c6a793cd3af51b78)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c6a793cd3af51b78)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c6a793cd3af51b78)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c6a793cd3af51b78)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c6a793cd3af51b78)]
    fn rust_c6a793cd3af51b78(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c6a793cd3af51b78"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c6a793cd3af51b78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C6A793CD3AF51B78,
        GROUP_NAME,
        "count_rust_pattern_c6a793cd3af51b78"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c6a793cd3af51b78)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c6a793cd3af51b78)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c6a793cd3af51b78)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c6a793cd3af51b78)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c6a793cd3af51b78)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c6a793cd3af51b78)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c6a793cd3af51b78)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c6a793cd3af51b78)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c6a793cd3af51b78)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c6a793cd3af51b78)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c6a793cd3af51b78)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c6a793cd3af51b78)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c6a793cd3af51b78)]
    fn reference_c6a793cd3af51b78(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c6a793cd3af51b78"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c5c1627172dea159(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C5C1627172DEA159,
        GROUP_NAME,
        "count_rust_error_e_a_z_c5c1627172dea159"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c5c1627172dea159)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c5c1627172dea159)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c5c1627172dea159)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c5c1627172dea159)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c5c1627172dea159)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c5c1627172dea159)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c5c1627172dea159)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c5c1627172dea159)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c5c1627172dea159)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c5c1627172dea159)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c5c1627172dea159)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c5c1627172dea159)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c5c1627172dea159)]
    fn rust_c5c1627172dea159(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c5c1627172dea159"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c5c1627172dea159(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C5C1627172DEA159,
        GROUP_NAME,
        "count_rust_error_e_a_z_c5c1627172dea159"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c5c1627172dea159)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c5c1627172dea159)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c5c1627172dea159)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c5c1627172dea159)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c5c1627172dea159)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c5c1627172dea159)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c5c1627172dea159)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c5c1627172dea159)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c5c1627172dea159)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c5c1627172dea159)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c5c1627172dea159)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c5c1627172dea159)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c5c1627172dea159)]
    fn reference_c5c1627172dea159(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c5c1627172dea159"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_28b36a4e5799e725(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_28B36A4E5799E725,
        GROUP_NAME,
        "count_rust_pattern_28b36a4e5799e725"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_28b36a4e5799e725)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_28b36a4e5799e725)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_28b36a4e5799e725)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_28b36a4e5799e725)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_28b36a4e5799e725)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_28b36a4e5799e725)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_28b36a4e5799e725)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_28b36a4e5799e725)]
    #[bench::space_run(args = (8usize), setup = setup_rust_28b36a4e5799e725)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_28b36a4e5799e725)]
    #[bench::alternating(args = (10usize), setup = setup_rust_28b36a4e5799e725)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_28b36a4e5799e725)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_28b36a4e5799e725)]
    fn rust_28b36a4e5799e725(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_28b36a4e5799e725"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_28b36a4e5799e725(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_28B36A4E5799E725,
        GROUP_NAME,
        "count_rust_pattern_28b36a4e5799e725"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_28b36a4e5799e725)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_28b36a4e5799e725)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_28b36a4e5799e725)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_28b36a4e5799e725)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_28b36a4e5799e725)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_28b36a4e5799e725)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_28b36a4e5799e725)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_28b36a4e5799e725)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_28b36a4e5799e725)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_28b36a4e5799e725)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_28b36a4e5799e725)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_28b36a4e5799e725)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_28b36a4e5799e725)]
    fn reference_28b36a4e5799e725(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_28b36a4e5799e725"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c315bd1a12b74524(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C315BD1A12B74524,
        GROUP_NAME,
        "count_rust_pattern_c315bd1a12b74524"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c315bd1a12b74524)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c315bd1a12b74524)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c315bd1a12b74524)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c315bd1a12b74524)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c315bd1a12b74524)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c315bd1a12b74524)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c315bd1a12b74524)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c315bd1a12b74524)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c315bd1a12b74524)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c315bd1a12b74524)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c315bd1a12b74524)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c315bd1a12b74524)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c315bd1a12b74524)]
    fn rust_c315bd1a12b74524(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c315bd1a12b74524"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c315bd1a12b74524(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C315BD1A12B74524,
        GROUP_NAME,
        "count_rust_pattern_c315bd1a12b74524"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c315bd1a12b74524)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c315bd1a12b74524)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c315bd1a12b74524)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c315bd1a12b74524)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c315bd1a12b74524)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c315bd1a12b74524)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c315bd1a12b74524)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c315bd1a12b74524)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c315bd1a12b74524)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c315bd1a12b74524)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c315bd1a12b74524)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c315bd1a12b74524)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c315bd1a12b74524)]
    fn reference_c315bd1a12b74524(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c315bd1a12b74524"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c3cd3d1a135328fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C3CD3D1A135328FE, GROUP_NAME, "count_rust_v_c3cd3d1a135328fe")]
    #[bench::empty(args = (0usize), setup = setup_rust_c3cd3d1a135328fe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c3cd3d1a135328fe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c3cd3d1a135328fe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c3cd3d1a135328fe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c3cd3d1a135328fe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c3cd3d1a135328fe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c3cd3d1a135328fe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c3cd3d1a135328fe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c3cd3d1a135328fe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c3cd3d1a135328fe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c3cd3d1a135328fe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c3cd3d1a135328fe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c3cd3d1a135328fe)]
    fn rust_c3cd3d1a135328fe(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c3cd3d1a135328fe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c3cd3d1a135328fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C3CD3D1A135328FE,
        GROUP_NAME,
        "count_rust_v_c3cd3d1a135328fe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c3cd3d1a135328fe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c3cd3d1a135328fe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c3cd3d1a135328fe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c3cd3d1a135328fe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c3cd3d1a135328fe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c3cd3d1a135328fe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c3cd3d1a135328fe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c3cd3d1a135328fe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c3cd3d1a135328fe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c3cd3d1a135328fe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c3cd3d1a135328fe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c3cd3d1a135328fe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c3cd3d1a135328fe)]
    fn reference_c3cd3d1a135328fe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c3cd3d1a135328fe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_40bc6e56d716bcee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_40BC6E56D716BCEE, GROUP_NAME, "count_rust_0_2_40bc6e56d716bcee")]
    #[bench::empty(args = (0usize), setup = setup_rust_40bc6e56d716bcee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_40bc6e56d716bcee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_40bc6e56d716bcee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_40bc6e56d716bcee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_40bc6e56d716bcee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_40bc6e56d716bcee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_40bc6e56d716bcee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_40bc6e56d716bcee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_40bc6e56d716bcee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_40bc6e56d716bcee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_40bc6e56d716bcee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_40bc6e56d716bcee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_40bc6e56d716bcee)]
    fn rust_40bc6e56d716bcee(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_40bc6e56d716bcee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_40bc6e56d716bcee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_40BC6E56D716BCEE,
        GROUP_NAME,
        "count_rust_0_2_40bc6e56d716bcee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_40bc6e56d716bcee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_40bc6e56d716bcee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_40bc6e56d716bcee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_40bc6e56d716bcee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_40bc6e56d716bcee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_40bc6e56d716bcee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_40bc6e56d716bcee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_40bc6e56d716bcee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_40bc6e56d716bcee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_40bc6e56d716bcee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_40bc6e56d716bcee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_40bc6e56d716bcee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_40bc6e56d716bcee)]
    fn reference_40bc6e56d716bcee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_40bc6e56d716bcee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6727700765c7c00b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6727700765C7C00B,
        GROUP_NAME,
        "count_rust_a_z_a_za_6727700765c7c00b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6727700765c7c00b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6727700765c7c00b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6727700765c7c00b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6727700765c7c00b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6727700765c7c00b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6727700765c7c00b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6727700765c7c00b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6727700765c7c00b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6727700765c7c00b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6727700765c7c00b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6727700765c7c00b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6727700765c7c00b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6727700765c7c00b)]
    fn rust_6727700765c7c00b(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6727700765c7c00b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6727700765c7c00b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6727700765C7C00B,
        GROUP_NAME,
        "count_rust_a_z_a_za_6727700765c7c00b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6727700765c7c00b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6727700765c7c00b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6727700765c7c00b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6727700765c7c00b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6727700765c7c00b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6727700765c7c00b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6727700765c7c00b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6727700765c7c00b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6727700765c7c00b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6727700765c7c00b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6727700765c7c00b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6727700765c7c00b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6727700765c7c00b)]
    fn reference_6727700765c7c00b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6727700765c7c00b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_030aa8c1fbc73a48(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_030AA8C1FBC73A48, GROUP_NAME, "count_rust_cov_030aa8c1fbc73a48")]
    #[bench::empty(args = (0usize), setup = setup_rust_030aa8c1fbc73a48)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_030aa8c1fbc73a48)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_030aa8c1fbc73a48)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_030aa8c1fbc73a48)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_030aa8c1fbc73a48)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_030aa8c1fbc73a48)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_030aa8c1fbc73a48)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_030aa8c1fbc73a48)]
    #[bench::space_run(args = (8usize), setup = setup_rust_030aa8c1fbc73a48)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_030aa8c1fbc73a48)]
    #[bench::alternating(args = (10usize), setup = setup_rust_030aa8c1fbc73a48)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_030aa8c1fbc73a48)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_030aa8c1fbc73a48)]
    fn rust_030aa8c1fbc73a48(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_030aa8c1fbc73a48"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_030aa8c1fbc73a48(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_030AA8C1FBC73A48,
        GROUP_NAME,
        "count_rust_cov_030aa8c1fbc73a48"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_030aa8c1fbc73a48)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_030aa8c1fbc73a48)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_030aa8c1fbc73a48)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_030aa8c1fbc73a48)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_030aa8c1fbc73a48)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_030aa8c1fbc73a48)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_030aa8c1fbc73a48)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_030aa8c1fbc73a48)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_030aa8c1fbc73a48)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_030aa8c1fbc73a48)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_030aa8c1fbc73a48)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_030aa8c1fbc73a48)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_030aa8c1fbc73a48)]
    fn reference_030aa8c1fbc73a48(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_030aa8c1fbc73a48"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09efdae441d24c97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_09EFDAE441D24C97,
        GROUP_NAME,
        "count_rust_pattern_09efdae441d24c97"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_09efdae441d24c97)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09efdae441d24c97)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09efdae441d24c97)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09efdae441d24c97)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09efdae441d24c97)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09efdae441d24c97)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09efdae441d24c97)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09efdae441d24c97)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09efdae441d24c97)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09efdae441d24c97)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09efdae441d24c97)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09efdae441d24c97)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09efdae441d24c97)]
    fn rust_09efdae441d24c97(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09efdae441d24c97"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09efdae441d24c97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09EFDAE441D24C97,
        GROUP_NAME,
        "count_rust_pattern_09efdae441d24c97"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09efdae441d24c97)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09efdae441d24c97)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09efdae441d24c97)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09efdae441d24c97)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09efdae441d24c97)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09efdae441d24c97)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09efdae441d24c97)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09efdae441d24c97)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09efdae441d24c97)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09efdae441d24c97)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09efdae441d24c97)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09efdae441d24c97)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09efdae441d24c97)]
    fn reference_09efdae441d24c97(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09efdae441d24c97"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4579822ea1d45b64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4579822EA1D45B64, GROUP_NAME, "count_rust_0_2_4579822ea1d45b64")]
    #[bench::empty(args = (0usize), setup = setup_rust_4579822ea1d45b64)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4579822ea1d45b64)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4579822ea1d45b64)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4579822ea1d45b64)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4579822ea1d45b64)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4579822ea1d45b64)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4579822ea1d45b64)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4579822ea1d45b64)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4579822ea1d45b64)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4579822ea1d45b64)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4579822ea1d45b64)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4579822ea1d45b64)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4579822ea1d45b64)]
    fn rust_4579822ea1d45b64(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4579822ea1d45b64"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4579822ea1d45b64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4579822EA1D45B64,
        GROUP_NAME,
        "count_rust_0_2_4579822ea1d45b64"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4579822ea1d45b64)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4579822ea1d45b64)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4579822ea1d45b64)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4579822ea1d45b64)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4579822ea1d45b64)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4579822ea1d45b64)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4579822ea1d45b64)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4579822ea1d45b64)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4579822ea1d45b64)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4579822ea1d45b64)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4579822ea1d45b64)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4579822ea1d45b64)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4579822ea1d45b64)]
    fn reference_4579822ea1d45b64(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4579822ea1d45b64"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5beb9df0cd9a2e7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5BEB9DF0CD9A2E7E, GROUP_NAME, "count_rust_r_n_5beb9df0cd9a2e7e")]
    #[bench::empty(args = (0usize), setup = setup_rust_5beb9df0cd9a2e7e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5beb9df0cd9a2e7e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5beb9df0cd9a2e7e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5beb9df0cd9a2e7e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5beb9df0cd9a2e7e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5beb9df0cd9a2e7e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5beb9df0cd9a2e7e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5beb9df0cd9a2e7e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5beb9df0cd9a2e7e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5beb9df0cd9a2e7e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5beb9df0cd9a2e7e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5beb9df0cd9a2e7e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5beb9df0cd9a2e7e)]
    fn rust_5beb9df0cd9a2e7e(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5beb9df0cd9a2e7e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5beb9df0cd9a2e7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5BEB9DF0CD9A2E7E,
        GROUP_NAME,
        "count_rust_r_n_5beb9df0cd9a2e7e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5beb9df0cd9a2e7e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5beb9df0cd9a2e7e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5beb9df0cd9a2e7e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5beb9df0cd9a2e7e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5beb9df0cd9a2e7e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5beb9df0cd9a2e7e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5beb9df0cd9a2e7e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5beb9df0cd9a2e7e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5beb9df0cd9a2e7e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5beb9df0cd9a2e7e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5beb9df0cd9a2e7e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5beb9df0cd9a2e7e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5beb9df0cd9a2e7e)]
    fn reference_5beb9df0cd9a2e7e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5beb9df0cd9a2e7e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a2ee908ffe2352f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7A2EE908FFE2352F,
        GROUP_NAME,
        "count_rust_vite_env_7a2ee908ffe2352f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7a2ee908ffe2352f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a2ee908ffe2352f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a2ee908ffe2352f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a2ee908ffe2352f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a2ee908ffe2352f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a2ee908ffe2352f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a2ee908ffe2352f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a2ee908ffe2352f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a2ee908ffe2352f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a2ee908ffe2352f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a2ee908ffe2352f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a2ee908ffe2352f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a2ee908ffe2352f)]
    fn rust_7a2ee908ffe2352f(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a2ee908ffe2352f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a2ee908ffe2352f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A2EE908FFE2352F,
        GROUP_NAME,
        "count_rust_vite_env_7a2ee908ffe2352f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a2ee908ffe2352f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a2ee908ffe2352f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a2ee908ffe2352f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a2ee908ffe2352f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a2ee908ffe2352f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a2ee908ffe2352f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a2ee908ffe2352f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a2ee908ffe2352f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a2ee908ffe2352f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a2ee908ffe2352f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a2ee908ffe2352f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a2ee908ffe2352f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a2ee908ffe2352f)]
    fn reference_7a2ee908ffe2352f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a2ee908ffe2352f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aaabcd2f80c758ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AAABCD2F80C758EF,
        GROUP_NAME,
        "count_rust_vite_client_aaabcd2f80c758ef"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aaabcd2f80c758ef)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aaabcd2f80c758ef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aaabcd2f80c758ef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aaabcd2f80c758ef)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aaabcd2f80c758ef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aaabcd2f80c758ef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aaabcd2f80c758ef)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aaabcd2f80c758ef)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aaabcd2f80c758ef)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aaabcd2f80c758ef)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aaabcd2f80c758ef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aaabcd2f80c758ef)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aaabcd2f80c758ef)]
    fn rust_aaabcd2f80c758ef(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aaabcd2f80c758ef"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aaabcd2f80c758ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AAABCD2F80C758EF,
        GROUP_NAME,
        "count_rust_vite_client_aaabcd2f80c758ef"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aaabcd2f80c758ef)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aaabcd2f80c758ef)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aaabcd2f80c758ef)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aaabcd2f80c758ef)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aaabcd2f80c758ef)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aaabcd2f80c758ef)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aaabcd2f80c758ef)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aaabcd2f80c758ef)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aaabcd2f80c758ef)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aaabcd2f80c758ef)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aaabcd2f80c758ef)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aaabcd2f80c758ef)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aaabcd2f80c758ef)]
    fn reference_aaabcd2f80c758ef(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aaabcd2f80c758ef"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4fe40e4fe0eafd2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4FE40E4FE0EAFD2F,
        GROUP_NAME,
        "count_rust_repeating_linear_gradient_4fe40e4fe0eafd2f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4fe40e4fe0eafd2f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4fe40e4fe0eafd2f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4fe40e4fe0eafd2f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4fe40e4fe0eafd2f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4fe40e4fe0eafd2f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4fe40e4fe0eafd2f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4fe40e4fe0eafd2f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4fe40e4fe0eafd2f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4fe40e4fe0eafd2f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4fe40e4fe0eafd2f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4fe40e4fe0eafd2f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4fe40e4fe0eafd2f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4fe40e4fe0eafd2f)]
    fn rust_4fe40e4fe0eafd2f(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4fe40e4fe0eafd2f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4fe40e4fe0eafd2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4FE40E4FE0EAFD2F,
        GROUP_NAME,
        "count_rust_repeating_linear_gradient_4fe40e4fe0eafd2f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4fe40e4fe0eafd2f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4fe40e4fe0eafd2f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4fe40e4fe0eafd2f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4fe40e4fe0eafd2f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4fe40e4fe0eafd2f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4fe40e4fe0eafd2f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4fe40e4fe0eafd2f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4fe40e4fe0eafd2f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4fe40e4fe0eafd2f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4fe40e4fe0eafd2f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4fe40e4fe0eafd2f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4fe40e4fe0eafd2f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4fe40e4fe0eafd2f)]
    fn reference_4fe40e4fe0eafd2f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4fe40e4fe0eafd2f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec676abd5bc033d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EC676ABD5BC033D7,
        GROUP_NAME,
        "count_rust_else_if_ec676abd5bc033d7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ec676abd5bc033d7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec676abd5bc033d7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec676abd5bc033d7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec676abd5bc033d7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec676abd5bc033d7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec676abd5bc033d7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec676abd5bc033d7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec676abd5bc033d7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec676abd5bc033d7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec676abd5bc033d7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec676abd5bc033d7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec676abd5bc033d7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec676abd5bc033d7)]
    fn rust_ec676abd5bc033d7(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec676abd5bc033d7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec676abd5bc033d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC676ABD5BC033D7,
        GROUP_NAME,
        "count_rust_else_if_ec676abd5bc033d7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec676abd5bc033d7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec676abd5bc033d7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec676abd5bc033d7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec676abd5bc033d7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec676abd5bc033d7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec676abd5bc033d7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec676abd5bc033d7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec676abd5bc033d7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec676abd5bc033d7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec676abd5bc033d7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec676abd5bc033d7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec676abd5bc033d7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec676abd5bc033d7)]
    fn reference_ec676abd5bc033d7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec676abd5bc033d7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f264f95898a2c677(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F264F95898A2C677,
        GROUP_NAME,
        "count_rust_arrow_functionexpression_f264f95898a2c677"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f264f95898a2c677)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f264f95898a2c677)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f264f95898a2c677)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f264f95898a2c677)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f264f95898a2c677)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f264f95898a2c677)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f264f95898a2c677)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f264f95898a2c677)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f264f95898a2c677)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f264f95898a2c677)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f264f95898a2c677)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f264f95898a2c677)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f264f95898a2c677)]
    fn rust_f264f95898a2c677(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f264f95898a2c677"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f264f95898a2c677(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F264F95898A2C677,
        GROUP_NAME,
        "count_rust_arrow_functionexpression_f264f95898a2c677"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f264f95898a2c677)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f264f95898a2c677)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f264f95898a2c677)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f264f95898a2c677)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f264f95898a2c677)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f264f95898a2c677)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f264f95898a2c677)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f264f95898a2c677)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f264f95898a2c677)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f264f95898a2c677)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f264f95898a2c677)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f264f95898a2c677)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f264f95898a2c677)]
    fn reference_f264f95898a2c677(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f264f95898a2c677"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ef639ed72b8cffea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EF639ED72B8CFFEA,
        GROUP_NAME,
        "count_javascript_prettify_b_ef639ed72b8cffea"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ef639ed72b8cffea)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ef639ed72b8cffea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ef639ed72b8cffea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ef639ed72b8cffea)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ef639ed72b8cffea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ef639ed72b8cffea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ef639ed72b8cffea)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ef639ed72b8cffea)]
    #[bench::space_run(args = (8usize), setup = setup_native_ef639ed72b8cffea)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ef639ed72b8cffea)]
    #[bench::alternating(args = (10usize), setup = setup_native_ef639ed72b8cffea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ef639ed72b8cffea)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ef639ed72b8cffea)]
    fn native_ef639ed72b8cffea(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ef639ed72b8cffea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ef639ed72b8cffea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EF639ED72B8CFFEA,
        GROUP_NAME,
        "count_rust_prettify_b_ef639ed72b8cffea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ef639ed72b8cffea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ef639ed72b8cffea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ef639ed72b8cffea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ef639ed72b8cffea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ef639ed72b8cffea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ef639ed72b8cffea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ef639ed72b8cffea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ef639ed72b8cffea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ef639ed72b8cffea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ef639ed72b8cffea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ef639ed72b8cffea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ef639ed72b8cffea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ef639ed72b8cffea)]
    fn rust_ef639ed72b8cffea(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ef639ed72b8cffea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ef639ed72b8cffea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EF639ED72B8CFFEA,
        GROUP_NAME,
        "count_rust_prettify_b_ef639ed72b8cffea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ef639ed72b8cffea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ef639ed72b8cffea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ef639ed72b8cffea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ef639ed72b8cffea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ef639ed72b8cffea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ef639ed72b8cffea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ef639ed72b8cffea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ef639ed72b8cffea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ef639ed72b8cffea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ef639ed72b8cffea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ef639ed72b8cffea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ef639ed72b8cffea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ef639ed72b8cffea)]
    fn reference_ef639ed72b8cffea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ef639ed72b8cffea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d01f5a5a43483603(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D01F5A5A43483603,
        GROUP_NAME,
        "count_rust_r_n_r_n_d01f5a5a43483603"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d01f5a5a43483603)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d01f5a5a43483603)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d01f5a5a43483603)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d01f5a5a43483603)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d01f5a5a43483603)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d01f5a5a43483603)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d01f5a5a43483603)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d01f5a5a43483603)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d01f5a5a43483603)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d01f5a5a43483603)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d01f5a5a43483603)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d01f5a5a43483603)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d01f5a5a43483603)]
    fn rust_d01f5a5a43483603(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d01f5a5a43483603"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d01f5a5a43483603(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D01F5A5A43483603,
        GROUP_NAME,
        "count_rust_r_n_r_n_d01f5a5a43483603"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d01f5a5a43483603)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d01f5a5a43483603)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d01f5a5a43483603)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d01f5a5a43483603)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d01f5a5a43483603)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d01f5a5a43483603)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d01f5a5a43483603)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d01f5a5a43483603)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d01f5a5a43483603)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d01f5a5a43483603)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d01f5a5a43483603)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d01f5a5a43483603)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d01f5a5a43483603)]
    fn reference_d01f5a5a43483603(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d01f5a5a43483603"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9cfced889799b564(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9CFCED889799B564, GROUP_NAME, "count_rust_a_z_9cfced889799b564")]
    #[bench::empty(args = (0usize), setup = setup_rust_9cfced889799b564)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9cfced889799b564)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9cfced889799b564)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9cfced889799b564)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9cfced889799b564)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9cfced889799b564)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9cfced889799b564)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9cfced889799b564)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9cfced889799b564)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9cfced889799b564)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9cfced889799b564)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9cfced889799b564)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9cfced889799b564)]
    fn rust_9cfced889799b564(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9cfced889799b564"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9cfced889799b564(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9CFCED889799B564,
        GROUP_NAME,
        "count_rust_a_z_9cfced889799b564"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9cfced889799b564)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9cfced889799b564)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9cfced889799b564)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9cfced889799b564)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9cfced889799b564)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9cfced889799b564)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9cfced889799b564)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9cfced889799b564)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9cfced889799b564)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9cfced889799b564)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9cfced889799b564)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9cfced889799b564)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9cfced889799b564)]
    fn reference_9cfced889799b564(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9cfced889799b564"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d2c71b2dbe5e2b72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D2C71B2DBE5E2B72, GROUP_NAME, "count_rust_a_z_d2c71b2dbe5e2b72")]
    #[bench::empty(args = (0usize), setup = setup_rust_d2c71b2dbe5e2b72)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d2c71b2dbe5e2b72)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d2c71b2dbe5e2b72)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d2c71b2dbe5e2b72)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d2c71b2dbe5e2b72)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d2c71b2dbe5e2b72)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d2c71b2dbe5e2b72)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d2c71b2dbe5e2b72)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d2c71b2dbe5e2b72)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d2c71b2dbe5e2b72)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d2c71b2dbe5e2b72)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d2c71b2dbe5e2b72)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d2c71b2dbe5e2b72)]
    fn rust_d2c71b2dbe5e2b72(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d2c71b2dbe5e2b72"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d2c71b2dbe5e2b72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D2C71B2DBE5E2B72,
        GROUP_NAME,
        "count_rust_a_z_d2c71b2dbe5e2b72"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d2c71b2dbe5e2b72)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d2c71b2dbe5e2b72)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d2c71b2dbe5e2b72)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d2c71b2dbe5e2b72)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d2c71b2dbe5e2b72)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d2c71b2dbe5e2b72)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d2c71b2dbe5e2b72)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d2c71b2dbe5e2b72)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d2c71b2dbe5e2b72)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d2c71b2dbe5e2b72)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d2c71b2dbe5e2b72)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d2c71b2dbe5e2b72)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d2c71b2dbe5e2b72)]
    fn reference_d2c71b2dbe5e2b72(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d2c71b2dbe5e2b72"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_97a5bfb796145303(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_97A5BFB796145303, GROUP_NAME, "count_rust_a_z_97a5bfb796145303")]
    #[bench::empty(args = (0usize), setup = setup_rust_97a5bfb796145303)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_97a5bfb796145303)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_97a5bfb796145303)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_97a5bfb796145303)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_97a5bfb796145303)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_97a5bfb796145303)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_97a5bfb796145303)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_97a5bfb796145303)]
    #[bench::space_run(args = (8usize), setup = setup_rust_97a5bfb796145303)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_97a5bfb796145303)]
    #[bench::alternating(args = (10usize), setup = setup_rust_97a5bfb796145303)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_97a5bfb796145303)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_97a5bfb796145303)]
    fn rust_97a5bfb796145303(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_97a5bfb796145303"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_97a5bfb796145303(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_97A5BFB796145303,
        GROUP_NAME,
        "count_rust_a_z_97a5bfb796145303"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_97a5bfb796145303)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_97a5bfb796145303)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_97a5bfb796145303)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_97a5bfb796145303)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_97a5bfb796145303)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_97a5bfb796145303)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_97a5bfb796145303)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_97a5bfb796145303)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_97a5bfb796145303)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_97a5bfb796145303)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_97a5bfb796145303)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_97a5bfb796145303)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_97a5bfb796145303)]
    fn reference_97a5bfb796145303(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_97a5bfb796145303"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f52202177295067b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F52202177295067B,
        GROUP_NAME,
        "count_rust_ffff_0_9a_f_f52202177295067b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f52202177295067b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f52202177295067b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f52202177295067b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f52202177295067b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f52202177295067b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f52202177295067b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f52202177295067b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f52202177295067b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f52202177295067b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f52202177295067b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f52202177295067b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f52202177295067b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f52202177295067b)]
    fn rust_f52202177295067b(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f52202177295067b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f52202177295067b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F52202177295067B,
        GROUP_NAME,
        "count_rust_ffff_0_9a_f_f52202177295067b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f52202177295067b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f52202177295067b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f52202177295067b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f52202177295067b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f52202177295067b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f52202177295067b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f52202177295067b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f52202177295067b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f52202177295067b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f52202177295067b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f52202177295067b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f52202177295067b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f52202177295067b)]
    fn reference_f52202177295067b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f52202177295067b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f656899f57bf324e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F656899F57BF324E,
        GROUP_NAME,
        "count_rust_0_xx_0_9a_f656899f57bf324e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f656899f57bf324e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f656899f57bf324e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f656899f57bf324e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f656899f57bf324e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f656899f57bf324e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f656899f57bf324e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f656899f57bf324e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f656899f57bf324e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f656899f57bf324e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f656899f57bf324e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f656899f57bf324e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f656899f57bf324e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f656899f57bf324e)]
    fn rust_f656899f57bf324e(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f656899f57bf324e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f656899f57bf324e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F656899F57BF324E,
        GROUP_NAME,
        "count_rust_0_xx_0_9a_f656899f57bf324e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f656899f57bf324e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f656899f57bf324e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f656899f57bf324e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f656899f57bf324e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f656899f57bf324e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f656899f57bf324e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f656899f57bf324e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f656899f57bf324e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f656899f57bf324e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f656899f57bf324e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f656899f57bf324e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f656899f57bf324e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f656899f57bf324e)]
    fn reference_f656899f57bf324e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f656899f57bf324e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4ff6e42f0a850063(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4FF6E42F0A850063,
        GROUP_NAME,
        "count_rust_a_z_a_z_4ff6e42f0a850063"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4ff6e42f0a850063)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4ff6e42f0a850063)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4ff6e42f0a850063)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4ff6e42f0a850063)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4ff6e42f0a850063)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4ff6e42f0a850063)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4ff6e42f0a850063)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4ff6e42f0a850063)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4ff6e42f0a850063)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4ff6e42f0a850063)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4ff6e42f0a850063)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4ff6e42f0a850063)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4ff6e42f0a850063)]
    fn rust_4ff6e42f0a850063(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4ff6e42f0a850063"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4ff6e42f0a850063(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4FF6E42F0A850063,
        GROUP_NAME,
        "count_rust_a_z_a_z_4ff6e42f0a850063"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4ff6e42f0a850063)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4ff6e42f0a850063)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4ff6e42f0a850063)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4ff6e42f0a850063)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4ff6e42f0a850063)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4ff6e42f0a850063)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4ff6e42f0a850063)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4ff6e42f0a850063)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4ff6e42f0a850063)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4ff6e42f0a850063)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4ff6e42f0a850063)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4ff6e42f0a850063)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4ff6e42f0a850063)]
    fn reference_4ff6e42f0a850063(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4ff6e42f0a850063"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_28189703d3fb0d52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_28189703D3FB0D52, GROUP_NAME, "count_rust_0_0_9_28189703d3fb0d52")]
    #[bench::empty(args = (0usize), setup = setup_rust_28189703d3fb0d52)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_28189703d3fb0d52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_28189703d3fb0d52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_28189703d3fb0d52)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_28189703d3fb0d52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_28189703d3fb0d52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_28189703d3fb0d52)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_28189703d3fb0d52)]
    #[bench::space_run(args = (8usize), setup = setup_rust_28189703d3fb0d52)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_28189703d3fb0d52)]
    #[bench::alternating(args = (10usize), setup = setup_rust_28189703d3fb0d52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_28189703d3fb0d52)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_28189703d3fb0d52)]
    fn rust_28189703d3fb0d52(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_28189703d3fb0d52"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_28189703d3fb0d52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_28189703D3FB0D52,
        GROUP_NAME,
        "count_rust_0_0_9_28189703d3fb0d52"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_28189703d3fb0d52)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_28189703d3fb0d52)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_28189703d3fb0d52)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_28189703d3fb0d52)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_28189703d3fb0d52)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_28189703d3fb0d52)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_28189703d3fb0d52)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_28189703d3fb0d52)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_28189703d3fb0d52)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_28189703d3fb0d52)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_28189703d3fb0d52)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_28189703d3fb0d52)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_28189703d3fb0d52)]
    fn reference_28189703d3fb0d52(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_28189703d3fb0d52"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_516e2ba77f321f5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_516E2BA77F321F5D, GROUP_NAME, "count_rust_0b_01_516e2ba77f321f5d")]
    #[bench::empty(args = (0usize), setup = setup_rust_516e2ba77f321f5d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_516e2ba77f321f5d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_516e2ba77f321f5d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_516e2ba77f321f5d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_516e2ba77f321f5d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_516e2ba77f321f5d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_516e2ba77f321f5d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_516e2ba77f321f5d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_516e2ba77f321f5d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_516e2ba77f321f5d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_516e2ba77f321f5d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_516e2ba77f321f5d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_516e2ba77f321f5d)]
    fn rust_516e2ba77f321f5d(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_516e2ba77f321f5d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_516e2ba77f321f5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_516E2BA77F321F5D,
        GROUP_NAME,
        "count_rust_0b_01_516e2ba77f321f5d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_516e2ba77f321f5d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_516e2ba77f321f5d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_516e2ba77f321f5d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_516e2ba77f321f5d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_516e2ba77f321f5d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_516e2ba77f321f5d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_516e2ba77f321f5d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_516e2ba77f321f5d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_516e2ba77f321f5d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_516e2ba77f321f5d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_516e2ba77f321f5d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_516e2ba77f321f5d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_516e2ba77f321f5d)]
    fn reference_516e2ba77f321f5d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_516e2ba77f321f5d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_643c0ab5b349befd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_643C0AB5B349BEFD,
        GROUP_NAME,
        "count_rust_0o_0_7_643c0ab5b349befd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_643c0ab5b349befd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_643c0ab5b349befd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_643c0ab5b349befd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_643c0ab5b349befd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_643c0ab5b349befd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_643c0ab5b349befd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_643c0ab5b349befd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_643c0ab5b349befd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_643c0ab5b349befd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_643c0ab5b349befd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_643c0ab5b349befd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_643c0ab5b349befd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_643c0ab5b349befd)]
    fn rust_643c0ab5b349befd(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_643c0ab5b349befd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_643c0ab5b349befd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_643C0AB5B349BEFD,
        GROUP_NAME,
        "count_rust_0o_0_7_643c0ab5b349befd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_643c0ab5b349befd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_643c0ab5b349befd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_643c0ab5b349befd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_643c0ab5b349befd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_643c0ab5b349befd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_643c0ab5b349befd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_643c0ab5b349befd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_643c0ab5b349befd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_643c0ab5b349befd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_643c0ab5b349befd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_643c0ab5b349befd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_643c0ab5b349befd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_643c0ab5b349befd)]
    fn reference_643c0ab5b349befd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_643c0ab5b349befd"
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
                criterion::BenchmarkId::new(RUST_6F6B39B0222B7C3E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6f6b39b0222b7c3e(regime);
                    bencher.iter(|| rust_6f6b39b0222b7c3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6F6B39B0222B7C3E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6f6b39b0222b7c3e(regime);
                    bencher.iter(|| reference_6f6b39b0222b7c3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8FFD03964A709390.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8ffd03964a709390(regime);
                    bencher.iter(|| rust_8ffd03964a709390(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8FFD03964A709390.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8ffd03964a709390(regime);
                    bencher.iter(|| reference_8ffd03964a709390(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_28FC495AA0781CA1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_28fc495aa0781ca1(regime);
                    bencher.iter(|| rust_28fc495aa0781ca1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_28FC495AA0781CA1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_28fc495aa0781ca1(regime);
                    bencher.iter(|| reference_28fc495aa0781ca1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7882ACD8F86A1CBE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7882acd8f86a1cbe(regime);
                    bencher.iter(|| rust_7882acd8f86a1cbe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7882ACD8F86A1CBE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7882acd8f86a1cbe(regime);
                    bencher.iter(|| reference_7882acd8f86a1cbe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_05522EAFEAEF260B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_05522eafeaef260b(regime);
                    bencher.iter(|| rust_05522eafeaef260b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_05522EAFEAEF260B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_05522eafeaef260b(regime);
                    bencher.iter(|| reference_05522eafeaef260b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C6A793CD3AF51B78.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c6a793cd3af51b78(regime);
                    bencher.iter(|| rust_c6a793cd3af51b78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C6A793CD3AF51B78.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c6a793cd3af51b78(regime);
                    bencher.iter(|| reference_c6a793cd3af51b78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C5C1627172DEA159.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c5c1627172dea159(regime);
                    bencher.iter(|| rust_c5c1627172dea159(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C5C1627172DEA159.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c5c1627172dea159(regime);
                    bencher.iter(|| reference_c5c1627172dea159(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_28B36A4E5799E725.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_28b36a4e5799e725(regime);
                    bencher.iter(|| rust_28b36a4e5799e725(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_28B36A4E5799E725.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_28b36a4e5799e725(regime);
                    bencher.iter(|| reference_28b36a4e5799e725(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C315BD1A12B74524.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c315bd1a12b74524(regime);
                    bencher.iter(|| rust_c315bd1a12b74524(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C315BD1A12B74524.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c315bd1a12b74524(regime);
                    bencher.iter(|| reference_c315bd1a12b74524(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C3CD3D1A135328FE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c3cd3d1a135328fe(regime);
                    bencher.iter(|| rust_c3cd3d1a135328fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C3CD3D1A135328FE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c3cd3d1a135328fe(regime);
                    bencher.iter(|| reference_c3cd3d1a135328fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_40BC6E56D716BCEE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_40bc6e56d716bcee(regime);
                    bencher.iter(|| rust_40bc6e56d716bcee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_40BC6E56D716BCEE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_40bc6e56d716bcee(regime);
                    bencher.iter(|| reference_40bc6e56d716bcee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6727700765C7C00B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6727700765c7c00b(regime);
                    bencher.iter(|| rust_6727700765c7c00b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6727700765C7C00B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6727700765c7c00b(regime);
                    bencher.iter(|| reference_6727700765c7c00b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_030AA8C1FBC73A48.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_030aa8c1fbc73a48(regime);
                    bencher.iter(|| rust_030aa8c1fbc73a48(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_030AA8C1FBC73A48.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_030aa8c1fbc73a48(regime);
                    bencher.iter(|| reference_030aa8c1fbc73a48(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09EFDAE441D24C97.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09efdae441d24c97(regime);
                    bencher.iter(|| rust_09efdae441d24c97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09EFDAE441D24C97.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09efdae441d24c97(regime);
                    bencher.iter(|| reference_09efdae441d24c97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4579822EA1D45B64.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4579822ea1d45b64(regime);
                    bencher.iter(|| rust_4579822ea1d45b64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4579822EA1D45B64.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4579822ea1d45b64(regime);
                    bencher.iter(|| reference_4579822ea1d45b64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5BEB9DF0CD9A2E7E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5beb9df0cd9a2e7e(regime);
                    bencher.iter(|| rust_5beb9df0cd9a2e7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5BEB9DF0CD9A2E7E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5beb9df0cd9a2e7e(regime);
                    bencher.iter(|| reference_5beb9df0cd9a2e7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A2EE908FFE2352F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a2ee908ffe2352f(regime);
                    bencher.iter(|| rust_7a2ee908ffe2352f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A2EE908FFE2352F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a2ee908ffe2352f(regime);
                    bencher.iter(|| reference_7a2ee908ffe2352f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AAABCD2F80C758EF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aaabcd2f80c758ef(regime);
                    bencher.iter(|| rust_aaabcd2f80c758ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AAABCD2F80C758EF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aaabcd2f80c758ef(regime);
                    bencher.iter(|| reference_aaabcd2f80c758ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4FE40E4FE0EAFD2F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4fe40e4fe0eafd2f(regime);
                    bencher.iter(|| rust_4fe40e4fe0eafd2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4FE40E4FE0EAFD2F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4fe40e4fe0eafd2f(regime);
                    bencher.iter(|| reference_4fe40e4fe0eafd2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC676ABD5BC033D7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec676abd5bc033d7(regime);
                    bencher.iter(|| rust_ec676abd5bc033d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC676ABD5BC033D7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec676abd5bc033d7(regime);
                    bencher.iter(|| reference_ec676abd5bc033d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F264F95898A2C677.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f264f95898a2c677(regime);
                    bencher.iter(|| rust_f264f95898a2c677(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F264F95898A2C677.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f264f95898a2c677(regime);
                    bencher.iter(|| reference_f264f95898a2c677(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EF639ED72B8CFFEA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ef639ed72b8cffea(regime);
                    bencher.iter(|| native_ef639ed72b8cffea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EF639ED72B8CFFEA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ef639ed72b8cffea(regime);
                    bencher.iter(|| rust_ef639ed72b8cffea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EF639ED72B8CFFEA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ef639ed72b8cffea(regime);
                    bencher.iter(|| reference_ef639ed72b8cffea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D01F5A5A43483603.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d01f5a5a43483603(regime);
                    bencher.iter(|| rust_d01f5a5a43483603(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D01F5A5A43483603.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d01f5a5a43483603(regime);
                    bencher.iter(|| reference_d01f5a5a43483603(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9CFCED889799B564.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9cfced889799b564(regime);
                    bencher.iter(|| rust_9cfced889799b564(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9CFCED889799B564.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9cfced889799b564(regime);
                    bencher.iter(|| reference_9cfced889799b564(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D2C71B2DBE5E2B72.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d2c71b2dbe5e2b72(regime);
                    bencher.iter(|| rust_d2c71b2dbe5e2b72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D2C71B2DBE5E2B72.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d2c71b2dbe5e2b72(regime);
                    bencher.iter(|| reference_d2c71b2dbe5e2b72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_97A5BFB796145303.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_97a5bfb796145303(regime);
                    bencher.iter(|| rust_97a5bfb796145303(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_97A5BFB796145303.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_97a5bfb796145303(regime);
                    bencher.iter(|| reference_97a5bfb796145303(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F52202177295067B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f52202177295067b(regime);
                    bencher.iter(|| rust_f52202177295067b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F52202177295067B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f52202177295067b(regime);
                    bencher.iter(|| reference_f52202177295067b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F656899F57BF324E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f656899f57bf324e(regime);
                    bencher.iter(|| rust_f656899f57bf324e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F656899F57BF324E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f656899f57bf324e(regime);
                    bencher.iter(|| reference_f656899f57bf324e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4FF6E42F0A850063.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4ff6e42f0a850063(regime);
                    bencher.iter(|| rust_4ff6e42f0a850063(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4FF6E42F0A850063.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4ff6e42f0a850063(regime);
                    bencher.iter(|| reference_4ff6e42f0a850063(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_28189703D3FB0D52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_28189703d3fb0d52(regime);
                    bencher.iter(|| rust_28189703d3fb0d52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_28189703D3FB0D52.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_28189703d3fb0d52(regime);
                    bencher.iter(|| reference_28189703d3fb0d52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_516E2BA77F321F5D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_516e2ba77f321f5d(regime);
                    bencher.iter(|| rust_516e2ba77f321f5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_516E2BA77F321F5D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_516e2ba77f321f5d(regime);
                    bencher.iter(|| reference_516e2ba77f321f5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_643C0AB5B349BEFD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_643c0ab5b349befd(regime);
                    bencher.iter(|| rust_643c0ab5b349befd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_643C0AB5B349BEFD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_643c0ab5b349befd(regime);
                    bencher.iter(|| reference_643c0ab5b349befd(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_6F6B39B0222B7C3E , REFERENCE_6F6B39B0222B7C3E , RUST_8FFD03964A709390 , REFERENCE_8FFD03964A709390 , RUST_28FC495AA0781CA1 , REFERENCE_28FC495AA0781CA1 , RUST_7882ACD8F86A1CBE , REFERENCE_7882ACD8F86A1CBE , RUST_05522EAFEAEF260B , REFERENCE_05522EAFEAEF260B , RUST_C6A793CD3AF51B78 , REFERENCE_C6A793CD3AF51B78 , RUST_C5C1627172DEA159 , REFERENCE_C5C1627172DEA159 , RUST_28B36A4E5799E725 , REFERENCE_28B36A4E5799E725 , RUST_C315BD1A12B74524 , REFERENCE_C315BD1A12B74524 , RUST_C3CD3D1A135328FE , REFERENCE_C3CD3D1A135328FE , RUST_40BC6E56D716BCEE , REFERENCE_40BC6E56D716BCEE , RUST_6727700765C7C00B , REFERENCE_6727700765C7C00B , RUST_030AA8C1FBC73A48 , REFERENCE_030AA8C1FBC73A48 , RUST_09EFDAE441D24C97 , REFERENCE_09EFDAE441D24C97 , RUST_4579822EA1D45B64 , REFERENCE_4579822EA1D45B64 , RUST_5BEB9DF0CD9A2E7E , REFERENCE_5BEB9DF0CD9A2E7E , RUST_7A2EE908FFE2352F , REFERENCE_7A2EE908FFE2352F , RUST_AAABCD2F80C758EF , REFERENCE_AAABCD2F80C758EF , RUST_4FE40E4FE0EAFD2F , REFERENCE_4FE40E4FE0EAFD2F , RUST_EC676ABD5BC033D7 , REFERENCE_EC676ABD5BC033D7 , RUST_F264F95898A2C677 , REFERENCE_F264F95898A2C677 , NATIVE_EF639ED72B8CFFEA , RUST_EF639ED72B8CFFEA , REFERENCE_EF639ED72B8CFFEA , RUST_D01F5A5A43483603 , REFERENCE_D01F5A5A43483603 , RUST_9CFCED889799B564 , REFERENCE_9CFCED889799B564 , RUST_D2C71B2DBE5E2B72 , REFERENCE_D2C71B2DBE5E2B72 , RUST_97A5BFB796145303 , REFERENCE_97A5BFB796145303 , RUST_F52202177295067B , REFERENCE_F52202177295067B , RUST_F656899F57BF324E , REFERENCE_F656899F57BF324E , RUST_4FF6E42F0A850063 , REFERENCE_4FF6E42F0A850063 , RUST_28189703D3FB0D52 , REFERENCE_28189703D3FB0D52 , RUST_516E2BA77F321F5D , REFERENCE_516E2BA77F321F5D , RUST_643C0AB5B349BEFD , REFERENCE_643C0AB5B349BEFD] , } , } ,);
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
