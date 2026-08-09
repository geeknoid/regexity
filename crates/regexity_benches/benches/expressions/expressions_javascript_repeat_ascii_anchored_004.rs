//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_repeat_ascii_anchored_004";
regexity::regex!(Native0, "^![a-zA-Z]+$", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^![a-zA-Z]+$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^0[0-7]+$", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^0[0-7]+$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^-[a-z]+-", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^-[a-z]+-", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^file:\\/+", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^file:\\/+", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^YN[0-9]{4}$", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^YN[0-9]{4}$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^p[0-9a-f]{6}$", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^p[0-9a-f]{6}$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^node:*", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^node:*", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^\\n *>[ >]*$", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^\\n *>[ >]*$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^prod(uction)?$", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^prod(uction)?$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^index\\.[cm]?[jt]sx?$", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^index\\.[cm]?[jt]sx?$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^\\[[0-9;]{0,8}m", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^\\[[0-9;]{0,8}m", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^\\.[mc]?ts$", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^\\.[mc]?ts$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^::?([a-z-]+)\\(\\)$", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^::?([a-z-]+)\\(\\)$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^```yaml\\n?", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^```yaml\\n?", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^npm create (?:-- )?", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^npm create (?:-- )?", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^--?", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^--?", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^svelte\\/?", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^svelte\\/?", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^\\/\\*\\*?", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^\\/\\*\\*?", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^\\.\\.\\/?", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^\\.\\.\\/?", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^https?", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^https?", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^0o?", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^0o?", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^npm exec (?:-- )?", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^npm exec (?:-- )?", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^\\/500\\/?$", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^\\/500\\/?$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^https?$", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^https?$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^\\/404\\/?$", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^\\/404\\/?$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^else(?:-if)?$", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^else(?:-if)?$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^\\.\\.?[\\\\/]", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^\\.\\.?[\\\\/]", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^0o?[0-7]+$", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^0o?[0-7]+$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^https?:\\/\\/", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^https?:\\/\\/", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^bind(?:on)?-", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^bind(?:on)?-", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^https?:", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^https?:", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^https?:\\/\\/registry\\.yarnpkg\\.com\\/",
    dialect = JavaScript
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "^https?:\\/\\/registry\\.yarnpkg\\.com\\/",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 8609usize,
        id: "a8f4f2be9b93f267",
        pattern: "^![a-zA-Z]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/1-parse/state/element.js",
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
        index: 10498usize,
        id: "dc8edf143121ca88",
        pattern: "^0[0-7]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/helpers/shouldBypassProxy.js",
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
        index: 10362usize,
        id: "fa35450734a61bca",
        pattern: "^-[a-z]+-",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 12512usize,
        id: "bef395b833130133",
        pattern: "^file:\\/+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/module-runner/evaluatedModules.ts",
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
        index: 10902usize,
        id: "8731d3b523bf55d0",
        pattern: "^YN[0-9]{4}$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-essentials/sources/commands/explain.ts",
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
        index: 12775usize,
        id: "a417eb5df79f5729",
        pattern: "^p[0-9a-f]{6}$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-essentials/sources/commands/explain/peerRequirements.ts",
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
        index: 12735usize,
        id: "0fe56b72cedb34b9",
        pattern: "^node:*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/rolldown.dts.config.ts",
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
        index: 12003usize,
        id: "0baaf42407032501",
        pattern: "^\\n *>[ >]*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-markdown/print/preprocess.js",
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
        index: 12802usize,
        id: "675ec353e8d0b76e",
        pattern: "^prod(uction)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/config/lib/definitions/definitions.js",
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
        index: 12680usize,
        id: "b6ed0ee5c0f36414",
        pattern: "^index\\.[cm]?[jt]sx?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/nativeConfigCompat.ts",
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
        index: 11917usize,
        id: "b614efc80b43e898",
        pattern: "^\\[[0-9;]{0,8}m",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/utils/format.js",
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
        index: 11783usize,
        id: "e60c3e13c9b8a3f7",
        pattern: "^\\.[mc]?ts$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/config/config-loader.js",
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
        index: 10541usize,
        id: "8ac3cebdc6932aa8",
        pattern: "^::?([a-z-]+)\\(\\)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-css-data.js",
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
        index: 12367usize,
        id: "05e2cc49515b17bf",
        pattern: "^```yaml\\n?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/tools/backend/response.ts",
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
        index: 12740usize,
        id: "727191955b0b54a7",
        pattern: "^npm create (?:-- )?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/create-vite/src/index.ts",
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
        index: 10325usize,
        id: "8050914d673de13c",
        pattern: "^--?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-cli/src/run.ts",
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
        index: 12861usize,
        id: "881fe5e57195ac24",
        pattern: "^svelte\\/?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/vitest.config.js",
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
        index: 11828usize,
        id: "88a0695524a5654d",
        pattern: "^\\/\\*\\*?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-docblock/src/index.ts",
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
        index: 11791usize,
        id: "92dbea7897de7145",
        pattern: "^\\.\\.\\/?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-fslib/sources/JailFS.ts",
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
        index: 12625usize,
        id: "a2a1d90ec8d0f0bb",
        pattern: "^https?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/urlMatch.ts",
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
        index: 10503usize,
        id: "aad45e4d7f192181",
        pattern: "^0o?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/config/lib/umask.js",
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
        index: 12741usize,
        id: "c54c1920bd9698a0",
        pattern: "^npm exec (?:-- )?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/create-vite/src/index.ts",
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
        index: 11817usize,
        id: "2950cee822b30489",
        pattern: "^\\/500\\/?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/routing/internal/route-errors.ts",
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
        index: 12626usize,
        id: "29f4731f3b08de2d",
        pattern: "^https?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/app/validate-headers.ts",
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
        index: 11816usize,
        id: "ab08fd73d167c4e2",
        pattern: "^\\/404\\/?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/routing/internal/astro-designed-error-pages.ts",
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
        index: 12486usize,
        id: "cab84f78ebf9bb35",
        pattern: "^else(?:-if)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/compiler-core/src/transforms/vSlot.ts",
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
        index: 11788usize,
        id: "7c450832a8c6fd2b",
        pattern: "^\\.\\.?[\\\\/]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/NormalModuleFactory.js",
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
        index: 10504usize,
        id: "ee6864ecc57b012e",
        pattern: "^0o?[0-7]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/config/lib/umask.js",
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
        index: 12656usize,
        id: "0af219e5fbf63203",
        pattern: "^https?:\\/\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/urlMatch.ts",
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
        index: 12398usize,
        id: "1966f259a6538be9",
        pattern: "^bind(?:on)?-",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-html/embed/angular-attributes.js",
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
        index: 12627usize,
        id: "29f4551f3b08ab33",
        pattern: "^https?:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-essentials/sources/commands/plugin/check.ts",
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
        index: 12667usize,
        id: "4bc9ed47022b6ce0",
        pattern: "^https?:\\/\\/registry\\.yarnpkg\\.com\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/arborist/lib/shrinkwrap.js",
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
    fn setup_rust_a8f4f2be9b93f267(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A8F4F2BE9B93F267,
        GROUP_NAME,
        "count_rust_a_za_z_a8f4f2be9b93f267"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a8f4f2be9b93f267)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a8f4f2be9b93f267)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a8f4f2be9b93f267)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a8f4f2be9b93f267)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a8f4f2be9b93f267)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a8f4f2be9b93f267)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a8f4f2be9b93f267)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a8f4f2be9b93f267)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a8f4f2be9b93f267)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a8f4f2be9b93f267)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a8f4f2be9b93f267)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a8f4f2be9b93f267)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a8f4f2be9b93f267)]
    fn rust_a8f4f2be9b93f267(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a8f4f2be9b93f267"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a8f4f2be9b93f267(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A8F4F2BE9B93F267,
        GROUP_NAME,
        "count_rust_a_za_z_a8f4f2be9b93f267"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a8f4f2be9b93f267)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a8f4f2be9b93f267)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a8f4f2be9b93f267)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a8f4f2be9b93f267)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a8f4f2be9b93f267)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a8f4f2be9b93f267)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a8f4f2be9b93f267)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a8f4f2be9b93f267)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a8f4f2be9b93f267)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a8f4f2be9b93f267)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a8f4f2be9b93f267)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a8f4f2be9b93f267)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a8f4f2be9b93f267)]
    fn reference_a8f4f2be9b93f267(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a8f4f2be9b93f267"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dc8edf143121ca88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DC8EDF143121CA88, GROUP_NAME, "count_rust_0_0_7_dc8edf143121ca88")]
    #[bench::empty(args = (0usize), setup = setup_rust_dc8edf143121ca88)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dc8edf143121ca88)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dc8edf143121ca88)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dc8edf143121ca88)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dc8edf143121ca88)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dc8edf143121ca88)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dc8edf143121ca88)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dc8edf143121ca88)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dc8edf143121ca88)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dc8edf143121ca88)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dc8edf143121ca88)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dc8edf143121ca88)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dc8edf143121ca88)]
    fn rust_dc8edf143121ca88(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dc8edf143121ca88"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dc8edf143121ca88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DC8EDF143121CA88,
        GROUP_NAME,
        "count_rust_0_0_7_dc8edf143121ca88"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dc8edf143121ca88)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dc8edf143121ca88)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dc8edf143121ca88)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dc8edf143121ca88)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dc8edf143121ca88)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dc8edf143121ca88)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dc8edf143121ca88)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dc8edf143121ca88)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dc8edf143121ca88)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dc8edf143121ca88)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dc8edf143121ca88)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dc8edf143121ca88)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dc8edf143121ca88)]
    fn reference_dc8edf143121ca88(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dc8edf143121ca88"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fa35450734a61bca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FA35450734A61BCA, GROUP_NAME, "count_rust_a_z_fa35450734a61bca")]
    #[bench::empty(args = (0usize), setup = setup_rust_fa35450734a61bca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fa35450734a61bca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fa35450734a61bca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fa35450734a61bca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fa35450734a61bca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fa35450734a61bca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fa35450734a61bca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fa35450734a61bca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fa35450734a61bca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fa35450734a61bca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fa35450734a61bca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fa35450734a61bca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fa35450734a61bca)]
    fn rust_fa35450734a61bca(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fa35450734a61bca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa35450734a61bca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA35450734A61BCA,
        GROUP_NAME,
        "count_rust_a_z_fa35450734a61bca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa35450734a61bca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa35450734a61bca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa35450734a61bca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa35450734a61bca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa35450734a61bca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa35450734a61bca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa35450734a61bca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa35450734a61bca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa35450734a61bca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa35450734a61bca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa35450734a61bca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa35450734a61bca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa35450734a61bca)]
    fn reference_fa35450734a61bca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa35450734a61bca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bef395b833130133(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BEF395B833130133, GROUP_NAME, "count_rust_file_bef395b833130133")]
    #[bench::empty(args = (0usize), setup = setup_rust_bef395b833130133)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bef395b833130133)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bef395b833130133)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bef395b833130133)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bef395b833130133)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bef395b833130133)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bef395b833130133)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bef395b833130133)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bef395b833130133)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bef395b833130133)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bef395b833130133)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bef395b833130133)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bef395b833130133)]
    fn rust_bef395b833130133(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bef395b833130133"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bef395b833130133(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BEF395B833130133,
        GROUP_NAME,
        "count_rust_file_bef395b833130133"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bef395b833130133)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bef395b833130133)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bef395b833130133)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bef395b833130133)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bef395b833130133)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bef395b833130133)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bef395b833130133)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bef395b833130133)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bef395b833130133)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bef395b833130133)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bef395b833130133)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bef395b833130133)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bef395b833130133)]
    fn reference_bef395b833130133(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bef395b833130133"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8731d3b523bf55d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8731D3B523BF55D0,
        GROUP_NAME,
        "count_rust_yn_0_9_4_8731d3b523bf55d0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8731d3b523bf55d0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8731d3b523bf55d0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8731d3b523bf55d0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8731d3b523bf55d0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8731d3b523bf55d0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8731d3b523bf55d0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8731d3b523bf55d0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8731d3b523bf55d0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8731d3b523bf55d0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8731d3b523bf55d0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8731d3b523bf55d0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8731d3b523bf55d0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8731d3b523bf55d0)]
    fn rust_8731d3b523bf55d0(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8731d3b523bf55d0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8731d3b523bf55d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8731D3B523BF55D0,
        GROUP_NAME,
        "count_rust_yn_0_9_4_8731d3b523bf55d0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8731d3b523bf55d0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8731d3b523bf55d0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8731d3b523bf55d0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8731d3b523bf55d0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8731d3b523bf55d0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8731d3b523bf55d0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8731d3b523bf55d0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8731d3b523bf55d0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8731d3b523bf55d0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8731d3b523bf55d0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8731d3b523bf55d0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8731d3b523bf55d0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8731d3b523bf55d0)]
    fn reference_8731d3b523bf55d0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8731d3b523bf55d0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a417eb5df79f5729(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A417EB5DF79F5729,
        GROUP_NAME,
        "count_rust_p_0_9a_f_a417eb5df79f5729"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a417eb5df79f5729)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a417eb5df79f5729)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a417eb5df79f5729)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a417eb5df79f5729)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a417eb5df79f5729)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a417eb5df79f5729)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a417eb5df79f5729)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a417eb5df79f5729)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a417eb5df79f5729)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a417eb5df79f5729)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a417eb5df79f5729)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a417eb5df79f5729)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a417eb5df79f5729)]
    fn rust_a417eb5df79f5729(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a417eb5df79f5729"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a417eb5df79f5729(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A417EB5DF79F5729,
        GROUP_NAME,
        "count_rust_p_0_9a_f_a417eb5df79f5729"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a417eb5df79f5729)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a417eb5df79f5729)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a417eb5df79f5729)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a417eb5df79f5729)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a417eb5df79f5729)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a417eb5df79f5729)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a417eb5df79f5729)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a417eb5df79f5729)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a417eb5df79f5729)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a417eb5df79f5729)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a417eb5df79f5729)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a417eb5df79f5729)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a417eb5df79f5729)]
    fn reference_a417eb5df79f5729(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a417eb5df79f5729"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0fe56b72cedb34b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0FE56B72CEDB34B9, GROUP_NAME, "count_rust_node_0fe56b72cedb34b9")]
    #[bench::empty(args = (0usize), setup = setup_rust_0fe56b72cedb34b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0fe56b72cedb34b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0fe56b72cedb34b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0fe56b72cedb34b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0fe56b72cedb34b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0fe56b72cedb34b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0fe56b72cedb34b9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0fe56b72cedb34b9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0fe56b72cedb34b9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0fe56b72cedb34b9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0fe56b72cedb34b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0fe56b72cedb34b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0fe56b72cedb34b9)]
    fn rust_0fe56b72cedb34b9(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0fe56b72cedb34b9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0fe56b72cedb34b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0FE56B72CEDB34B9,
        GROUP_NAME,
        "count_rust_node_0fe56b72cedb34b9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0fe56b72cedb34b9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0fe56b72cedb34b9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0fe56b72cedb34b9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0fe56b72cedb34b9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0fe56b72cedb34b9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0fe56b72cedb34b9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0fe56b72cedb34b9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0fe56b72cedb34b9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0fe56b72cedb34b9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0fe56b72cedb34b9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0fe56b72cedb34b9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0fe56b72cedb34b9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0fe56b72cedb34b9)]
    fn reference_0fe56b72cedb34b9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0fe56b72cedb34b9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0baaf42407032501(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0BAAF42407032501, GROUP_NAME, "count_rust_n_0baaf42407032501")]
    #[bench::empty(args = (0usize), setup = setup_rust_0baaf42407032501)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0baaf42407032501)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0baaf42407032501)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0baaf42407032501)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0baaf42407032501)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0baaf42407032501)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0baaf42407032501)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0baaf42407032501)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0baaf42407032501)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0baaf42407032501)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0baaf42407032501)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0baaf42407032501)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0baaf42407032501)]
    fn rust_0baaf42407032501(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0baaf42407032501"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0baaf42407032501(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0BAAF42407032501,
        GROUP_NAME,
        "count_rust_n_0baaf42407032501"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0baaf42407032501)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0baaf42407032501)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0baaf42407032501)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0baaf42407032501)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0baaf42407032501)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0baaf42407032501)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0baaf42407032501)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0baaf42407032501)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0baaf42407032501)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0baaf42407032501)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0baaf42407032501)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0baaf42407032501)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0baaf42407032501)]
    fn reference_0baaf42407032501(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0baaf42407032501"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_675ec353e8d0b76e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_675EC353E8D0B76E,
        GROUP_NAME,
        "count_rust_prod_uction_675ec353e8d0b76e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_675ec353e8d0b76e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_675ec353e8d0b76e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_675ec353e8d0b76e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_675ec353e8d0b76e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_675ec353e8d0b76e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_675ec353e8d0b76e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_675ec353e8d0b76e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_675ec353e8d0b76e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_675ec353e8d0b76e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_675ec353e8d0b76e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_675ec353e8d0b76e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_675ec353e8d0b76e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_675ec353e8d0b76e)]
    fn rust_675ec353e8d0b76e(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_675ec353e8d0b76e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_675ec353e8d0b76e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_675EC353E8D0B76E,
        GROUP_NAME,
        "count_rust_prod_uction_675ec353e8d0b76e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_675ec353e8d0b76e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_675ec353e8d0b76e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_675ec353e8d0b76e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_675ec353e8d0b76e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_675ec353e8d0b76e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_675ec353e8d0b76e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_675ec353e8d0b76e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_675ec353e8d0b76e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_675ec353e8d0b76e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_675ec353e8d0b76e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_675ec353e8d0b76e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_675ec353e8d0b76e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_675ec353e8d0b76e)]
    fn reference_675ec353e8d0b76e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_675ec353e8d0b76e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b6ed0ee5c0f36414(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B6ED0EE5C0F36414,
        GROUP_NAME,
        "count_rust_index_cm_jt_sx_b6ed0ee5c0f36414"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b6ed0ee5c0f36414)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b6ed0ee5c0f36414)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b6ed0ee5c0f36414)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b6ed0ee5c0f36414)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b6ed0ee5c0f36414)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b6ed0ee5c0f36414)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b6ed0ee5c0f36414)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b6ed0ee5c0f36414)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b6ed0ee5c0f36414)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b6ed0ee5c0f36414)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b6ed0ee5c0f36414)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b6ed0ee5c0f36414)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b6ed0ee5c0f36414)]
    fn rust_b6ed0ee5c0f36414(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b6ed0ee5c0f36414"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b6ed0ee5c0f36414(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B6ED0EE5C0F36414,
        GROUP_NAME,
        "count_rust_index_cm_jt_sx_b6ed0ee5c0f36414"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b6ed0ee5c0f36414)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b6ed0ee5c0f36414)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b6ed0ee5c0f36414)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b6ed0ee5c0f36414)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b6ed0ee5c0f36414)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b6ed0ee5c0f36414)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b6ed0ee5c0f36414)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b6ed0ee5c0f36414)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b6ed0ee5c0f36414)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b6ed0ee5c0f36414)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b6ed0ee5c0f36414)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b6ed0ee5c0f36414)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b6ed0ee5c0f36414)]
    fn reference_b6ed0ee5c0f36414(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b6ed0ee5c0f36414"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b614efc80b43e898(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B614EFC80B43E898,
        GROUP_NAME,
        "count_rust_0_9_0_8_b614efc80b43e898"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b614efc80b43e898)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b614efc80b43e898)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b614efc80b43e898)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b614efc80b43e898)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b614efc80b43e898)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b614efc80b43e898)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b614efc80b43e898)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b614efc80b43e898)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b614efc80b43e898)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b614efc80b43e898)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b614efc80b43e898)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b614efc80b43e898)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b614efc80b43e898)]
    fn rust_b614efc80b43e898(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b614efc80b43e898"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b614efc80b43e898(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B614EFC80B43E898,
        GROUP_NAME,
        "count_rust_0_9_0_8_b614efc80b43e898"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b614efc80b43e898)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b614efc80b43e898)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b614efc80b43e898)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b614efc80b43e898)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b614efc80b43e898)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b614efc80b43e898)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b614efc80b43e898)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b614efc80b43e898)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b614efc80b43e898)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b614efc80b43e898)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b614efc80b43e898)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b614efc80b43e898)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b614efc80b43e898)]
    fn reference_b614efc80b43e898(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b614efc80b43e898"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e60c3e13c9b8a3f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E60C3E13C9B8A3F7, GROUP_NAME, "count_rust_mc_ts_e60c3e13c9b8a3f7")]
    #[bench::empty(args = (0usize), setup = setup_rust_e60c3e13c9b8a3f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e60c3e13c9b8a3f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e60c3e13c9b8a3f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e60c3e13c9b8a3f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e60c3e13c9b8a3f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e60c3e13c9b8a3f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e60c3e13c9b8a3f7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e60c3e13c9b8a3f7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e60c3e13c9b8a3f7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e60c3e13c9b8a3f7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e60c3e13c9b8a3f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e60c3e13c9b8a3f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e60c3e13c9b8a3f7)]
    fn rust_e60c3e13c9b8a3f7(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e60c3e13c9b8a3f7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e60c3e13c9b8a3f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E60C3E13C9B8A3F7,
        GROUP_NAME,
        "count_rust_mc_ts_e60c3e13c9b8a3f7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e60c3e13c9b8a3f7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e60c3e13c9b8a3f7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e60c3e13c9b8a3f7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e60c3e13c9b8a3f7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e60c3e13c9b8a3f7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e60c3e13c9b8a3f7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e60c3e13c9b8a3f7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e60c3e13c9b8a3f7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e60c3e13c9b8a3f7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e60c3e13c9b8a3f7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e60c3e13c9b8a3f7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e60c3e13c9b8a3f7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e60c3e13c9b8a3f7)]
    fn reference_e60c3e13c9b8a3f7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e60c3e13c9b8a3f7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8ac3cebdc6932aa8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8AC3CEBDC6932AA8, GROUP_NAME, "count_rust_a_z_8ac3cebdc6932aa8")]
    #[bench::empty(args = (0usize), setup = setup_rust_8ac3cebdc6932aa8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8ac3cebdc6932aa8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8ac3cebdc6932aa8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8ac3cebdc6932aa8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8ac3cebdc6932aa8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8ac3cebdc6932aa8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8ac3cebdc6932aa8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8ac3cebdc6932aa8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8ac3cebdc6932aa8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8ac3cebdc6932aa8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8ac3cebdc6932aa8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8ac3cebdc6932aa8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8ac3cebdc6932aa8)]
    fn rust_8ac3cebdc6932aa8(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8ac3cebdc6932aa8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8ac3cebdc6932aa8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8AC3CEBDC6932AA8,
        GROUP_NAME,
        "count_rust_a_z_8ac3cebdc6932aa8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8ac3cebdc6932aa8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8ac3cebdc6932aa8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8ac3cebdc6932aa8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8ac3cebdc6932aa8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8ac3cebdc6932aa8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8ac3cebdc6932aa8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8ac3cebdc6932aa8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8ac3cebdc6932aa8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8ac3cebdc6932aa8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8ac3cebdc6932aa8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8ac3cebdc6932aa8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8ac3cebdc6932aa8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8ac3cebdc6932aa8)]
    fn reference_8ac3cebdc6932aa8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8ac3cebdc6932aa8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_05e2cc49515b17bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_05E2CC49515B17BF,
        GROUP_NAME,
        "count_rust_yaml_n_05e2cc49515b17bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_05e2cc49515b17bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_05e2cc49515b17bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_05e2cc49515b17bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_05e2cc49515b17bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_05e2cc49515b17bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_05e2cc49515b17bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_05e2cc49515b17bf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_05e2cc49515b17bf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_05e2cc49515b17bf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_05e2cc49515b17bf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_05e2cc49515b17bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_05e2cc49515b17bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_05e2cc49515b17bf)]
    fn rust_05e2cc49515b17bf(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_05e2cc49515b17bf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_05e2cc49515b17bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_05E2CC49515B17BF,
        GROUP_NAME,
        "count_rust_yaml_n_05e2cc49515b17bf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_05e2cc49515b17bf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_05e2cc49515b17bf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_05e2cc49515b17bf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_05e2cc49515b17bf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_05e2cc49515b17bf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_05e2cc49515b17bf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_05e2cc49515b17bf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_05e2cc49515b17bf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_05e2cc49515b17bf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_05e2cc49515b17bf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_05e2cc49515b17bf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_05e2cc49515b17bf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_05e2cc49515b17bf)]
    fn reference_05e2cc49515b17bf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_05e2cc49515b17bf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_727191955b0b54a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_727191955B0B54A7,
        GROUP_NAME,
        "count_rust_npm_create_727191955b0b54a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_727191955b0b54a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_727191955b0b54a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_727191955b0b54a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_727191955b0b54a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_727191955b0b54a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_727191955b0b54a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_727191955b0b54a7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_727191955b0b54a7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_727191955b0b54a7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_727191955b0b54a7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_727191955b0b54a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_727191955b0b54a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_727191955b0b54a7)]
    fn rust_727191955b0b54a7(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_727191955b0b54a7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_727191955b0b54a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_727191955B0B54A7,
        GROUP_NAME,
        "count_rust_npm_create_727191955b0b54a7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_727191955b0b54a7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_727191955b0b54a7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_727191955b0b54a7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_727191955b0b54a7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_727191955b0b54a7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_727191955b0b54a7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_727191955b0b54a7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_727191955b0b54a7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_727191955b0b54a7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_727191955b0b54a7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_727191955b0b54a7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_727191955b0b54a7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_727191955b0b54a7)]
    fn reference_727191955b0b54a7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_727191955b0b54a7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8050914d673de13c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8050914D673DE13C,
        GROUP_NAME,
        "count_rust_pattern_8050914d673de13c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8050914d673de13c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8050914d673de13c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8050914d673de13c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8050914d673de13c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8050914d673de13c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8050914d673de13c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8050914d673de13c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8050914d673de13c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8050914d673de13c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8050914d673de13c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8050914d673de13c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8050914d673de13c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8050914d673de13c)]
    fn rust_8050914d673de13c(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8050914d673de13c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8050914d673de13c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8050914D673DE13C,
        GROUP_NAME,
        "count_rust_pattern_8050914d673de13c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8050914d673de13c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8050914d673de13c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8050914d673de13c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8050914d673de13c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8050914d673de13c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8050914d673de13c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8050914d673de13c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8050914d673de13c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8050914d673de13c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8050914d673de13c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8050914d673de13c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8050914d673de13c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8050914d673de13c)]
    fn reference_8050914d673de13c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8050914d673de13c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_881fe5e57195ac24(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_881FE5E57195AC24,
        GROUP_NAME,
        "count_rust_svelte_881fe5e57195ac24"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_881fe5e57195ac24)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_881fe5e57195ac24)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_881fe5e57195ac24)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_881fe5e57195ac24)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_881fe5e57195ac24)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_881fe5e57195ac24)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_881fe5e57195ac24)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_881fe5e57195ac24)]
    #[bench::space_run(args = (8usize), setup = setup_rust_881fe5e57195ac24)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_881fe5e57195ac24)]
    #[bench::alternating(args = (10usize), setup = setup_rust_881fe5e57195ac24)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_881fe5e57195ac24)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_881fe5e57195ac24)]
    fn rust_881fe5e57195ac24(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_881fe5e57195ac24"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_881fe5e57195ac24(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_881FE5E57195AC24,
        GROUP_NAME,
        "count_rust_svelte_881fe5e57195ac24"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_881fe5e57195ac24)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_881fe5e57195ac24)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_881fe5e57195ac24)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_881fe5e57195ac24)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_881fe5e57195ac24)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_881fe5e57195ac24)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_881fe5e57195ac24)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_881fe5e57195ac24)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_881fe5e57195ac24)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_881fe5e57195ac24)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_881fe5e57195ac24)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_881fe5e57195ac24)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_881fe5e57195ac24)]
    fn reference_881fe5e57195ac24(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_881fe5e57195ac24"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_88a0695524a5654d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_88A0695524A5654D,
        GROUP_NAME,
        "count_rust_pattern_88a0695524a5654d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_88a0695524a5654d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_88a0695524a5654d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_88a0695524a5654d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_88a0695524a5654d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_88a0695524a5654d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_88a0695524a5654d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_88a0695524a5654d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_88a0695524a5654d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_88a0695524a5654d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_88a0695524a5654d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_88a0695524a5654d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_88a0695524a5654d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_88a0695524a5654d)]
    fn rust_88a0695524a5654d(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_88a0695524a5654d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_88a0695524a5654d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_88A0695524A5654D,
        GROUP_NAME,
        "count_rust_pattern_88a0695524a5654d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_88a0695524a5654d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_88a0695524a5654d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_88a0695524a5654d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_88a0695524a5654d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_88a0695524a5654d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_88a0695524a5654d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_88a0695524a5654d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_88a0695524a5654d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_88a0695524a5654d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_88a0695524a5654d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_88a0695524a5654d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_88a0695524a5654d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_88a0695524a5654d)]
    fn reference_88a0695524a5654d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_88a0695524a5654d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_92dbea7897de7145(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_92DBEA7897DE7145,
        GROUP_NAME,
        "count_rust_pattern_92dbea7897de7145"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_92dbea7897de7145)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_92dbea7897de7145)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_92dbea7897de7145)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_92dbea7897de7145)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_92dbea7897de7145)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_92dbea7897de7145)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_92dbea7897de7145)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_92dbea7897de7145)]
    #[bench::space_run(args = (8usize), setup = setup_rust_92dbea7897de7145)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_92dbea7897de7145)]
    #[bench::alternating(args = (10usize), setup = setup_rust_92dbea7897de7145)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_92dbea7897de7145)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_92dbea7897de7145)]
    fn rust_92dbea7897de7145(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_92dbea7897de7145"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_92dbea7897de7145(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_92DBEA7897DE7145,
        GROUP_NAME,
        "count_rust_pattern_92dbea7897de7145"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_92dbea7897de7145)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_92dbea7897de7145)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_92dbea7897de7145)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_92dbea7897de7145)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_92dbea7897de7145)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_92dbea7897de7145)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_92dbea7897de7145)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_92dbea7897de7145)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_92dbea7897de7145)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_92dbea7897de7145)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_92dbea7897de7145)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_92dbea7897de7145)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_92dbea7897de7145)]
    fn reference_92dbea7897de7145(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_92dbea7897de7145"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a2a1d90ec8d0f0bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A2A1D90EC8D0F0BB, GROUP_NAME, "count_rust_https_a2a1d90ec8d0f0bb")]
    #[bench::empty(args = (0usize), setup = setup_rust_a2a1d90ec8d0f0bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a2a1d90ec8d0f0bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a2a1d90ec8d0f0bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a2a1d90ec8d0f0bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a2a1d90ec8d0f0bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a2a1d90ec8d0f0bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a2a1d90ec8d0f0bb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a2a1d90ec8d0f0bb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a2a1d90ec8d0f0bb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a2a1d90ec8d0f0bb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a2a1d90ec8d0f0bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a2a1d90ec8d0f0bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a2a1d90ec8d0f0bb)]
    fn rust_a2a1d90ec8d0f0bb(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a2a1d90ec8d0f0bb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a2a1d90ec8d0f0bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A2A1D90EC8D0F0BB,
        GROUP_NAME,
        "count_rust_https_a2a1d90ec8d0f0bb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a2a1d90ec8d0f0bb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a2a1d90ec8d0f0bb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a2a1d90ec8d0f0bb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a2a1d90ec8d0f0bb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a2a1d90ec8d0f0bb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a2a1d90ec8d0f0bb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a2a1d90ec8d0f0bb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a2a1d90ec8d0f0bb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a2a1d90ec8d0f0bb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a2a1d90ec8d0f0bb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a2a1d90ec8d0f0bb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a2a1d90ec8d0f0bb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a2a1d90ec8d0f0bb)]
    fn reference_a2a1d90ec8d0f0bb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a2a1d90ec8d0f0bb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aad45e4d7f192181(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AAD45E4D7F192181, GROUP_NAME, "count_rust_0o_aad45e4d7f192181")]
    #[bench::empty(args = (0usize), setup = setup_rust_aad45e4d7f192181)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aad45e4d7f192181)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aad45e4d7f192181)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aad45e4d7f192181)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aad45e4d7f192181)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aad45e4d7f192181)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aad45e4d7f192181)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aad45e4d7f192181)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aad45e4d7f192181)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aad45e4d7f192181)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aad45e4d7f192181)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aad45e4d7f192181)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aad45e4d7f192181)]
    fn rust_aad45e4d7f192181(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aad45e4d7f192181"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aad45e4d7f192181(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AAD45E4D7F192181,
        GROUP_NAME,
        "count_rust_0o_aad45e4d7f192181"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aad45e4d7f192181)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aad45e4d7f192181)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aad45e4d7f192181)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aad45e4d7f192181)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aad45e4d7f192181)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aad45e4d7f192181)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aad45e4d7f192181)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aad45e4d7f192181)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aad45e4d7f192181)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aad45e4d7f192181)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aad45e4d7f192181)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aad45e4d7f192181)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aad45e4d7f192181)]
    fn reference_aad45e4d7f192181(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aad45e4d7f192181"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c54c1920bd9698a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C54C1920BD9698A0,
        GROUP_NAME,
        "count_rust_npm_exec_c54c1920bd9698a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c54c1920bd9698a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c54c1920bd9698a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c54c1920bd9698a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c54c1920bd9698a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c54c1920bd9698a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c54c1920bd9698a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c54c1920bd9698a0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c54c1920bd9698a0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c54c1920bd9698a0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c54c1920bd9698a0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c54c1920bd9698a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c54c1920bd9698a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c54c1920bd9698a0)]
    fn rust_c54c1920bd9698a0(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c54c1920bd9698a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c54c1920bd9698a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C54C1920BD9698A0,
        GROUP_NAME,
        "count_rust_npm_exec_c54c1920bd9698a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c54c1920bd9698a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c54c1920bd9698a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c54c1920bd9698a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c54c1920bd9698a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c54c1920bd9698a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c54c1920bd9698a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c54c1920bd9698a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c54c1920bd9698a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c54c1920bd9698a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c54c1920bd9698a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c54c1920bd9698a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c54c1920bd9698a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c54c1920bd9698a0)]
    fn reference_c54c1920bd9698a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c54c1920bd9698a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2950cee822b30489(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2950CEE822B30489, GROUP_NAME, "count_rust_500_2950cee822b30489")]
    #[bench::empty(args = (0usize), setup = setup_rust_2950cee822b30489)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2950cee822b30489)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2950cee822b30489)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2950cee822b30489)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2950cee822b30489)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2950cee822b30489)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2950cee822b30489)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2950cee822b30489)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2950cee822b30489)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2950cee822b30489)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2950cee822b30489)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2950cee822b30489)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2950cee822b30489)]
    fn rust_2950cee822b30489(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2950cee822b30489"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2950cee822b30489(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2950CEE822B30489,
        GROUP_NAME,
        "count_rust_500_2950cee822b30489"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2950cee822b30489)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2950cee822b30489)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2950cee822b30489)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2950cee822b30489)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2950cee822b30489)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2950cee822b30489)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2950cee822b30489)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2950cee822b30489)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2950cee822b30489)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2950cee822b30489)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2950cee822b30489)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2950cee822b30489)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2950cee822b30489)]
    fn reference_2950cee822b30489(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2950cee822b30489"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_29f4731f3b08de2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_29F4731F3B08DE2D, GROUP_NAME, "count_rust_https_29f4731f3b08de2d")]
    #[bench::empty(args = (0usize), setup = setup_rust_29f4731f3b08de2d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_29f4731f3b08de2d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_29f4731f3b08de2d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_29f4731f3b08de2d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_29f4731f3b08de2d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_29f4731f3b08de2d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_29f4731f3b08de2d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_29f4731f3b08de2d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_29f4731f3b08de2d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_29f4731f3b08de2d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_29f4731f3b08de2d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_29f4731f3b08de2d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_29f4731f3b08de2d)]
    fn rust_29f4731f3b08de2d(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_29f4731f3b08de2d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_29f4731f3b08de2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_29F4731F3B08DE2D,
        GROUP_NAME,
        "count_rust_https_29f4731f3b08de2d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_29f4731f3b08de2d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_29f4731f3b08de2d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_29f4731f3b08de2d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_29f4731f3b08de2d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_29f4731f3b08de2d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_29f4731f3b08de2d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_29f4731f3b08de2d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_29f4731f3b08de2d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_29f4731f3b08de2d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_29f4731f3b08de2d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_29f4731f3b08de2d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_29f4731f3b08de2d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_29f4731f3b08de2d)]
    fn reference_29f4731f3b08de2d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_29f4731f3b08de2d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ab08fd73d167c4e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AB08FD73D167C4E2, GROUP_NAME, "count_rust_404_ab08fd73d167c4e2")]
    #[bench::empty(args = (0usize), setup = setup_rust_ab08fd73d167c4e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ab08fd73d167c4e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ab08fd73d167c4e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ab08fd73d167c4e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ab08fd73d167c4e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ab08fd73d167c4e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ab08fd73d167c4e2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ab08fd73d167c4e2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ab08fd73d167c4e2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ab08fd73d167c4e2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ab08fd73d167c4e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ab08fd73d167c4e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ab08fd73d167c4e2)]
    fn rust_ab08fd73d167c4e2(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ab08fd73d167c4e2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ab08fd73d167c4e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AB08FD73D167C4E2,
        GROUP_NAME,
        "count_rust_404_ab08fd73d167c4e2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ab08fd73d167c4e2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ab08fd73d167c4e2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ab08fd73d167c4e2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ab08fd73d167c4e2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ab08fd73d167c4e2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ab08fd73d167c4e2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ab08fd73d167c4e2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ab08fd73d167c4e2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ab08fd73d167c4e2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ab08fd73d167c4e2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ab08fd73d167c4e2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ab08fd73d167c4e2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ab08fd73d167c4e2)]
    fn reference_ab08fd73d167c4e2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ab08fd73d167c4e2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cab84f78ebf9bb35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CAB84F78EBF9BB35,
        GROUP_NAME,
        "count_rust_else_if_cab84f78ebf9bb35"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cab84f78ebf9bb35)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cab84f78ebf9bb35)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cab84f78ebf9bb35)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cab84f78ebf9bb35)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cab84f78ebf9bb35)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cab84f78ebf9bb35)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cab84f78ebf9bb35)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cab84f78ebf9bb35)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cab84f78ebf9bb35)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cab84f78ebf9bb35)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cab84f78ebf9bb35)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cab84f78ebf9bb35)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cab84f78ebf9bb35)]
    fn rust_cab84f78ebf9bb35(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cab84f78ebf9bb35"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cab84f78ebf9bb35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CAB84F78EBF9BB35,
        GROUP_NAME,
        "count_rust_else_if_cab84f78ebf9bb35"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cab84f78ebf9bb35)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cab84f78ebf9bb35)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cab84f78ebf9bb35)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cab84f78ebf9bb35)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cab84f78ebf9bb35)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cab84f78ebf9bb35)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cab84f78ebf9bb35)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cab84f78ebf9bb35)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cab84f78ebf9bb35)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cab84f78ebf9bb35)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cab84f78ebf9bb35)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cab84f78ebf9bb35)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cab84f78ebf9bb35)]
    fn reference_cab84f78ebf9bb35(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cab84f78ebf9bb35"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7c450832a8c6fd2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7C450832A8C6FD2B,
        GROUP_NAME,
        "count_rust_pattern_7c450832a8c6fd2b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7c450832a8c6fd2b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7c450832a8c6fd2b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7c450832a8c6fd2b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7c450832a8c6fd2b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7c450832a8c6fd2b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7c450832a8c6fd2b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7c450832a8c6fd2b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7c450832a8c6fd2b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7c450832a8c6fd2b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7c450832a8c6fd2b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7c450832a8c6fd2b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7c450832a8c6fd2b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7c450832a8c6fd2b)]
    fn rust_7c450832a8c6fd2b(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7c450832a8c6fd2b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7c450832a8c6fd2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7C450832A8C6FD2B,
        GROUP_NAME,
        "count_rust_pattern_7c450832a8c6fd2b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7c450832a8c6fd2b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7c450832a8c6fd2b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7c450832a8c6fd2b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7c450832a8c6fd2b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7c450832a8c6fd2b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7c450832a8c6fd2b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7c450832a8c6fd2b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7c450832a8c6fd2b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7c450832a8c6fd2b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7c450832a8c6fd2b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7c450832a8c6fd2b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7c450832a8c6fd2b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7c450832a8c6fd2b)]
    fn reference_7c450832a8c6fd2b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7c450832a8c6fd2b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ee6864ecc57b012e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EE6864ECC57B012E,
        GROUP_NAME,
        "count_rust_0o_0_7_ee6864ecc57b012e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ee6864ecc57b012e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ee6864ecc57b012e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ee6864ecc57b012e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ee6864ecc57b012e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ee6864ecc57b012e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ee6864ecc57b012e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ee6864ecc57b012e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ee6864ecc57b012e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ee6864ecc57b012e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ee6864ecc57b012e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ee6864ecc57b012e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ee6864ecc57b012e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ee6864ecc57b012e)]
    fn rust_ee6864ecc57b012e(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ee6864ecc57b012e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ee6864ecc57b012e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EE6864ECC57B012E,
        GROUP_NAME,
        "count_rust_0o_0_7_ee6864ecc57b012e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ee6864ecc57b012e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ee6864ecc57b012e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ee6864ecc57b012e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ee6864ecc57b012e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ee6864ecc57b012e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ee6864ecc57b012e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ee6864ecc57b012e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ee6864ecc57b012e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ee6864ecc57b012e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ee6864ecc57b012e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ee6864ecc57b012e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ee6864ecc57b012e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ee6864ecc57b012e)]
    fn reference_ee6864ecc57b012e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ee6864ecc57b012e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0af219e5fbf63203(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0AF219E5FBF63203, GROUP_NAME, "count_rust_https_0af219e5fbf63203")]
    #[bench::empty(args = (0usize), setup = setup_rust_0af219e5fbf63203)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0af219e5fbf63203)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0af219e5fbf63203)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0af219e5fbf63203)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0af219e5fbf63203)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0af219e5fbf63203)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0af219e5fbf63203)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0af219e5fbf63203)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0af219e5fbf63203)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0af219e5fbf63203)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0af219e5fbf63203)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0af219e5fbf63203)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0af219e5fbf63203)]
    fn rust_0af219e5fbf63203(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0af219e5fbf63203"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0af219e5fbf63203(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0AF219E5FBF63203,
        GROUP_NAME,
        "count_rust_https_0af219e5fbf63203"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0af219e5fbf63203)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0af219e5fbf63203)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0af219e5fbf63203)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0af219e5fbf63203)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0af219e5fbf63203)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0af219e5fbf63203)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0af219e5fbf63203)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0af219e5fbf63203)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0af219e5fbf63203)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0af219e5fbf63203)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0af219e5fbf63203)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0af219e5fbf63203)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0af219e5fbf63203)]
    fn reference_0af219e5fbf63203(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0af219e5fbf63203"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1966f259a6538be9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1966F259A6538BE9,
        GROUP_NAME,
        "count_rust_bind_on_1966f259a6538be9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1966f259a6538be9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1966f259a6538be9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1966f259a6538be9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1966f259a6538be9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1966f259a6538be9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1966f259a6538be9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1966f259a6538be9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1966f259a6538be9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1966f259a6538be9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1966f259a6538be9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1966f259a6538be9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1966f259a6538be9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1966f259a6538be9)]
    fn rust_1966f259a6538be9(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1966f259a6538be9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1966f259a6538be9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1966F259A6538BE9,
        GROUP_NAME,
        "count_rust_bind_on_1966f259a6538be9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1966f259a6538be9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1966f259a6538be9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1966f259a6538be9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1966f259a6538be9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1966f259a6538be9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1966f259a6538be9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1966f259a6538be9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1966f259a6538be9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1966f259a6538be9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1966f259a6538be9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1966f259a6538be9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1966f259a6538be9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1966f259a6538be9)]
    fn reference_1966f259a6538be9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1966f259a6538be9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_29f4551f3b08ab33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_29F4551F3B08AB33, GROUP_NAME, "count_rust_https_29f4551f3b08ab33")]
    #[bench::empty(args = (0usize), setup = setup_rust_29f4551f3b08ab33)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_29f4551f3b08ab33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_29f4551f3b08ab33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_29f4551f3b08ab33)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_29f4551f3b08ab33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_29f4551f3b08ab33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_29f4551f3b08ab33)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_29f4551f3b08ab33)]
    #[bench::space_run(args = (8usize), setup = setup_rust_29f4551f3b08ab33)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_29f4551f3b08ab33)]
    #[bench::alternating(args = (10usize), setup = setup_rust_29f4551f3b08ab33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_29f4551f3b08ab33)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_29f4551f3b08ab33)]
    fn rust_29f4551f3b08ab33(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_29f4551f3b08ab33"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_29f4551f3b08ab33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_29F4551F3B08AB33,
        GROUP_NAME,
        "count_rust_https_29f4551f3b08ab33"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_29f4551f3b08ab33)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_29f4551f3b08ab33)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_29f4551f3b08ab33)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_29f4551f3b08ab33)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_29f4551f3b08ab33)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_29f4551f3b08ab33)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_29f4551f3b08ab33)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_29f4551f3b08ab33)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_29f4551f3b08ab33)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_29f4551f3b08ab33)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_29f4551f3b08ab33)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_29f4551f3b08ab33)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_29f4551f3b08ab33)]
    fn reference_29f4551f3b08ab33(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_29f4551f3b08ab33"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4bc9ed47022b6ce0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4BC9ED47022B6CE0,
        GROUP_NAME,
        "count_rust_https_registry_yarnpkg_com_4bc9ed47022b6ce0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4bc9ed47022b6ce0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4bc9ed47022b6ce0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4bc9ed47022b6ce0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4bc9ed47022b6ce0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4bc9ed47022b6ce0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4bc9ed47022b6ce0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4bc9ed47022b6ce0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4bc9ed47022b6ce0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4bc9ed47022b6ce0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4bc9ed47022b6ce0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4bc9ed47022b6ce0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4bc9ed47022b6ce0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4bc9ed47022b6ce0)]
    fn rust_4bc9ed47022b6ce0(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4bc9ed47022b6ce0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4bc9ed47022b6ce0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4BC9ED47022B6CE0,
        GROUP_NAME,
        "count_rust_https_registry_yarnpkg_com_4bc9ed47022b6ce0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4bc9ed47022b6ce0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4bc9ed47022b6ce0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4bc9ed47022b6ce0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4bc9ed47022b6ce0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4bc9ed47022b6ce0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4bc9ed47022b6ce0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4bc9ed47022b6ce0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4bc9ed47022b6ce0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4bc9ed47022b6ce0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4bc9ed47022b6ce0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4bc9ed47022b6ce0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4bc9ed47022b6ce0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4bc9ed47022b6ce0)]
    fn reference_4bc9ed47022b6ce0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4bc9ed47022b6ce0"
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
                criterion::BenchmarkId::new(RUST_A8F4F2BE9B93F267.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a8f4f2be9b93f267(regime);
                    bencher.iter(|| rust_a8f4f2be9b93f267(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A8F4F2BE9B93F267.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a8f4f2be9b93f267(regime);
                    bencher.iter(|| reference_a8f4f2be9b93f267(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DC8EDF143121CA88.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dc8edf143121ca88(regime);
                    bencher.iter(|| rust_dc8edf143121ca88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DC8EDF143121CA88.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dc8edf143121ca88(regime);
                    bencher.iter(|| reference_dc8edf143121ca88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FA35450734A61BCA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fa35450734a61bca(regime);
                    bencher.iter(|| rust_fa35450734a61bca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA35450734A61BCA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa35450734a61bca(regime);
                    bencher.iter(|| reference_fa35450734a61bca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BEF395B833130133.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bef395b833130133(regime);
                    bencher.iter(|| rust_bef395b833130133(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BEF395B833130133.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bef395b833130133(regime);
                    bencher.iter(|| reference_bef395b833130133(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8731D3B523BF55D0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8731d3b523bf55d0(regime);
                    bencher.iter(|| rust_8731d3b523bf55d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8731D3B523BF55D0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8731d3b523bf55d0(regime);
                    bencher.iter(|| reference_8731d3b523bf55d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A417EB5DF79F5729.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a417eb5df79f5729(regime);
                    bencher.iter(|| rust_a417eb5df79f5729(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A417EB5DF79F5729.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a417eb5df79f5729(regime);
                    bencher.iter(|| reference_a417eb5df79f5729(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0FE56B72CEDB34B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0fe56b72cedb34b9(regime);
                    bencher.iter(|| rust_0fe56b72cedb34b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0FE56B72CEDB34B9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0fe56b72cedb34b9(regime);
                    bencher.iter(|| reference_0fe56b72cedb34b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0BAAF42407032501.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0baaf42407032501(regime);
                    bencher.iter(|| rust_0baaf42407032501(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0BAAF42407032501.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0baaf42407032501(regime);
                    bencher.iter(|| reference_0baaf42407032501(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_675EC353E8D0B76E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_675ec353e8d0b76e(regime);
                    bencher.iter(|| rust_675ec353e8d0b76e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_675EC353E8D0B76E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_675ec353e8d0b76e(regime);
                    bencher.iter(|| reference_675ec353e8d0b76e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B6ED0EE5C0F36414.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b6ed0ee5c0f36414(regime);
                    bencher.iter(|| rust_b6ed0ee5c0f36414(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B6ED0EE5C0F36414.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b6ed0ee5c0f36414(regime);
                    bencher.iter(|| reference_b6ed0ee5c0f36414(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B614EFC80B43E898.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b614efc80b43e898(regime);
                    bencher.iter(|| rust_b614efc80b43e898(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B614EFC80B43E898.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b614efc80b43e898(regime);
                    bencher.iter(|| reference_b614efc80b43e898(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E60C3E13C9B8A3F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e60c3e13c9b8a3f7(regime);
                    bencher.iter(|| rust_e60c3e13c9b8a3f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E60C3E13C9B8A3F7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e60c3e13c9b8a3f7(regime);
                    bencher.iter(|| reference_e60c3e13c9b8a3f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8AC3CEBDC6932AA8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8ac3cebdc6932aa8(regime);
                    bencher.iter(|| rust_8ac3cebdc6932aa8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8AC3CEBDC6932AA8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8ac3cebdc6932aa8(regime);
                    bencher.iter(|| reference_8ac3cebdc6932aa8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_05E2CC49515B17BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_05e2cc49515b17bf(regime);
                    bencher.iter(|| rust_05e2cc49515b17bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_05E2CC49515B17BF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_05e2cc49515b17bf(regime);
                    bencher.iter(|| reference_05e2cc49515b17bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_727191955B0B54A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_727191955b0b54a7(regime);
                    bencher.iter(|| rust_727191955b0b54a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_727191955B0B54A7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_727191955b0b54a7(regime);
                    bencher.iter(|| reference_727191955b0b54a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8050914D673DE13C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8050914d673de13c(regime);
                    bencher.iter(|| rust_8050914d673de13c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8050914D673DE13C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8050914d673de13c(regime);
                    bencher.iter(|| reference_8050914d673de13c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_881FE5E57195AC24.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_881fe5e57195ac24(regime);
                    bencher.iter(|| rust_881fe5e57195ac24(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_881FE5E57195AC24.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_881fe5e57195ac24(regime);
                    bencher.iter(|| reference_881fe5e57195ac24(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_88A0695524A5654D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_88a0695524a5654d(regime);
                    bencher.iter(|| rust_88a0695524a5654d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_88A0695524A5654D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_88a0695524a5654d(regime);
                    bencher.iter(|| reference_88a0695524a5654d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_92DBEA7897DE7145.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_92dbea7897de7145(regime);
                    bencher.iter(|| rust_92dbea7897de7145(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_92DBEA7897DE7145.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_92dbea7897de7145(regime);
                    bencher.iter(|| reference_92dbea7897de7145(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A2A1D90EC8D0F0BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a2a1d90ec8d0f0bb(regime);
                    bencher.iter(|| rust_a2a1d90ec8d0f0bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A2A1D90EC8D0F0BB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a2a1d90ec8d0f0bb(regime);
                    bencher.iter(|| reference_a2a1d90ec8d0f0bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AAD45E4D7F192181.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aad45e4d7f192181(regime);
                    bencher.iter(|| rust_aad45e4d7f192181(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AAD45E4D7F192181.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aad45e4d7f192181(regime);
                    bencher.iter(|| reference_aad45e4d7f192181(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C54C1920BD9698A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c54c1920bd9698a0(regime);
                    bencher.iter(|| rust_c54c1920bd9698a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C54C1920BD9698A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c54c1920bd9698a0(regime);
                    bencher.iter(|| reference_c54c1920bd9698a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2950CEE822B30489.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2950cee822b30489(regime);
                    bencher.iter(|| rust_2950cee822b30489(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2950CEE822B30489.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2950cee822b30489(regime);
                    bencher.iter(|| reference_2950cee822b30489(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_29F4731F3B08DE2D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_29f4731f3b08de2d(regime);
                    bencher.iter(|| rust_29f4731f3b08de2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_29F4731F3B08DE2D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_29f4731f3b08de2d(regime);
                    bencher.iter(|| reference_29f4731f3b08de2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AB08FD73D167C4E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ab08fd73d167c4e2(regime);
                    bencher.iter(|| rust_ab08fd73d167c4e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AB08FD73D167C4E2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ab08fd73d167c4e2(regime);
                    bencher.iter(|| reference_ab08fd73d167c4e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CAB84F78EBF9BB35.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cab84f78ebf9bb35(regime);
                    bencher.iter(|| rust_cab84f78ebf9bb35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CAB84F78EBF9BB35.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cab84f78ebf9bb35(regime);
                    bencher.iter(|| reference_cab84f78ebf9bb35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7C450832A8C6FD2B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7c450832a8c6fd2b(regime);
                    bencher.iter(|| rust_7c450832a8c6fd2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7C450832A8C6FD2B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7c450832a8c6fd2b(regime);
                    bencher.iter(|| reference_7c450832a8c6fd2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EE6864ECC57B012E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ee6864ecc57b012e(regime);
                    bencher.iter(|| rust_ee6864ecc57b012e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EE6864ECC57B012E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ee6864ecc57b012e(regime);
                    bencher.iter(|| reference_ee6864ecc57b012e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0AF219E5FBF63203.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0af219e5fbf63203(regime);
                    bencher.iter(|| rust_0af219e5fbf63203(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0AF219E5FBF63203.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0af219e5fbf63203(regime);
                    bencher.iter(|| reference_0af219e5fbf63203(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1966F259A6538BE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1966f259a6538be9(regime);
                    bencher.iter(|| rust_1966f259a6538be9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1966F259A6538BE9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1966f259a6538be9(regime);
                    bencher.iter(|| reference_1966f259a6538be9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_29F4551F3B08AB33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_29f4551f3b08ab33(regime);
                    bencher.iter(|| rust_29f4551f3b08ab33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_29F4551F3B08AB33.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_29f4551f3b08ab33(regime);
                    bencher.iter(|| reference_29f4551f3b08ab33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4BC9ED47022B6CE0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4bc9ed47022b6ce0(regime);
                    bencher.iter(|| rust_4bc9ed47022b6ce0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4BC9ED47022B6CE0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4bc9ed47022b6ce0(regime);
                    bencher.iter(|| reference_4bc9ed47022b6ce0(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_A8F4F2BE9B93F267 , REFERENCE_A8F4F2BE9B93F267 , RUST_DC8EDF143121CA88 , REFERENCE_DC8EDF143121CA88 , RUST_FA35450734A61BCA , REFERENCE_FA35450734A61BCA , RUST_BEF395B833130133 , REFERENCE_BEF395B833130133 , RUST_8731D3B523BF55D0 , REFERENCE_8731D3B523BF55D0 , RUST_A417EB5DF79F5729 , REFERENCE_A417EB5DF79F5729 , RUST_0FE56B72CEDB34B9 , REFERENCE_0FE56B72CEDB34B9 , RUST_0BAAF42407032501 , REFERENCE_0BAAF42407032501 , RUST_675EC353E8D0B76E , REFERENCE_675EC353E8D0B76E , RUST_B6ED0EE5C0F36414 , REFERENCE_B6ED0EE5C0F36414 , RUST_B614EFC80B43E898 , REFERENCE_B614EFC80B43E898 , RUST_E60C3E13C9B8A3F7 , REFERENCE_E60C3E13C9B8A3F7 , RUST_8AC3CEBDC6932AA8 , REFERENCE_8AC3CEBDC6932AA8 , RUST_05E2CC49515B17BF , REFERENCE_05E2CC49515B17BF , RUST_727191955B0B54A7 , REFERENCE_727191955B0B54A7 , RUST_8050914D673DE13C , REFERENCE_8050914D673DE13C , RUST_881FE5E57195AC24 , REFERENCE_881FE5E57195AC24 , RUST_88A0695524A5654D , REFERENCE_88A0695524A5654D , RUST_92DBEA7897DE7145 , REFERENCE_92DBEA7897DE7145 , RUST_A2A1D90EC8D0F0BB , REFERENCE_A2A1D90EC8D0F0BB , RUST_AAD45E4D7F192181 , REFERENCE_AAD45E4D7F192181 , RUST_C54C1920BD9698A0 , REFERENCE_C54C1920BD9698A0 , RUST_2950CEE822B30489 , REFERENCE_2950CEE822B30489 , RUST_29F4731F3B08DE2D , REFERENCE_29F4731F3B08DE2D , RUST_AB08FD73D167C4E2 , REFERENCE_AB08FD73D167C4E2 , RUST_CAB84F78EBF9BB35 , REFERENCE_CAB84F78EBF9BB35 , RUST_7C450832A8C6FD2B , REFERENCE_7C450832A8C6FD2B , RUST_EE6864ECC57B012E , REFERENCE_EE6864ECC57B012E , RUST_0AF219E5FBF63203 , REFERENCE_0AF219E5FBF63203 , RUST_1966F259A6538BE9 , REFERENCE_1966F259A6538BE9 , RUST_29F4551F3B08AB33 , REFERENCE_29F4551F3B08AB33 , RUST_4BC9ED47022B6CE0 , REFERENCE_4BC9ED47022B6CE0] , } , } ,);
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
