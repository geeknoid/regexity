//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_assertion_ascii_anchored_002";
regexity::regex!(Native0, "^mock", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^mock", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^file:\\/\\/", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^file:\\/\\/", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^http", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^http", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^WebpackOptions ", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^WebpackOptions ", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^prettier", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^prettier", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^npm-", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^npm-", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^Stats Import fs", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^Stats Import fs", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^Error: ", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^Error: ", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^selector-", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^selector-", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^zipfile:\\/\\/", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^zipfile:\\/\\/", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^node_modules\\/", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^node_modules\\/", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^Merge ", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^Merge ", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^yarn-debug\\.log", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^yarn-debug\\.log", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^out", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^out", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^Update devDependencies", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^Update devDependencies", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^\\/@fs\\/", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^\\/@fs\\/", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^file:", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^file:", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^\\/\\/", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^\\/\\/", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^# ", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^# ", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^--", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^--", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^> ", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^> ", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^\\/", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^\\/", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^\\.", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^\\.", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^\\(", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^\\(", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^\\?", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^\\?", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^\\^", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^\\^", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^\\[", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^\\[", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^\\t", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^\\t", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^\\}", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^\\}", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "^Updated package-lock\\.json",
    dialect = JavaScript
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^Updated package-lock\\.json", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^SIG", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^SIG", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^vite\\/", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^vite\\/", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 12715usize,
        id: "8109519d3f4cd4c7",
        pattern: "^mock",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/babel-plugin-jest-hoist/src/index.ts",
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
        index: 12513usize,
        id: "8c7663feca9d2477",
        pattern: "^file:\\/\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/vite-plugin-fileurl/index.ts",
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
        index: 12570usize,
        id: "93979780cf4dccf1",
        pattern: "^http",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/injected/src/webSocketMock.ts",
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
        index: 10899usize,
        id: "94ce3e8cf7d42d1a",
        pattern: "^WebpackOptions ",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/generate-types-config.js",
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
        index: 12797usize,
        id: "99a3172e55a3d33a",
        pattern: "^prettier",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-doctor/sources/cli.ts",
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
        index: 12743usize,
        id: "9a9fc2b5d1d507d9",
        pattern: "^npm-",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/commands/help-search.js",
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
        index: 10854usize,
        id: "9e9b6ee5d118f590",
        pattern: "^Stats Import fs",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/generate-types-config.js",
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
        index: 10713usize,
        id: "9f8af710f243c037",
        pattern: "^Error: ",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-each/src/bind.ts",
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
        index: 12840usize,
        id: "9fa4d0dfa264f8e7",
        pattern: "^selector-",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-css/parse/parse-value.js",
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
        index: 12960usize,
        id: "a7a43da73c633cf4",
        pattern: "^zipfile:\\/\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/.yarn/sdks/typescript/lib/tsserver.js",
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
        index: 12737usize,
        id: "abf4b8c60b472ffa",
        pattern: "^node_modules\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/utils/tar.js",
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
        index: 10799usize,
        id: "b1ba5e9259d1c0e1",
        pattern: "^Merge ",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/utils/changelog.js",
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
        index: 12958usize,
        id: "b2e33a5c2f57ccdb",
        pattern: "^yarn-debug\\.log",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/create-astro/src/actions/shared.ts",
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
        index: 12771usize,
        id: "ba85ea4ea9ca993b",
        pattern: "^out",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/nodes/materialx/MaterialXNodes.js",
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
        index: 10881usize,
        id: "ba8794f725ad2ce2",
        pattern: "^Update devDependencies",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/utils/changelog.js",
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
        index: 11822usize,
        id: "bf9ca62181fd22fe",
        pattern: "^\\/@fs\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/module-runner/evaluatedModules.ts",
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
        index: 12509usize,
        id: "c0a66060a123f5a7",
        pattern: "^file:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-runtime/src/internals/cjsRequire.ts",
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
        index: 11830usize,
        id: "c24dad1eda1e6f99",
        pattern: "^\\/\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/ajax.js",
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
        index: 8634usize,
        id: "c2acaa1a125e3bd2",
        pattern: "^# ",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/scripts/perf-report/report-collector.js",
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
        index: 10302usize,
        id: "c2ceab1a127b23eb",
        pattern: "^--",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/var/rdoubleDash.js",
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
        index: 10616usize,
        id: "c30f381a12b1f777",
        pattern: "^> ",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/scripts/process-messages/index.js",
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
        index: 11807usize,
        id: "c3752d1a130897f8",
        pattern: "^\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/loaders/LoaderUtils.js",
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
        index: 11776usize,
        id: "c3752e1a130899ab",
        pattern: "^\\.",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/server/webkit/webview/wvBrowser.ts",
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
        index: 11722usize,
        id: "c375341a1308a3dd",
        pattern: "^\\(",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/installing/deps-installer/src/install/tryFastUpdatePatchedDependencies.ts",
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
        index: 11861usize,
        id: "c3753d1a1308b328",
        pattern: "^\\?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/adapters/http.js",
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
        index: 11946usize,
        id: "c3755e1a1308eb3b",
        pattern: "^\\^",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/upgrade/src/actions/install.ts",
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
        index: 11873usize,
        id: "c375611a1308f054",
        pattern: "^\\[",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/yaml.ts",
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
        index: 12290usize,
        id: "c375781a13091769",
        pattern: "^\\t",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/nodes/utils/DebugNode.js",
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
        index: 12338usize,
        id: "c3757f1a1309234e",
        pattern: "^\\}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/keyword-spacing.js",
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
        index: 10883usize,
        id: "c821426506870764",
        pattern: "^Updated package-lock\\.json",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/utils/changelog.js",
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
        index: 10845usize,
        id: "c8407f4e20a49a9e",
        pattern: "^SIG",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/commands/explore.js",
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
        index: 12942usize,
        id: "c8d4efcbb5cf2122",
        pattern: "^vite\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/rolldown.config.ts",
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
    fn setup_rust_8109519d3f4cd4c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8109519D3F4CD4C7, GROUP_NAME, "count_rust_mock_8109519d3f4cd4c7")]
    #[bench::empty(args = (0usize), setup = setup_rust_8109519d3f4cd4c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8109519d3f4cd4c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8109519d3f4cd4c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8109519d3f4cd4c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8109519d3f4cd4c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8109519d3f4cd4c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8109519d3f4cd4c7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8109519d3f4cd4c7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8109519d3f4cd4c7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8109519d3f4cd4c7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8109519d3f4cd4c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8109519d3f4cd4c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8109519d3f4cd4c7)]
    fn rust_8109519d3f4cd4c7(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8109519d3f4cd4c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8109519d3f4cd4c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8109519D3F4CD4C7,
        GROUP_NAME,
        "count_rust_mock_8109519d3f4cd4c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8109519d3f4cd4c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8109519d3f4cd4c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8109519d3f4cd4c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8109519d3f4cd4c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8109519d3f4cd4c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8109519d3f4cd4c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8109519d3f4cd4c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8109519d3f4cd4c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8109519d3f4cd4c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8109519d3f4cd4c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8109519d3f4cd4c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8109519d3f4cd4c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8109519d3f4cd4c7)]
    fn reference_8109519d3f4cd4c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8109519d3f4cd4c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8c7663feca9d2477(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8C7663FECA9D2477, GROUP_NAME, "count_rust_file_8c7663feca9d2477")]
    #[bench::empty(args = (0usize), setup = setup_rust_8c7663feca9d2477)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8c7663feca9d2477)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8c7663feca9d2477)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8c7663feca9d2477)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8c7663feca9d2477)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8c7663feca9d2477)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8c7663feca9d2477)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8c7663feca9d2477)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8c7663feca9d2477)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8c7663feca9d2477)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8c7663feca9d2477)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8c7663feca9d2477)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8c7663feca9d2477)]
    fn rust_8c7663feca9d2477(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8c7663feca9d2477"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8c7663feca9d2477(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8C7663FECA9D2477,
        GROUP_NAME,
        "count_rust_file_8c7663feca9d2477"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8c7663feca9d2477)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8c7663feca9d2477)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8c7663feca9d2477)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8c7663feca9d2477)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8c7663feca9d2477)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8c7663feca9d2477)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8c7663feca9d2477)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8c7663feca9d2477)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8c7663feca9d2477)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8c7663feca9d2477)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8c7663feca9d2477)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8c7663feca9d2477)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8c7663feca9d2477)]
    fn reference_8c7663feca9d2477(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8c7663feca9d2477"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_93979780cf4dccf1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_93979780CF4DCCF1, GROUP_NAME, "count_rust_http_93979780cf4dccf1")]
    #[bench::empty(args = (0usize), setup = setup_rust_93979780cf4dccf1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_93979780cf4dccf1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_93979780cf4dccf1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_93979780cf4dccf1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_93979780cf4dccf1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_93979780cf4dccf1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_93979780cf4dccf1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_93979780cf4dccf1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_93979780cf4dccf1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_93979780cf4dccf1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_93979780cf4dccf1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_93979780cf4dccf1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_93979780cf4dccf1)]
    fn rust_93979780cf4dccf1(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_93979780cf4dccf1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_93979780cf4dccf1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_93979780CF4DCCF1,
        GROUP_NAME,
        "count_rust_http_93979780cf4dccf1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_93979780cf4dccf1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_93979780cf4dccf1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_93979780cf4dccf1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_93979780cf4dccf1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_93979780cf4dccf1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_93979780cf4dccf1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_93979780cf4dccf1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_93979780cf4dccf1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_93979780cf4dccf1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_93979780cf4dccf1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_93979780cf4dccf1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_93979780cf4dccf1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_93979780cf4dccf1)]
    fn reference_93979780cf4dccf1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_93979780cf4dccf1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_94ce3e8cf7d42d1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_94CE3E8CF7D42D1A,
        GROUP_NAME,
        "count_rust_webpackoptions_94ce3e8cf7d42d1a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_94ce3e8cf7d42d1a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_94ce3e8cf7d42d1a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_94ce3e8cf7d42d1a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_94ce3e8cf7d42d1a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_94ce3e8cf7d42d1a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_94ce3e8cf7d42d1a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_94ce3e8cf7d42d1a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_94ce3e8cf7d42d1a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_94ce3e8cf7d42d1a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_94ce3e8cf7d42d1a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_94ce3e8cf7d42d1a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_94ce3e8cf7d42d1a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_94ce3e8cf7d42d1a)]
    fn rust_94ce3e8cf7d42d1a(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_94ce3e8cf7d42d1a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_94ce3e8cf7d42d1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_94CE3E8CF7D42D1A,
        GROUP_NAME,
        "count_rust_webpackoptions_94ce3e8cf7d42d1a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_94ce3e8cf7d42d1a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_94ce3e8cf7d42d1a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_94ce3e8cf7d42d1a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_94ce3e8cf7d42d1a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_94ce3e8cf7d42d1a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_94ce3e8cf7d42d1a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_94ce3e8cf7d42d1a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_94ce3e8cf7d42d1a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_94ce3e8cf7d42d1a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_94ce3e8cf7d42d1a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_94ce3e8cf7d42d1a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_94ce3e8cf7d42d1a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_94ce3e8cf7d42d1a)]
    fn reference_94ce3e8cf7d42d1a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_94ce3e8cf7d42d1a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_99a3172e55a3d33a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_99A3172E55A3D33A,
        GROUP_NAME,
        "count_rust_prettier_99a3172e55a3d33a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_99a3172e55a3d33a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_99a3172e55a3d33a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_99a3172e55a3d33a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_99a3172e55a3d33a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_99a3172e55a3d33a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_99a3172e55a3d33a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_99a3172e55a3d33a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_99a3172e55a3d33a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_99a3172e55a3d33a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_99a3172e55a3d33a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_99a3172e55a3d33a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_99a3172e55a3d33a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_99a3172e55a3d33a)]
    fn rust_99a3172e55a3d33a(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_99a3172e55a3d33a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_99a3172e55a3d33a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_99A3172E55A3D33A,
        GROUP_NAME,
        "count_rust_prettier_99a3172e55a3d33a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_99a3172e55a3d33a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_99a3172e55a3d33a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_99a3172e55a3d33a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_99a3172e55a3d33a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_99a3172e55a3d33a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_99a3172e55a3d33a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_99a3172e55a3d33a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_99a3172e55a3d33a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_99a3172e55a3d33a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_99a3172e55a3d33a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_99a3172e55a3d33a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_99a3172e55a3d33a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_99a3172e55a3d33a)]
    fn reference_99a3172e55a3d33a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_99a3172e55a3d33a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9a9fc2b5d1d507d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9A9FC2B5D1D507D9, GROUP_NAME, "count_rust_npm_9a9fc2b5d1d507d9")]
    #[bench::empty(args = (0usize), setup = setup_rust_9a9fc2b5d1d507d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9a9fc2b5d1d507d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9a9fc2b5d1d507d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9a9fc2b5d1d507d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9a9fc2b5d1d507d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9a9fc2b5d1d507d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9a9fc2b5d1d507d9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9a9fc2b5d1d507d9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9a9fc2b5d1d507d9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9a9fc2b5d1d507d9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9a9fc2b5d1d507d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9a9fc2b5d1d507d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9a9fc2b5d1d507d9)]
    fn rust_9a9fc2b5d1d507d9(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9a9fc2b5d1d507d9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9a9fc2b5d1d507d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9A9FC2B5D1D507D9,
        GROUP_NAME,
        "count_rust_npm_9a9fc2b5d1d507d9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9a9fc2b5d1d507d9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9a9fc2b5d1d507d9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9a9fc2b5d1d507d9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9a9fc2b5d1d507d9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9a9fc2b5d1d507d9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9a9fc2b5d1d507d9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9a9fc2b5d1d507d9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9a9fc2b5d1d507d9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9a9fc2b5d1d507d9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9a9fc2b5d1d507d9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9a9fc2b5d1d507d9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9a9fc2b5d1d507d9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9a9fc2b5d1d507d9)]
    fn reference_9a9fc2b5d1d507d9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9a9fc2b5d1d507d9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9e9b6ee5d118f590(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9E9B6EE5D118F590,
        GROUP_NAME,
        "count_rust_stats_import_fs_9e9b6ee5d118f590"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9e9b6ee5d118f590)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9e9b6ee5d118f590)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9e9b6ee5d118f590)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9e9b6ee5d118f590)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9e9b6ee5d118f590)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9e9b6ee5d118f590)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9e9b6ee5d118f590)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9e9b6ee5d118f590)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9e9b6ee5d118f590)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9e9b6ee5d118f590)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9e9b6ee5d118f590)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9e9b6ee5d118f590)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9e9b6ee5d118f590)]
    fn rust_9e9b6ee5d118f590(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9e9b6ee5d118f590"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9e9b6ee5d118f590(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9E9B6EE5D118F590,
        GROUP_NAME,
        "count_rust_stats_import_fs_9e9b6ee5d118f590"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9e9b6ee5d118f590)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9e9b6ee5d118f590)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9e9b6ee5d118f590)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9e9b6ee5d118f590)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9e9b6ee5d118f590)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9e9b6ee5d118f590)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9e9b6ee5d118f590)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9e9b6ee5d118f590)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9e9b6ee5d118f590)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9e9b6ee5d118f590)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9e9b6ee5d118f590)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9e9b6ee5d118f590)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9e9b6ee5d118f590)]
    fn reference_9e9b6ee5d118f590(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9e9b6ee5d118f590"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9f8af710f243c037(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9F8AF710F243C037, GROUP_NAME, "count_rust_error_9f8af710f243c037")]
    #[bench::empty(args = (0usize), setup = setup_rust_9f8af710f243c037)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9f8af710f243c037)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9f8af710f243c037)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9f8af710f243c037)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9f8af710f243c037)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9f8af710f243c037)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9f8af710f243c037)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9f8af710f243c037)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9f8af710f243c037)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9f8af710f243c037)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9f8af710f243c037)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9f8af710f243c037)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9f8af710f243c037)]
    fn rust_9f8af710f243c037(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9f8af710f243c037"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9f8af710f243c037(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9F8AF710F243C037,
        GROUP_NAME,
        "count_rust_error_9f8af710f243c037"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9f8af710f243c037)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9f8af710f243c037)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9f8af710f243c037)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9f8af710f243c037)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9f8af710f243c037)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9f8af710f243c037)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9f8af710f243c037)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9f8af710f243c037)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9f8af710f243c037)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9f8af710f243c037)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9f8af710f243c037)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9f8af710f243c037)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9f8af710f243c037)]
    fn reference_9f8af710f243c037(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9f8af710f243c037"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9fa4d0dfa264f8e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9FA4D0DFA264F8E7,
        GROUP_NAME,
        "count_rust_selector_9fa4d0dfa264f8e7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9fa4d0dfa264f8e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9fa4d0dfa264f8e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9fa4d0dfa264f8e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9fa4d0dfa264f8e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9fa4d0dfa264f8e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9fa4d0dfa264f8e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9fa4d0dfa264f8e7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9fa4d0dfa264f8e7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9fa4d0dfa264f8e7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9fa4d0dfa264f8e7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9fa4d0dfa264f8e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9fa4d0dfa264f8e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9fa4d0dfa264f8e7)]
    fn rust_9fa4d0dfa264f8e7(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9fa4d0dfa264f8e7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9fa4d0dfa264f8e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9FA4D0DFA264F8E7,
        GROUP_NAME,
        "count_rust_selector_9fa4d0dfa264f8e7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9fa4d0dfa264f8e7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9fa4d0dfa264f8e7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9fa4d0dfa264f8e7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9fa4d0dfa264f8e7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9fa4d0dfa264f8e7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9fa4d0dfa264f8e7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9fa4d0dfa264f8e7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9fa4d0dfa264f8e7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9fa4d0dfa264f8e7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9fa4d0dfa264f8e7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9fa4d0dfa264f8e7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9fa4d0dfa264f8e7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9fa4d0dfa264f8e7)]
    fn reference_9fa4d0dfa264f8e7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9fa4d0dfa264f8e7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a7a43da73c633cf4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A7A43DA73C633CF4,
        GROUP_NAME,
        "count_rust_zipfile_a7a43da73c633cf4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a7a43da73c633cf4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a7a43da73c633cf4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a7a43da73c633cf4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a7a43da73c633cf4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a7a43da73c633cf4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a7a43da73c633cf4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a7a43da73c633cf4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a7a43da73c633cf4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a7a43da73c633cf4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a7a43da73c633cf4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a7a43da73c633cf4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a7a43da73c633cf4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a7a43da73c633cf4)]
    fn rust_a7a43da73c633cf4(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a7a43da73c633cf4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a7a43da73c633cf4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A7A43DA73C633CF4,
        GROUP_NAME,
        "count_rust_zipfile_a7a43da73c633cf4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a7a43da73c633cf4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a7a43da73c633cf4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a7a43da73c633cf4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a7a43da73c633cf4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a7a43da73c633cf4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a7a43da73c633cf4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a7a43da73c633cf4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a7a43da73c633cf4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a7a43da73c633cf4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a7a43da73c633cf4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a7a43da73c633cf4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a7a43da73c633cf4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a7a43da73c633cf4)]
    fn reference_a7a43da73c633cf4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a7a43da73c633cf4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_abf4b8c60b472ffa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ABF4B8C60B472FFA,
        GROUP_NAME,
        "count_rust_node_modules_abf4b8c60b472ffa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_abf4b8c60b472ffa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_abf4b8c60b472ffa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_abf4b8c60b472ffa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_abf4b8c60b472ffa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_abf4b8c60b472ffa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_abf4b8c60b472ffa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_abf4b8c60b472ffa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_abf4b8c60b472ffa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_abf4b8c60b472ffa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_abf4b8c60b472ffa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_abf4b8c60b472ffa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_abf4b8c60b472ffa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_abf4b8c60b472ffa)]
    fn rust_abf4b8c60b472ffa(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_abf4b8c60b472ffa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_abf4b8c60b472ffa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ABF4B8C60B472FFA,
        GROUP_NAME,
        "count_rust_node_modules_abf4b8c60b472ffa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_abf4b8c60b472ffa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_abf4b8c60b472ffa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_abf4b8c60b472ffa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_abf4b8c60b472ffa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_abf4b8c60b472ffa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_abf4b8c60b472ffa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_abf4b8c60b472ffa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_abf4b8c60b472ffa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_abf4b8c60b472ffa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_abf4b8c60b472ffa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_abf4b8c60b472ffa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_abf4b8c60b472ffa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_abf4b8c60b472ffa)]
    fn reference_abf4b8c60b472ffa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_abf4b8c60b472ffa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b1ba5e9259d1c0e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B1BA5E9259D1C0E1, GROUP_NAME, "count_rust_merge_b1ba5e9259d1c0e1")]
    #[bench::empty(args = (0usize), setup = setup_rust_b1ba5e9259d1c0e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b1ba5e9259d1c0e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b1ba5e9259d1c0e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b1ba5e9259d1c0e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b1ba5e9259d1c0e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b1ba5e9259d1c0e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b1ba5e9259d1c0e1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b1ba5e9259d1c0e1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b1ba5e9259d1c0e1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b1ba5e9259d1c0e1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b1ba5e9259d1c0e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b1ba5e9259d1c0e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b1ba5e9259d1c0e1)]
    fn rust_b1ba5e9259d1c0e1(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b1ba5e9259d1c0e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b1ba5e9259d1c0e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B1BA5E9259D1C0E1,
        GROUP_NAME,
        "count_rust_merge_b1ba5e9259d1c0e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b1ba5e9259d1c0e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b1ba5e9259d1c0e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b1ba5e9259d1c0e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b1ba5e9259d1c0e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b1ba5e9259d1c0e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b1ba5e9259d1c0e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b1ba5e9259d1c0e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b1ba5e9259d1c0e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b1ba5e9259d1c0e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b1ba5e9259d1c0e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b1ba5e9259d1c0e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b1ba5e9259d1c0e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b1ba5e9259d1c0e1)]
    fn reference_b1ba5e9259d1c0e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b1ba5e9259d1c0e1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b2e33a5c2f57ccdb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B2E33A5C2F57CCDB,
        GROUP_NAME,
        "count_rust_yarn_debug_log_b2e33a5c2f57ccdb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b2e33a5c2f57ccdb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b2e33a5c2f57ccdb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b2e33a5c2f57ccdb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b2e33a5c2f57ccdb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b2e33a5c2f57ccdb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b2e33a5c2f57ccdb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b2e33a5c2f57ccdb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b2e33a5c2f57ccdb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b2e33a5c2f57ccdb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b2e33a5c2f57ccdb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b2e33a5c2f57ccdb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b2e33a5c2f57ccdb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b2e33a5c2f57ccdb)]
    fn rust_b2e33a5c2f57ccdb(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b2e33a5c2f57ccdb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b2e33a5c2f57ccdb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B2E33A5C2F57CCDB,
        GROUP_NAME,
        "count_rust_yarn_debug_log_b2e33a5c2f57ccdb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b2e33a5c2f57ccdb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b2e33a5c2f57ccdb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b2e33a5c2f57ccdb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b2e33a5c2f57ccdb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b2e33a5c2f57ccdb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b2e33a5c2f57ccdb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b2e33a5c2f57ccdb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b2e33a5c2f57ccdb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b2e33a5c2f57ccdb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b2e33a5c2f57ccdb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b2e33a5c2f57ccdb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b2e33a5c2f57ccdb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b2e33a5c2f57ccdb)]
    fn reference_b2e33a5c2f57ccdb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b2e33a5c2f57ccdb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ba85ea4ea9ca993b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BA85EA4EA9CA993B, GROUP_NAME, "count_rust_out_ba85ea4ea9ca993b")]
    #[bench::empty(args = (0usize), setup = setup_rust_ba85ea4ea9ca993b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ba85ea4ea9ca993b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ba85ea4ea9ca993b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ba85ea4ea9ca993b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ba85ea4ea9ca993b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ba85ea4ea9ca993b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ba85ea4ea9ca993b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ba85ea4ea9ca993b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ba85ea4ea9ca993b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ba85ea4ea9ca993b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ba85ea4ea9ca993b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ba85ea4ea9ca993b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ba85ea4ea9ca993b)]
    fn rust_ba85ea4ea9ca993b(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ba85ea4ea9ca993b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ba85ea4ea9ca993b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BA85EA4EA9CA993B,
        GROUP_NAME,
        "count_rust_out_ba85ea4ea9ca993b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ba85ea4ea9ca993b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ba85ea4ea9ca993b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ba85ea4ea9ca993b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ba85ea4ea9ca993b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ba85ea4ea9ca993b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ba85ea4ea9ca993b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ba85ea4ea9ca993b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ba85ea4ea9ca993b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ba85ea4ea9ca993b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ba85ea4ea9ca993b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ba85ea4ea9ca993b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ba85ea4ea9ca993b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ba85ea4ea9ca993b)]
    fn reference_ba85ea4ea9ca993b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ba85ea4ea9ca993b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ba8794f725ad2ce2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BA8794F725AD2CE2,
        GROUP_NAME,
        "count_rust_update_devdependencies_ba8794f725ad2ce2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ba8794f725ad2ce2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ba8794f725ad2ce2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ba8794f725ad2ce2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ba8794f725ad2ce2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ba8794f725ad2ce2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ba8794f725ad2ce2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ba8794f725ad2ce2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ba8794f725ad2ce2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ba8794f725ad2ce2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ba8794f725ad2ce2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ba8794f725ad2ce2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ba8794f725ad2ce2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ba8794f725ad2ce2)]
    fn rust_ba8794f725ad2ce2(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ba8794f725ad2ce2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ba8794f725ad2ce2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BA8794F725AD2CE2,
        GROUP_NAME,
        "count_rust_update_devdependencies_ba8794f725ad2ce2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ba8794f725ad2ce2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ba8794f725ad2ce2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ba8794f725ad2ce2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ba8794f725ad2ce2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ba8794f725ad2ce2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ba8794f725ad2ce2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ba8794f725ad2ce2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ba8794f725ad2ce2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ba8794f725ad2ce2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ba8794f725ad2ce2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ba8794f725ad2ce2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ba8794f725ad2ce2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ba8794f725ad2ce2)]
    fn reference_ba8794f725ad2ce2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ba8794f725ad2ce2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bf9ca62181fd22fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BF9CA62181FD22FE, GROUP_NAME, "count_rust_fs_bf9ca62181fd22fe")]
    #[bench::empty(args = (0usize), setup = setup_rust_bf9ca62181fd22fe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bf9ca62181fd22fe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bf9ca62181fd22fe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bf9ca62181fd22fe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bf9ca62181fd22fe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bf9ca62181fd22fe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bf9ca62181fd22fe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bf9ca62181fd22fe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bf9ca62181fd22fe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bf9ca62181fd22fe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bf9ca62181fd22fe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bf9ca62181fd22fe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bf9ca62181fd22fe)]
    fn rust_bf9ca62181fd22fe(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bf9ca62181fd22fe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bf9ca62181fd22fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BF9CA62181FD22FE,
        GROUP_NAME,
        "count_rust_fs_bf9ca62181fd22fe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bf9ca62181fd22fe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bf9ca62181fd22fe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bf9ca62181fd22fe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bf9ca62181fd22fe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bf9ca62181fd22fe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bf9ca62181fd22fe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bf9ca62181fd22fe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bf9ca62181fd22fe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bf9ca62181fd22fe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bf9ca62181fd22fe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bf9ca62181fd22fe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bf9ca62181fd22fe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bf9ca62181fd22fe)]
    fn reference_bf9ca62181fd22fe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bf9ca62181fd22fe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c0a66060a123f5a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C0A66060A123F5A7, GROUP_NAME, "count_rust_file_c0a66060a123f5a7")]
    #[bench::empty(args = (0usize), setup = setup_rust_c0a66060a123f5a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c0a66060a123f5a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c0a66060a123f5a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c0a66060a123f5a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c0a66060a123f5a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c0a66060a123f5a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c0a66060a123f5a7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c0a66060a123f5a7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c0a66060a123f5a7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c0a66060a123f5a7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c0a66060a123f5a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c0a66060a123f5a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c0a66060a123f5a7)]
    fn rust_c0a66060a123f5a7(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c0a66060a123f5a7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c0a66060a123f5a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C0A66060A123F5A7,
        GROUP_NAME,
        "count_rust_file_c0a66060a123f5a7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c0a66060a123f5a7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c0a66060a123f5a7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c0a66060a123f5a7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c0a66060a123f5a7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c0a66060a123f5a7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c0a66060a123f5a7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c0a66060a123f5a7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c0a66060a123f5a7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c0a66060a123f5a7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c0a66060a123f5a7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c0a66060a123f5a7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c0a66060a123f5a7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c0a66060a123f5a7)]
    fn reference_c0a66060a123f5a7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c0a66060a123f5a7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c24dad1eda1e6f99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C24DAD1EDA1E6F99,
        GROUP_NAME,
        "count_rust_pattern_c24dad1eda1e6f99"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c24dad1eda1e6f99)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c24dad1eda1e6f99)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c24dad1eda1e6f99)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c24dad1eda1e6f99)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c24dad1eda1e6f99)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c24dad1eda1e6f99)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c24dad1eda1e6f99)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c24dad1eda1e6f99)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c24dad1eda1e6f99)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c24dad1eda1e6f99)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c24dad1eda1e6f99)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c24dad1eda1e6f99)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c24dad1eda1e6f99)]
    fn rust_c24dad1eda1e6f99(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c24dad1eda1e6f99"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c24dad1eda1e6f99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C24DAD1EDA1E6F99,
        GROUP_NAME,
        "count_rust_pattern_c24dad1eda1e6f99"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c24dad1eda1e6f99)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c24dad1eda1e6f99)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c24dad1eda1e6f99)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c24dad1eda1e6f99)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c24dad1eda1e6f99)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c24dad1eda1e6f99)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c24dad1eda1e6f99)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c24dad1eda1e6f99)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c24dad1eda1e6f99)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c24dad1eda1e6f99)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c24dad1eda1e6f99)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c24dad1eda1e6f99)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c24dad1eda1e6f99)]
    fn reference_c24dad1eda1e6f99(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c24dad1eda1e6f99"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c2acaa1a125e3bd2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C2ACAA1A125E3BD2,
        GROUP_NAME,
        "count_rust_pattern_c2acaa1a125e3bd2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c2acaa1a125e3bd2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c2acaa1a125e3bd2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c2acaa1a125e3bd2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c2acaa1a125e3bd2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c2acaa1a125e3bd2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c2acaa1a125e3bd2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c2acaa1a125e3bd2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c2acaa1a125e3bd2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c2acaa1a125e3bd2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c2acaa1a125e3bd2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c2acaa1a125e3bd2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c2acaa1a125e3bd2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c2acaa1a125e3bd2)]
    fn rust_c2acaa1a125e3bd2(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c2acaa1a125e3bd2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c2acaa1a125e3bd2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C2ACAA1A125E3BD2,
        GROUP_NAME,
        "count_rust_pattern_c2acaa1a125e3bd2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c2acaa1a125e3bd2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c2acaa1a125e3bd2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c2acaa1a125e3bd2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c2acaa1a125e3bd2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c2acaa1a125e3bd2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c2acaa1a125e3bd2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c2acaa1a125e3bd2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c2acaa1a125e3bd2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c2acaa1a125e3bd2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c2acaa1a125e3bd2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c2acaa1a125e3bd2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c2acaa1a125e3bd2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c2acaa1a125e3bd2)]
    fn reference_c2acaa1a125e3bd2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c2acaa1a125e3bd2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c2ceab1a127b23eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C2CEAB1A127B23EB,
        GROUP_NAME,
        "count_rust_pattern_c2ceab1a127b23eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c2ceab1a127b23eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c2ceab1a127b23eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c2ceab1a127b23eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c2ceab1a127b23eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c2ceab1a127b23eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c2ceab1a127b23eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c2ceab1a127b23eb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c2ceab1a127b23eb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c2ceab1a127b23eb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c2ceab1a127b23eb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c2ceab1a127b23eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c2ceab1a127b23eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c2ceab1a127b23eb)]
    fn rust_c2ceab1a127b23eb(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c2ceab1a127b23eb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c2ceab1a127b23eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C2CEAB1A127B23EB,
        GROUP_NAME,
        "count_rust_pattern_c2ceab1a127b23eb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c2ceab1a127b23eb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c2ceab1a127b23eb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c2ceab1a127b23eb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c2ceab1a127b23eb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c2ceab1a127b23eb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c2ceab1a127b23eb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c2ceab1a127b23eb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c2ceab1a127b23eb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c2ceab1a127b23eb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c2ceab1a127b23eb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c2ceab1a127b23eb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c2ceab1a127b23eb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c2ceab1a127b23eb)]
    fn reference_c2ceab1a127b23eb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c2ceab1a127b23eb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c30f381a12b1f777(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C30F381A12B1F777,
        GROUP_NAME,
        "count_rust_pattern_c30f381a12b1f777"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c30f381a12b1f777)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c30f381a12b1f777)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c30f381a12b1f777)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c30f381a12b1f777)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c30f381a12b1f777)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c30f381a12b1f777)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c30f381a12b1f777)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c30f381a12b1f777)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c30f381a12b1f777)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c30f381a12b1f777)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c30f381a12b1f777)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c30f381a12b1f777)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c30f381a12b1f777)]
    fn rust_c30f381a12b1f777(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c30f381a12b1f777"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c30f381a12b1f777(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C30F381A12B1F777,
        GROUP_NAME,
        "count_rust_pattern_c30f381a12b1f777"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c30f381a12b1f777)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c30f381a12b1f777)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c30f381a12b1f777)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c30f381a12b1f777)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c30f381a12b1f777)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c30f381a12b1f777)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c30f381a12b1f777)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c30f381a12b1f777)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c30f381a12b1f777)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c30f381a12b1f777)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c30f381a12b1f777)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c30f381a12b1f777)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c30f381a12b1f777)]
    fn reference_c30f381a12b1f777(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c30f381a12b1f777"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c3752d1a130897f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C3752D1A130897F8,
        GROUP_NAME,
        "count_rust_pattern_c3752d1a130897f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c3752d1a130897f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c3752d1a130897f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c3752d1a130897f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c3752d1a130897f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c3752d1a130897f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c3752d1a130897f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c3752d1a130897f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c3752d1a130897f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c3752d1a130897f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c3752d1a130897f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c3752d1a130897f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c3752d1a130897f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c3752d1a130897f8)]
    fn rust_c3752d1a130897f8(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c3752d1a130897f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c3752d1a130897f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C3752D1A130897F8,
        GROUP_NAME,
        "count_rust_pattern_c3752d1a130897f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c3752d1a130897f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c3752d1a130897f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c3752d1a130897f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c3752d1a130897f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c3752d1a130897f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c3752d1a130897f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c3752d1a130897f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c3752d1a130897f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c3752d1a130897f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c3752d1a130897f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c3752d1a130897f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c3752d1a130897f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c3752d1a130897f8)]
    fn reference_c3752d1a130897f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c3752d1a130897f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c3752e1a130899ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C3752E1A130899AB,
        GROUP_NAME,
        "count_rust_pattern_c3752e1a130899ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c3752e1a130899ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c3752e1a130899ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c3752e1a130899ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c3752e1a130899ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c3752e1a130899ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c3752e1a130899ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c3752e1a130899ab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c3752e1a130899ab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c3752e1a130899ab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c3752e1a130899ab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c3752e1a130899ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c3752e1a130899ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c3752e1a130899ab)]
    fn rust_c3752e1a130899ab(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c3752e1a130899ab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c3752e1a130899ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C3752E1A130899AB,
        GROUP_NAME,
        "count_rust_pattern_c3752e1a130899ab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c3752e1a130899ab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c3752e1a130899ab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c3752e1a130899ab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c3752e1a130899ab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c3752e1a130899ab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c3752e1a130899ab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c3752e1a130899ab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c3752e1a130899ab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c3752e1a130899ab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c3752e1a130899ab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c3752e1a130899ab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c3752e1a130899ab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c3752e1a130899ab)]
    fn reference_c3752e1a130899ab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c3752e1a130899ab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c375341a1308a3dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C375341A1308A3DD,
        GROUP_NAME,
        "count_rust_pattern_c375341a1308a3dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c375341a1308a3dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c375341a1308a3dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c375341a1308a3dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c375341a1308a3dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c375341a1308a3dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c375341a1308a3dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c375341a1308a3dd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c375341a1308a3dd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c375341a1308a3dd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c375341a1308a3dd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c375341a1308a3dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c375341a1308a3dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c375341a1308a3dd)]
    fn rust_c375341a1308a3dd(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c375341a1308a3dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c375341a1308a3dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C375341A1308A3DD,
        GROUP_NAME,
        "count_rust_pattern_c375341a1308a3dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c375341a1308a3dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c375341a1308a3dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c375341a1308a3dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c375341a1308a3dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c375341a1308a3dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c375341a1308a3dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c375341a1308a3dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c375341a1308a3dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c375341a1308a3dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c375341a1308a3dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c375341a1308a3dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c375341a1308a3dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c375341a1308a3dd)]
    fn reference_c375341a1308a3dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c375341a1308a3dd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c3753d1a1308b328(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C3753D1A1308B328,
        GROUP_NAME,
        "count_rust_pattern_c3753d1a1308b328"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c3753d1a1308b328)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c3753d1a1308b328)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c3753d1a1308b328)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c3753d1a1308b328)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c3753d1a1308b328)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c3753d1a1308b328)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c3753d1a1308b328)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c3753d1a1308b328)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c3753d1a1308b328)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c3753d1a1308b328)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c3753d1a1308b328)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c3753d1a1308b328)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c3753d1a1308b328)]
    fn rust_c3753d1a1308b328(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c3753d1a1308b328"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c3753d1a1308b328(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C3753D1A1308B328,
        GROUP_NAME,
        "count_rust_pattern_c3753d1a1308b328"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c3753d1a1308b328)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c3753d1a1308b328)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c3753d1a1308b328)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c3753d1a1308b328)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c3753d1a1308b328)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c3753d1a1308b328)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c3753d1a1308b328)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c3753d1a1308b328)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c3753d1a1308b328)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c3753d1a1308b328)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c3753d1a1308b328)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c3753d1a1308b328)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c3753d1a1308b328)]
    fn reference_c3753d1a1308b328(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c3753d1a1308b328"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c3755e1a1308eb3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C3755E1A1308EB3B,
        GROUP_NAME,
        "count_rust_pattern_c3755e1a1308eb3b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c3755e1a1308eb3b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c3755e1a1308eb3b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c3755e1a1308eb3b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c3755e1a1308eb3b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c3755e1a1308eb3b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c3755e1a1308eb3b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c3755e1a1308eb3b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c3755e1a1308eb3b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c3755e1a1308eb3b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c3755e1a1308eb3b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c3755e1a1308eb3b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c3755e1a1308eb3b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c3755e1a1308eb3b)]
    fn rust_c3755e1a1308eb3b(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c3755e1a1308eb3b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c3755e1a1308eb3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C3755E1A1308EB3B,
        GROUP_NAME,
        "count_rust_pattern_c3755e1a1308eb3b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c3755e1a1308eb3b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c3755e1a1308eb3b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c3755e1a1308eb3b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c3755e1a1308eb3b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c3755e1a1308eb3b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c3755e1a1308eb3b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c3755e1a1308eb3b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c3755e1a1308eb3b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c3755e1a1308eb3b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c3755e1a1308eb3b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c3755e1a1308eb3b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c3755e1a1308eb3b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c3755e1a1308eb3b)]
    fn reference_c3755e1a1308eb3b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c3755e1a1308eb3b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c375611a1308f054(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C375611A1308F054,
        GROUP_NAME,
        "count_rust_pattern_c375611a1308f054"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c375611a1308f054)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c375611a1308f054)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c375611a1308f054)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c375611a1308f054)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c375611a1308f054)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c375611a1308f054)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c375611a1308f054)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c375611a1308f054)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c375611a1308f054)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c375611a1308f054)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c375611a1308f054)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c375611a1308f054)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c375611a1308f054)]
    fn rust_c375611a1308f054(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c375611a1308f054"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c375611a1308f054(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C375611A1308F054,
        GROUP_NAME,
        "count_rust_pattern_c375611a1308f054"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c375611a1308f054)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c375611a1308f054)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c375611a1308f054)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c375611a1308f054)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c375611a1308f054)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c375611a1308f054)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c375611a1308f054)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c375611a1308f054)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c375611a1308f054)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c375611a1308f054)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c375611a1308f054)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c375611a1308f054)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c375611a1308f054)]
    fn reference_c375611a1308f054(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c375611a1308f054"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c375781a13091769(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C375781A13091769, GROUP_NAME, "count_rust_t_c375781a13091769")]
    #[bench::empty(args = (0usize), setup = setup_rust_c375781a13091769)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c375781a13091769)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c375781a13091769)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c375781a13091769)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c375781a13091769)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c375781a13091769)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c375781a13091769)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c375781a13091769)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c375781a13091769)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c375781a13091769)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c375781a13091769)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c375781a13091769)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c375781a13091769)]
    fn rust_c375781a13091769(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c375781a13091769"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c375781a13091769(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C375781A13091769,
        GROUP_NAME,
        "count_rust_t_c375781a13091769"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c375781a13091769)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c375781a13091769)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c375781a13091769)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c375781a13091769)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c375781a13091769)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c375781a13091769)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c375781a13091769)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c375781a13091769)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c375781a13091769)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c375781a13091769)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c375781a13091769)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c375781a13091769)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c375781a13091769)]
    fn reference_c375781a13091769(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c375781a13091769"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c3757f1a1309234e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C3757F1A1309234E,
        GROUP_NAME,
        "count_rust_pattern_c3757f1a1309234e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c3757f1a1309234e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c3757f1a1309234e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c3757f1a1309234e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c3757f1a1309234e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c3757f1a1309234e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c3757f1a1309234e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c3757f1a1309234e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c3757f1a1309234e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c3757f1a1309234e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c3757f1a1309234e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c3757f1a1309234e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c3757f1a1309234e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c3757f1a1309234e)]
    fn rust_c3757f1a1309234e(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c3757f1a1309234e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c3757f1a1309234e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C3757F1A1309234E,
        GROUP_NAME,
        "count_rust_pattern_c3757f1a1309234e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c3757f1a1309234e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c3757f1a1309234e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c3757f1a1309234e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c3757f1a1309234e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c3757f1a1309234e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c3757f1a1309234e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c3757f1a1309234e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c3757f1a1309234e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c3757f1a1309234e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c3757f1a1309234e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c3757f1a1309234e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c3757f1a1309234e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c3757f1a1309234e)]
    fn reference_c3757f1a1309234e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c3757f1a1309234e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c821426506870764(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C821426506870764,
        GROUP_NAME,
        "count_rust_updated_package_lock_json_c821426506870764"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c821426506870764)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c821426506870764)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c821426506870764)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c821426506870764)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c821426506870764)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c821426506870764)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c821426506870764)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c821426506870764)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c821426506870764)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c821426506870764)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c821426506870764)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c821426506870764)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c821426506870764)]
    fn rust_c821426506870764(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c821426506870764"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c821426506870764(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C821426506870764,
        GROUP_NAME,
        "count_rust_updated_package_lock_json_c821426506870764"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c821426506870764)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c821426506870764)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c821426506870764)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c821426506870764)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c821426506870764)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c821426506870764)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c821426506870764)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c821426506870764)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c821426506870764)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c821426506870764)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c821426506870764)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c821426506870764)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c821426506870764)]
    fn reference_c821426506870764(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c821426506870764"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c8407f4e20a49a9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C8407F4E20A49A9E, GROUP_NAME, "count_rust_sig_c8407f4e20a49a9e")]
    #[bench::empty(args = (0usize), setup = setup_rust_c8407f4e20a49a9e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c8407f4e20a49a9e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c8407f4e20a49a9e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c8407f4e20a49a9e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c8407f4e20a49a9e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c8407f4e20a49a9e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c8407f4e20a49a9e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c8407f4e20a49a9e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c8407f4e20a49a9e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c8407f4e20a49a9e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c8407f4e20a49a9e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c8407f4e20a49a9e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c8407f4e20a49a9e)]
    fn rust_c8407f4e20a49a9e(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c8407f4e20a49a9e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c8407f4e20a49a9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C8407F4E20A49A9E,
        GROUP_NAME,
        "count_rust_sig_c8407f4e20a49a9e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c8407f4e20a49a9e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c8407f4e20a49a9e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c8407f4e20a49a9e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c8407f4e20a49a9e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c8407f4e20a49a9e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c8407f4e20a49a9e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c8407f4e20a49a9e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c8407f4e20a49a9e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c8407f4e20a49a9e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c8407f4e20a49a9e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c8407f4e20a49a9e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c8407f4e20a49a9e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c8407f4e20a49a9e)]
    fn reference_c8407f4e20a49a9e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c8407f4e20a49a9e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c8d4efcbb5cf2122(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C8D4EFCBB5CF2122, GROUP_NAME, "count_rust_vite_c8d4efcbb5cf2122")]
    #[bench::empty(args = (0usize), setup = setup_rust_c8d4efcbb5cf2122)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c8d4efcbb5cf2122)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c8d4efcbb5cf2122)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c8d4efcbb5cf2122)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c8d4efcbb5cf2122)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c8d4efcbb5cf2122)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c8d4efcbb5cf2122)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c8d4efcbb5cf2122)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c8d4efcbb5cf2122)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c8d4efcbb5cf2122)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c8d4efcbb5cf2122)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c8d4efcbb5cf2122)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c8d4efcbb5cf2122)]
    fn rust_c8d4efcbb5cf2122(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c8d4efcbb5cf2122"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c8d4efcbb5cf2122(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C8D4EFCBB5CF2122,
        GROUP_NAME,
        "count_rust_vite_c8d4efcbb5cf2122"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c8d4efcbb5cf2122)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c8d4efcbb5cf2122)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c8d4efcbb5cf2122)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c8d4efcbb5cf2122)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c8d4efcbb5cf2122)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c8d4efcbb5cf2122)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c8d4efcbb5cf2122)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c8d4efcbb5cf2122)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c8d4efcbb5cf2122)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c8d4efcbb5cf2122)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c8d4efcbb5cf2122)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c8d4efcbb5cf2122)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c8d4efcbb5cf2122)]
    fn reference_c8d4efcbb5cf2122(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c8d4efcbb5cf2122"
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
                criterion::BenchmarkId::new(RUST_8109519D3F4CD4C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8109519d3f4cd4c7(regime);
                    bencher.iter(|| rust_8109519d3f4cd4c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8109519D3F4CD4C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8109519d3f4cd4c7(regime);
                    bencher.iter(|| reference_8109519d3f4cd4c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8C7663FECA9D2477.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8c7663feca9d2477(regime);
                    bencher.iter(|| rust_8c7663feca9d2477(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8C7663FECA9D2477.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8c7663feca9d2477(regime);
                    bencher.iter(|| reference_8c7663feca9d2477(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_93979780CF4DCCF1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_93979780cf4dccf1(regime);
                    bencher.iter(|| rust_93979780cf4dccf1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_93979780CF4DCCF1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_93979780cf4dccf1(regime);
                    bencher.iter(|| reference_93979780cf4dccf1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_94CE3E8CF7D42D1A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_94ce3e8cf7d42d1a(regime);
                    bencher.iter(|| rust_94ce3e8cf7d42d1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_94CE3E8CF7D42D1A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_94ce3e8cf7d42d1a(regime);
                    bencher.iter(|| reference_94ce3e8cf7d42d1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_99A3172E55A3D33A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_99a3172e55a3d33a(regime);
                    bencher.iter(|| rust_99a3172e55a3d33a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_99A3172E55A3D33A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_99a3172e55a3d33a(regime);
                    bencher.iter(|| reference_99a3172e55a3d33a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9A9FC2B5D1D507D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9a9fc2b5d1d507d9(regime);
                    bencher.iter(|| rust_9a9fc2b5d1d507d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9A9FC2B5D1D507D9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9a9fc2b5d1d507d9(regime);
                    bencher.iter(|| reference_9a9fc2b5d1d507d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9E9B6EE5D118F590.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9e9b6ee5d118f590(regime);
                    bencher.iter(|| rust_9e9b6ee5d118f590(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9E9B6EE5D118F590.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9e9b6ee5d118f590(regime);
                    bencher.iter(|| reference_9e9b6ee5d118f590(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9F8AF710F243C037.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9f8af710f243c037(regime);
                    bencher.iter(|| rust_9f8af710f243c037(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9F8AF710F243C037.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9f8af710f243c037(regime);
                    bencher.iter(|| reference_9f8af710f243c037(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9FA4D0DFA264F8E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9fa4d0dfa264f8e7(regime);
                    bencher.iter(|| rust_9fa4d0dfa264f8e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9FA4D0DFA264F8E7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9fa4d0dfa264f8e7(regime);
                    bencher.iter(|| reference_9fa4d0dfa264f8e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A7A43DA73C633CF4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a7a43da73c633cf4(regime);
                    bencher.iter(|| rust_a7a43da73c633cf4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A7A43DA73C633CF4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a7a43da73c633cf4(regime);
                    bencher.iter(|| reference_a7a43da73c633cf4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ABF4B8C60B472FFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_abf4b8c60b472ffa(regime);
                    bencher.iter(|| rust_abf4b8c60b472ffa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ABF4B8C60B472FFA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_abf4b8c60b472ffa(regime);
                    bencher.iter(|| reference_abf4b8c60b472ffa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B1BA5E9259D1C0E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b1ba5e9259d1c0e1(regime);
                    bencher.iter(|| rust_b1ba5e9259d1c0e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B1BA5E9259D1C0E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b1ba5e9259d1c0e1(regime);
                    bencher.iter(|| reference_b1ba5e9259d1c0e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B2E33A5C2F57CCDB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b2e33a5c2f57ccdb(regime);
                    bencher.iter(|| rust_b2e33a5c2f57ccdb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B2E33A5C2F57CCDB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b2e33a5c2f57ccdb(regime);
                    bencher.iter(|| reference_b2e33a5c2f57ccdb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BA85EA4EA9CA993B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ba85ea4ea9ca993b(regime);
                    bencher.iter(|| rust_ba85ea4ea9ca993b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BA85EA4EA9CA993B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ba85ea4ea9ca993b(regime);
                    bencher.iter(|| reference_ba85ea4ea9ca993b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BA8794F725AD2CE2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ba8794f725ad2ce2(regime);
                    bencher.iter(|| rust_ba8794f725ad2ce2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BA8794F725AD2CE2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ba8794f725ad2ce2(regime);
                    bencher.iter(|| reference_ba8794f725ad2ce2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BF9CA62181FD22FE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bf9ca62181fd22fe(regime);
                    bencher.iter(|| rust_bf9ca62181fd22fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BF9CA62181FD22FE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bf9ca62181fd22fe(regime);
                    bencher.iter(|| reference_bf9ca62181fd22fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C0A66060A123F5A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c0a66060a123f5a7(regime);
                    bencher.iter(|| rust_c0a66060a123f5a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C0A66060A123F5A7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c0a66060a123f5a7(regime);
                    bencher.iter(|| reference_c0a66060a123f5a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C24DAD1EDA1E6F99.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c24dad1eda1e6f99(regime);
                    bencher.iter(|| rust_c24dad1eda1e6f99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C24DAD1EDA1E6F99.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c24dad1eda1e6f99(regime);
                    bencher.iter(|| reference_c24dad1eda1e6f99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C2ACAA1A125E3BD2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c2acaa1a125e3bd2(regime);
                    bencher.iter(|| rust_c2acaa1a125e3bd2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C2ACAA1A125E3BD2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c2acaa1a125e3bd2(regime);
                    bencher.iter(|| reference_c2acaa1a125e3bd2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C2CEAB1A127B23EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c2ceab1a127b23eb(regime);
                    bencher.iter(|| rust_c2ceab1a127b23eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C2CEAB1A127B23EB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c2ceab1a127b23eb(regime);
                    bencher.iter(|| reference_c2ceab1a127b23eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C30F381A12B1F777.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c30f381a12b1f777(regime);
                    bencher.iter(|| rust_c30f381a12b1f777(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C30F381A12B1F777.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c30f381a12b1f777(regime);
                    bencher.iter(|| reference_c30f381a12b1f777(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C3752D1A130897F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c3752d1a130897f8(regime);
                    bencher.iter(|| rust_c3752d1a130897f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C3752D1A130897F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c3752d1a130897f8(regime);
                    bencher.iter(|| reference_c3752d1a130897f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C3752E1A130899AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c3752e1a130899ab(regime);
                    bencher.iter(|| rust_c3752e1a130899ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C3752E1A130899AB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c3752e1a130899ab(regime);
                    bencher.iter(|| reference_c3752e1a130899ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C375341A1308A3DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c375341a1308a3dd(regime);
                    bencher.iter(|| rust_c375341a1308a3dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C375341A1308A3DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c375341a1308a3dd(regime);
                    bencher.iter(|| reference_c375341a1308a3dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C3753D1A1308B328.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c3753d1a1308b328(regime);
                    bencher.iter(|| rust_c3753d1a1308b328(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C3753D1A1308B328.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c3753d1a1308b328(regime);
                    bencher.iter(|| reference_c3753d1a1308b328(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C3755E1A1308EB3B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c3755e1a1308eb3b(regime);
                    bencher.iter(|| rust_c3755e1a1308eb3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C3755E1A1308EB3B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c3755e1a1308eb3b(regime);
                    bencher.iter(|| reference_c3755e1a1308eb3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C375611A1308F054.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c375611a1308f054(regime);
                    bencher.iter(|| rust_c375611a1308f054(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C375611A1308F054.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c375611a1308f054(regime);
                    bencher.iter(|| reference_c375611a1308f054(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C375781A13091769.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c375781a13091769(regime);
                    bencher.iter(|| rust_c375781a13091769(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C375781A13091769.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c375781a13091769(regime);
                    bencher.iter(|| reference_c375781a13091769(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C3757F1A1309234E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c3757f1a1309234e(regime);
                    bencher.iter(|| rust_c3757f1a1309234e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C3757F1A1309234E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c3757f1a1309234e(regime);
                    bencher.iter(|| reference_c3757f1a1309234e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C821426506870764.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c821426506870764(regime);
                    bencher.iter(|| rust_c821426506870764(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C821426506870764.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c821426506870764(regime);
                    bencher.iter(|| reference_c821426506870764(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C8407F4E20A49A9E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c8407f4e20a49a9e(regime);
                    bencher.iter(|| rust_c8407f4e20a49a9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C8407F4E20A49A9E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c8407f4e20a49a9e(regime);
                    bencher.iter(|| reference_c8407f4e20a49a9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C8D4EFCBB5CF2122.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c8d4efcbb5cf2122(regime);
                    bencher.iter(|| rust_c8d4efcbb5cf2122(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C8D4EFCBB5CF2122.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c8d4efcbb5cf2122(regime);
                    bencher.iter(|| reference_c8d4efcbb5cf2122(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_8109519D3F4CD4C7 , REFERENCE_8109519D3F4CD4C7 , RUST_8C7663FECA9D2477 , REFERENCE_8C7663FECA9D2477 , RUST_93979780CF4DCCF1 , REFERENCE_93979780CF4DCCF1 , RUST_94CE3E8CF7D42D1A , REFERENCE_94CE3E8CF7D42D1A , RUST_99A3172E55A3D33A , REFERENCE_99A3172E55A3D33A , RUST_9A9FC2B5D1D507D9 , REFERENCE_9A9FC2B5D1D507D9 , RUST_9E9B6EE5D118F590 , REFERENCE_9E9B6EE5D118F590 , RUST_9F8AF710F243C037 , REFERENCE_9F8AF710F243C037 , RUST_9FA4D0DFA264F8E7 , REFERENCE_9FA4D0DFA264F8E7 , RUST_A7A43DA73C633CF4 , REFERENCE_A7A43DA73C633CF4 , RUST_ABF4B8C60B472FFA , REFERENCE_ABF4B8C60B472FFA , RUST_B1BA5E9259D1C0E1 , REFERENCE_B1BA5E9259D1C0E1 , RUST_B2E33A5C2F57CCDB , REFERENCE_B2E33A5C2F57CCDB , RUST_BA85EA4EA9CA993B , REFERENCE_BA85EA4EA9CA993B , RUST_BA8794F725AD2CE2 , REFERENCE_BA8794F725AD2CE2 , RUST_BF9CA62181FD22FE , REFERENCE_BF9CA62181FD22FE , RUST_C0A66060A123F5A7 , REFERENCE_C0A66060A123F5A7 , RUST_C24DAD1EDA1E6F99 , REFERENCE_C24DAD1EDA1E6F99 , RUST_C2ACAA1A125E3BD2 , REFERENCE_C2ACAA1A125E3BD2 , RUST_C2CEAB1A127B23EB , REFERENCE_C2CEAB1A127B23EB , RUST_C30F381A12B1F777 , REFERENCE_C30F381A12B1F777 , RUST_C3752D1A130897F8 , REFERENCE_C3752D1A130897F8 , RUST_C3752E1A130899AB , REFERENCE_C3752E1A130899AB , RUST_C375341A1308A3DD , REFERENCE_C375341A1308A3DD , RUST_C3753D1A1308B328 , REFERENCE_C3753D1A1308B328 , RUST_C3755E1A1308EB3B , REFERENCE_C3755E1A1308EB3B , RUST_C375611A1308F054 , REFERENCE_C375611A1308F054 , RUST_C375781A13091769 , REFERENCE_C375781A13091769 , RUST_C3757F1A1309234E , REFERENCE_C3757F1A1309234E , RUST_C821426506870764 , REFERENCE_C821426506870764 , RUST_C8407F4E20A49A9E , REFERENCE_C8407F4E20A49A9E , RUST_C8D4EFCBB5CF2122 , REFERENCE_C8D4EFCBB5CF2122] , } , } ,);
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
