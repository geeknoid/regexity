//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_repeat_unicode_anchored_003";
regexity::regex!(Native0, "^\\p{Co}+$", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^\\p{Co}+$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^[\\w-]+$", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^[\\w-]+$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^\\s+$", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^\\s+$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^[\\w$]+$", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^[\\w$]+$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^[\\da-z]+$", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^[\\da-z]+$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^[\\w@.:/-]+$", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^[\\w@.:/-]+$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^\\d+$", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^\\d+$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^[^/]+\\/?", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^[^/]+\\/?", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^[^-]+-([a-z0-9+/=]+)$", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^[^-]+-([a-z0-9+/=]+)$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^[^(]+\\(([^)]+).*$", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^[^(]+\\(([^)]+).*$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^\\s+at Generator\\.next \\(<anonymous>\\)",
    dialect = JavaScript
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^\\s+at Generator\\.next \\(<anonymous>\\)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^\\s+at ", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^\\s+at ", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^\\w+:\\/\\/", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^\\w+:\\/\\/", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^\\s+at <anonymous>", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^\\s+at <anonymous>", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^\\s+at next \\(native\\)", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^\\s+at next \\(native\\)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^\\d+%$", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^\\d+%$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^[^/]+\\.tgz#[0-9a-f]+$", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^[^/]+\\.tgz#[0-9a-f]+$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^\\s+at\\s+", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^\\s+at\\s+", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^\\d+\\.\\d+$", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^\\d+\\.\\d+$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^\\d+\\/\\d+$", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^\\d+\\/\\d+$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^\\d+\\.\\d+\\.\\d+", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^\\d+\\.\\d+\\.\\d+", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^\\d+\\.\\d+\\.\\d+$", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^\\d+\\.\\d+\\.\\d+$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^\\w+:\\/\\/[^/]*", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^\\w+:\\/\\/[^/]*", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^[!#$%&'*+.^_`|~\\w-]+\\/[!#$%&'*+.^_`|~\\w-]*\\+json$",
    dialect = JavaScript
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^[!#$%&'*+.^_`|~\\w-]+\\/[!#$%&'*+.^_`|~\\w-]*\\+json$",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^\\s+at (?:new )?Promise \\(<anonymous>\\)",
    dialect = JavaScript
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "^\\s+at (?:new )?Promise \\(<anonymous>\\)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^\\d{4}-\\d{2}-\\d{2}$", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^\\d{4}-\\d{2}-\\d{2}$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}",
    dialect = JavaScript
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^\\.{3}.+$", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^\\.{3}.+$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^ {2}[^\\s]+:$", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^ {2}[^\\s]+:$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^ {2}[^\\s]+ .+$", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^ {2}[^\\s]+ .+$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^ {4}[^\\s]+ .+$", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^ {4}[^\\s]+ .+$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^\\*{1,2}\\/(.*)", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^\\*{1,2}\\/(.*)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 12011usize,
        id: "1537ebc0185a9134",
        pattern: "^\\p{Co}+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/injected/src/selectorGenerator.ts",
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
        index: 11289usize,
        id: "3d8eb6469401830a",
        pattern: "^[\\w-]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/session/runtime.ts",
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
        index: 12253usize,
        id: "56177020503e91a3",
        pattern: "^\\s+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/compiler-sfc/src/style/pluginScoped.ts",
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
        index: 11285usize,
        id: "663ad00ec9d03c57",
        pattern: "^[\\w$]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/baseEnvironment.ts",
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
        index: 11253usize,
        id: "76cac01f7f6c125e",
        pattern: "^[\\da-z]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-html/constants.evaluate.js",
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
        index: 11296usize,
        id: "8b8702114866b95b",
        pattern: "^[\\w@.:/-]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/config/reader/src/loadNpmrcFiles.ts",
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
        index: 11959usize,
        id: "c1f6391ffc188476",
        pattern: "^\\d+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/helpers/shouldBypassProxy.js",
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
        index: 11357usize,
        id: "35431c1a384c6a05",
        pattern: "^[^/]+\\/?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/libnpmdiff/lib/untar.js",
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
        index: 11339usize,
        id: "947fcba1d0a2993f",
        pattern: "^[^-]+-([a-z0-9+/=]+)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/store/commands/src/inspecting/catFile.ts",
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
        index: 11334usize,
        id: "d29c3310f3e8f459",
        pattern: "^[^(]+\\(([^)]+).*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/errors/dev/utils.ts",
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
        index: 12276usize,
        id: "02826566ec0ede60",
        pattern: "^\\s+at Generator\\.next \\(<anonymous>\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-message-util/src/index.ts",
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
        index: 12273usize,
        id: "0371c7d04bd87528",
        pattern: "^\\s+at ",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/messages/runtime.ts",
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
        index: 12309usize,
        id: "08c1b7a86cf16ed9",
        pattern: "^\\w+:\\/\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/utils/network.ts",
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
        index: 12275usize,
        id: "50fe48852f9e7c1d",
        pattern: "^\\s+at <anonymous>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-message-util/src/index.ts",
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
        index: 12277usize,
        id: "53d738259f9586b3",
        pattern: "^\\s+at next \\(native\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-message-util/src/index.ts",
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
        index: 11960usize,
        id: "adead1595dabc817",
        pattern: "^\\d+%$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-upgrade/src/codemods/template/migrate-theme-to-var.ts",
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
        index: 11356usize,
        id: "2584fab59aa4c734",
        pattern: "^[^/]+\\.tgz#[0-9a-f]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-core/sources/LegacyMigrationResolver.ts",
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
        index: 12280usize,
        id: "08a5ea4e3c096152",
        pattern: "^\\s+at\\s+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/errors/dev/utils.ts",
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
        index: 11971usize,
        id: "e0921674e4de72af",
        pattern: "^\\d+\\.\\d+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/render_release_notes.mjs",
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
        index: 11984usize,
        id: "eef5f27f0dc80dec",
        pattern: "^\\d+\\/\\d+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/tailwindcss/src/intellisense.ts",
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
        index: 11972usize,
        id: "76e134f4e2ebaf28",
        pattern: "^\\d+\\.\\d+\\.\\d+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/engine/runtime/system-version/src/index.ts",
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
        index: 11973usize,
        id: "ec5c081d967a7164",
        pattern: "^\\d+\\.\\d+\\.\\d+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/engine/runtime/node-resolver/src/parseNodeSpecifier.ts",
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
        index: 12310usize,
        id: "ce99d3888d2bab66",
        pattern: "^\\w+:\\/\\/[^/]*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/module-runner/sourcemap/interceptor.ts",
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
        index: 10931usize,
        id: "7332a15647e2b708",
        pattern: "^[!#$%&'*+.^_`|~\\w-]+\\/[!#$%&'*+.^_`|~\\w-]*\\+json$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/html/syntax.js",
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
        index: 12274usize,
        id: "e3094ab597664bea",
        pattern: "^\\s+at (?:new )?Promise \\(<anonymous>\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-message-util/src/index.ts",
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
        index: 11999usize,
        id: "dfc3735d90378923",
        pattern: "^\\d{4}-\\d{2}-\\d{2}$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/tools/utils/socketConnection.ts",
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
        index: 12000usize,
        id: "45399634a93f2d83",
        pattern: "^\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/deps/compliance/commands/src/audit/fix.ts",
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
        index: 11804usize,
        id: "dec7067292439a69",
        pattern: "^\\.{3}.+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/routing/create-manifest.ts",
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
        index: 8604usize,
        id: "e3f0597588600a0f",
        pattern: "^ {2}[^\\s]+:$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/arborist/lib/yarn-lock.js",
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
        index: 8603usize,
        id: "a968dab236cf8710",
        pattern: "^ {2}[^\\s]+ .+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/arborist/lib/yarn-lock.js",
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
        index: 8606usize,
        id: "b45b944b519be3ca",
        pattern: "^ {4}[^\\s]+ .+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/arborist/lib/yarn-lock.js",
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
        index: 11759usize,
        id: "4a3127beb947673e",
        pattern: "^\\*{1,2}\\/(.*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-parsers/sources/resolution.ts",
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
    fn setup_rust_1537ebc0185a9134(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1537EBC0185A9134, GROUP_NAME, "count_rust_p_co_1537ebc0185a9134")]
    #[bench::empty(args = (0usize), setup = setup_rust_1537ebc0185a9134)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1537ebc0185a9134)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1537ebc0185a9134)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1537ebc0185a9134)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1537ebc0185a9134)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1537ebc0185a9134)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1537ebc0185a9134)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1537ebc0185a9134)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1537ebc0185a9134)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1537ebc0185a9134)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1537ebc0185a9134)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1537ebc0185a9134)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1537ebc0185a9134)]
    fn rust_1537ebc0185a9134(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1537ebc0185a9134"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1537ebc0185a9134(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1537EBC0185A9134,
        GROUP_NAME,
        "count_rust_p_co_1537ebc0185a9134"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1537ebc0185a9134)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1537ebc0185a9134)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1537ebc0185a9134)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1537ebc0185a9134)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1537ebc0185a9134)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1537ebc0185a9134)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1537ebc0185a9134)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1537ebc0185a9134)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1537ebc0185a9134)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1537ebc0185a9134)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1537ebc0185a9134)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1537ebc0185a9134)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1537ebc0185a9134)]
    fn reference_1537ebc0185a9134(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1537ebc0185a9134"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3d8eb6469401830a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3D8EB6469401830A,
        GROUP_NAME,
        "count_javascript_w_3d8eb6469401830a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3d8eb6469401830a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3d8eb6469401830a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3d8eb6469401830a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3d8eb6469401830a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3d8eb6469401830a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3d8eb6469401830a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3d8eb6469401830a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3d8eb6469401830a)]
    #[bench::space_run(args = (8usize), setup = setup_native_3d8eb6469401830a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3d8eb6469401830a)]
    #[bench::alternating(args = (10usize), setup = setup_native_3d8eb6469401830a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3d8eb6469401830a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3d8eb6469401830a)]
    fn native_3d8eb6469401830a(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3d8eb6469401830a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3d8eb6469401830a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3D8EB6469401830A, GROUP_NAME, "count_rust_w_3d8eb6469401830a")]
    #[bench::empty(args = (0usize), setup = setup_rust_3d8eb6469401830a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3d8eb6469401830a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3d8eb6469401830a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3d8eb6469401830a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3d8eb6469401830a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3d8eb6469401830a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3d8eb6469401830a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3d8eb6469401830a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3d8eb6469401830a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3d8eb6469401830a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3d8eb6469401830a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3d8eb6469401830a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3d8eb6469401830a)]
    fn rust_3d8eb6469401830a(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3d8eb6469401830a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3d8eb6469401830a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3D8EB6469401830A,
        GROUP_NAME,
        "count_rust_w_3d8eb6469401830a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3d8eb6469401830a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3d8eb6469401830a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3d8eb6469401830a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3d8eb6469401830a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3d8eb6469401830a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3d8eb6469401830a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3d8eb6469401830a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3d8eb6469401830a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3d8eb6469401830a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3d8eb6469401830a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3d8eb6469401830a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3d8eb6469401830a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3d8eb6469401830a)]
    fn reference_3d8eb6469401830a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3d8eb6469401830a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_56177020503e91a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_56177020503E91A3,
        GROUP_NAME,
        "count_javascript_s_56177020503e91a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_56177020503e91a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_56177020503e91a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_56177020503e91a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_56177020503e91a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_56177020503e91a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_56177020503e91a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_56177020503e91a3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_56177020503e91a3)]
    #[bench::space_run(args = (8usize), setup = setup_native_56177020503e91a3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_56177020503e91a3)]
    #[bench::alternating(args = (10usize), setup = setup_native_56177020503e91a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_56177020503e91a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_56177020503e91a3)]
    fn native_56177020503e91a3(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_56177020503e91a3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_56177020503e91a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_56177020503E91A3, GROUP_NAME, "count_rust_s_56177020503e91a3")]
    #[bench::empty(args = (0usize), setup = setup_rust_56177020503e91a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_56177020503e91a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_56177020503e91a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_56177020503e91a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_56177020503e91a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_56177020503e91a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_56177020503e91a3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_56177020503e91a3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_56177020503e91a3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_56177020503e91a3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_56177020503e91a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_56177020503e91a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_56177020503e91a3)]
    fn rust_56177020503e91a3(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_56177020503e91a3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_56177020503e91a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_56177020503E91A3,
        GROUP_NAME,
        "count_rust_s_56177020503e91a3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_56177020503e91a3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_56177020503e91a3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_56177020503e91a3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_56177020503e91a3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_56177020503e91a3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_56177020503e91a3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_56177020503e91a3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_56177020503e91a3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_56177020503e91a3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_56177020503e91a3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_56177020503e91a3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_56177020503e91a3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_56177020503e91a3)]
    fn reference_56177020503e91a3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_56177020503e91a3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_663ad00ec9d03c57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_663AD00EC9D03C57,
        GROUP_NAME,
        "count_javascript_w_663ad00ec9d03c57"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_663ad00ec9d03c57)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_663ad00ec9d03c57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_663ad00ec9d03c57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_663ad00ec9d03c57)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_663ad00ec9d03c57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_663ad00ec9d03c57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_663ad00ec9d03c57)]
    #[bench::zero_run(args = (7usize), setup = setup_native_663ad00ec9d03c57)]
    #[bench::space_run(args = (8usize), setup = setup_native_663ad00ec9d03c57)]
    #[bench::newline_run(args = (9usize), setup = setup_native_663ad00ec9d03c57)]
    #[bench::alternating(args = (10usize), setup = setup_native_663ad00ec9d03c57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_663ad00ec9d03c57)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_663ad00ec9d03c57)]
    fn native_663ad00ec9d03c57(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_663ad00ec9d03c57"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_663ad00ec9d03c57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_663AD00EC9D03C57, GROUP_NAME, "count_rust_w_663ad00ec9d03c57")]
    #[bench::empty(args = (0usize), setup = setup_rust_663ad00ec9d03c57)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_663ad00ec9d03c57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_663ad00ec9d03c57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_663ad00ec9d03c57)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_663ad00ec9d03c57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_663ad00ec9d03c57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_663ad00ec9d03c57)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_663ad00ec9d03c57)]
    #[bench::space_run(args = (8usize), setup = setup_rust_663ad00ec9d03c57)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_663ad00ec9d03c57)]
    #[bench::alternating(args = (10usize), setup = setup_rust_663ad00ec9d03c57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_663ad00ec9d03c57)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_663ad00ec9d03c57)]
    fn rust_663ad00ec9d03c57(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_663ad00ec9d03c57"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_663ad00ec9d03c57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_663AD00EC9D03C57,
        GROUP_NAME,
        "count_rust_w_663ad00ec9d03c57"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_663ad00ec9d03c57)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_663ad00ec9d03c57)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_663ad00ec9d03c57)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_663ad00ec9d03c57)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_663ad00ec9d03c57)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_663ad00ec9d03c57)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_663ad00ec9d03c57)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_663ad00ec9d03c57)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_663ad00ec9d03c57)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_663ad00ec9d03c57)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_663ad00ec9d03c57)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_663ad00ec9d03c57)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_663ad00ec9d03c57)]
    fn reference_663ad00ec9d03c57(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_663ad00ec9d03c57"
        );
        std::hint::black_box(result)
    }
    fn setup_native_76cac01f7f6c125e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_76CAC01F7F6C125E,
        GROUP_NAME,
        "count_javascript_da_z_76cac01f7f6c125e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_76cac01f7f6c125e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_76cac01f7f6c125e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_76cac01f7f6c125e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_76cac01f7f6c125e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_76cac01f7f6c125e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_76cac01f7f6c125e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_76cac01f7f6c125e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_76cac01f7f6c125e)]
    #[bench::space_run(args = (8usize), setup = setup_native_76cac01f7f6c125e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_76cac01f7f6c125e)]
    #[bench::alternating(args = (10usize), setup = setup_native_76cac01f7f6c125e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_76cac01f7f6c125e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_76cac01f7f6c125e)]
    fn native_76cac01f7f6c125e(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_76cac01f7f6c125e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_76cac01f7f6c125e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_76CAC01F7F6C125E, GROUP_NAME, "count_rust_da_z_76cac01f7f6c125e")]
    #[bench::empty(args = (0usize), setup = setup_rust_76cac01f7f6c125e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_76cac01f7f6c125e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_76cac01f7f6c125e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_76cac01f7f6c125e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_76cac01f7f6c125e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_76cac01f7f6c125e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_76cac01f7f6c125e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_76cac01f7f6c125e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_76cac01f7f6c125e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_76cac01f7f6c125e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_76cac01f7f6c125e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_76cac01f7f6c125e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_76cac01f7f6c125e)]
    fn rust_76cac01f7f6c125e(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_76cac01f7f6c125e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_76cac01f7f6c125e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_76CAC01F7F6C125E,
        GROUP_NAME,
        "count_rust_da_z_76cac01f7f6c125e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_76cac01f7f6c125e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_76cac01f7f6c125e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_76cac01f7f6c125e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_76cac01f7f6c125e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_76cac01f7f6c125e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_76cac01f7f6c125e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_76cac01f7f6c125e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_76cac01f7f6c125e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_76cac01f7f6c125e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_76cac01f7f6c125e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_76cac01f7f6c125e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_76cac01f7f6c125e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_76cac01f7f6c125e)]
    fn reference_76cac01f7f6c125e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_76cac01f7f6c125e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8b8702114866b95b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8B8702114866B95B,
        GROUP_NAME,
        "count_javascript_w_8b8702114866b95b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8b8702114866b95b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8b8702114866b95b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8b8702114866b95b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8b8702114866b95b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8b8702114866b95b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8b8702114866b95b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8b8702114866b95b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8b8702114866b95b)]
    #[bench::space_run(args = (8usize), setup = setup_native_8b8702114866b95b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8b8702114866b95b)]
    #[bench::alternating(args = (10usize), setup = setup_native_8b8702114866b95b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8b8702114866b95b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8b8702114866b95b)]
    fn native_8b8702114866b95b(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8b8702114866b95b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8b8702114866b95b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8B8702114866B95B, GROUP_NAME, "count_rust_w_8b8702114866b95b")]
    #[bench::empty(args = (0usize), setup = setup_rust_8b8702114866b95b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8b8702114866b95b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8b8702114866b95b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8b8702114866b95b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8b8702114866b95b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8b8702114866b95b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8b8702114866b95b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8b8702114866b95b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8b8702114866b95b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8b8702114866b95b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8b8702114866b95b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8b8702114866b95b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8b8702114866b95b)]
    fn rust_8b8702114866b95b(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8b8702114866b95b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8b8702114866b95b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8B8702114866B95B,
        GROUP_NAME,
        "count_rust_w_8b8702114866b95b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8b8702114866b95b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8b8702114866b95b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8b8702114866b95b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8b8702114866b95b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8b8702114866b95b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8b8702114866b95b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8b8702114866b95b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8b8702114866b95b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8b8702114866b95b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8b8702114866b95b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8b8702114866b95b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8b8702114866b95b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8b8702114866b95b)]
    fn reference_8b8702114866b95b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8b8702114866b95b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c1f6391ffc188476(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C1F6391FFC188476,
        GROUP_NAME,
        "count_javascript_d_c1f6391ffc188476"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c1f6391ffc188476)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c1f6391ffc188476)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c1f6391ffc188476)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c1f6391ffc188476)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c1f6391ffc188476)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c1f6391ffc188476)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c1f6391ffc188476)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c1f6391ffc188476)]
    #[bench::space_run(args = (8usize), setup = setup_native_c1f6391ffc188476)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c1f6391ffc188476)]
    #[bench::alternating(args = (10usize), setup = setup_native_c1f6391ffc188476)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c1f6391ffc188476)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c1f6391ffc188476)]
    fn native_c1f6391ffc188476(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c1f6391ffc188476"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c1f6391ffc188476(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C1F6391FFC188476, GROUP_NAME, "count_rust_d_c1f6391ffc188476")]
    #[bench::empty(args = (0usize), setup = setup_rust_c1f6391ffc188476)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c1f6391ffc188476)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c1f6391ffc188476)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c1f6391ffc188476)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c1f6391ffc188476)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c1f6391ffc188476)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c1f6391ffc188476)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c1f6391ffc188476)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c1f6391ffc188476)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c1f6391ffc188476)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c1f6391ffc188476)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c1f6391ffc188476)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c1f6391ffc188476)]
    fn rust_c1f6391ffc188476(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c1f6391ffc188476"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c1f6391ffc188476(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C1F6391FFC188476,
        GROUP_NAME,
        "count_rust_d_c1f6391ffc188476"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c1f6391ffc188476)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c1f6391ffc188476)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c1f6391ffc188476)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c1f6391ffc188476)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c1f6391ffc188476)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c1f6391ffc188476)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c1f6391ffc188476)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c1f6391ffc188476)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c1f6391ffc188476)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c1f6391ffc188476)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c1f6391ffc188476)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c1f6391ffc188476)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c1f6391ffc188476)]
    fn reference_c1f6391ffc188476(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c1f6391ffc188476"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_35431c1a384c6a05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_35431C1A384C6A05,
        GROUP_NAME,
        "count_rust_pattern_35431c1a384c6a05"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_35431c1a384c6a05)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_35431c1a384c6a05)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_35431c1a384c6a05)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_35431c1a384c6a05)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_35431c1a384c6a05)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_35431c1a384c6a05)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_35431c1a384c6a05)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_35431c1a384c6a05)]
    #[bench::space_run(args = (8usize), setup = setup_rust_35431c1a384c6a05)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_35431c1a384c6a05)]
    #[bench::alternating(args = (10usize), setup = setup_rust_35431c1a384c6a05)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_35431c1a384c6a05)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_35431c1a384c6a05)]
    fn rust_35431c1a384c6a05(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_35431c1a384c6a05"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_35431c1a384c6a05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_35431C1A384C6A05,
        GROUP_NAME,
        "count_rust_pattern_35431c1a384c6a05"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_35431c1a384c6a05)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_35431c1a384c6a05)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_35431c1a384c6a05)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_35431c1a384c6a05)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_35431c1a384c6a05)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_35431c1a384c6a05)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_35431c1a384c6a05)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_35431c1a384c6a05)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_35431c1a384c6a05)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_35431c1a384c6a05)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_35431c1a384c6a05)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_35431c1a384c6a05)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_35431c1a384c6a05)]
    fn reference_35431c1a384c6a05(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_35431c1a384c6a05"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_947fcba1d0a2993f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_947FCBA1D0A2993F,
        GROUP_NAME,
        "count_rust_a_z0_9_947fcba1d0a2993f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_947fcba1d0a2993f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_947fcba1d0a2993f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_947fcba1d0a2993f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_947fcba1d0a2993f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_947fcba1d0a2993f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_947fcba1d0a2993f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_947fcba1d0a2993f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_947fcba1d0a2993f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_947fcba1d0a2993f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_947fcba1d0a2993f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_947fcba1d0a2993f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_947fcba1d0a2993f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_947fcba1d0a2993f)]
    fn rust_947fcba1d0a2993f(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_947fcba1d0a2993f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_947fcba1d0a2993f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_947FCBA1D0A2993F,
        GROUP_NAME,
        "count_rust_a_z0_9_947fcba1d0a2993f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_947fcba1d0a2993f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_947fcba1d0a2993f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_947fcba1d0a2993f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_947fcba1d0a2993f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_947fcba1d0a2993f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_947fcba1d0a2993f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_947fcba1d0a2993f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_947fcba1d0a2993f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_947fcba1d0a2993f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_947fcba1d0a2993f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_947fcba1d0a2993f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_947fcba1d0a2993f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_947fcba1d0a2993f)]
    fn reference_947fcba1d0a2993f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_947fcba1d0a2993f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d29c3310f3e8f459(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D29C3310F3E8F459,
        GROUP_NAME,
        "count_javascript_pattern_d29c3310f3e8f459"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d29c3310f3e8f459)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d29c3310f3e8f459)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d29c3310f3e8f459)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d29c3310f3e8f459)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d29c3310f3e8f459)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d29c3310f3e8f459)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d29c3310f3e8f459)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d29c3310f3e8f459)]
    #[bench::space_run(args = (8usize), setup = setup_native_d29c3310f3e8f459)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d29c3310f3e8f459)]
    #[bench::alternating(args = (10usize), setup = setup_native_d29c3310f3e8f459)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d29c3310f3e8f459)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d29c3310f3e8f459)]
    fn native_d29c3310f3e8f459(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d29c3310f3e8f459"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d29c3310f3e8f459(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D29C3310F3E8F459,
        GROUP_NAME,
        "count_rust_pattern_d29c3310f3e8f459"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d29c3310f3e8f459)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d29c3310f3e8f459)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d29c3310f3e8f459)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d29c3310f3e8f459)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d29c3310f3e8f459)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d29c3310f3e8f459)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d29c3310f3e8f459)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d29c3310f3e8f459)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d29c3310f3e8f459)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d29c3310f3e8f459)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d29c3310f3e8f459)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d29c3310f3e8f459)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d29c3310f3e8f459)]
    fn rust_d29c3310f3e8f459(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d29c3310f3e8f459"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d29c3310f3e8f459(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D29C3310F3E8F459,
        GROUP_NAME,
        "count_rust_pattern_d29c3310f3e8f459"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d29c3310f3e8f459)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d29c3310f3e8f459)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d29c3310f3e8f459)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d29c3310f3e8f459)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d29c3310f3e8f459)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d29c3310f3e8f459)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d29c3310f3e8f459)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d29c3310f3e8f459)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d29c3310f3e8f459)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d29c3310f3e8f459)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d29c3310f3e8f459)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d29c3310f3e8f459)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d29c3310f3e8f459)]
    fn reference_d29c3310f3e8f459(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d29c3310f3e8f459"
        );
        std::hint::black_box(result)
    }
    fn setup_native_02826566ec0ede60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_02826566EC0EDE60,
        GROUP_NAME,
        "count_javascript_s_at_generator_next_02826566ec0ede60"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_02826566ec0ede60)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_02826566ec0ede60)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_02826566ec0ede60)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_02826566ec0ede60)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_02826566ec0ede60)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_02826566ec0ede60)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_02826566ec0ede60)]
    #[bench::zero_run(args = (7usize), setup = setup_native_02826566ec0ede60)]
    #[bench::space_run(args = (8usize), setup = setup_native_02826566ec0ede60)]
    #[bench::newline_run(args = (9usize), setup = setup_native_02826566ec0ede60)]
    #[bench::alternating(args = (10usize), setup = setup_native_02826566ec0ede60)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_02826566ec0ede60)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_02826566ec0ede60)]
    fn native_02826566ec0ede60(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_02826566ec0ede60"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_02826566ec0ede60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_02826566EC0EDE60,
        GROUP_NAME,
        "count_rust_s_at_generator_next_02826566ec0ede60"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_02826566ec0ede60)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_02826566ec0ede60)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_02826566ec0ede60)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_02826566ec0ede60)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_02826566ec0ede60)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_02826566ec0ede60)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_02826566ec0ede60)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_02826566ec0ede60)]
    #[bench::space_run(args = (8usize), setup = setup_rust_02826566ec0ede60)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_02826566ec0ede60)]
    #[bench::alternating(args = (10usize), setup = setup_rust_02826566ec0ede60)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_02826566ec0ede60)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_02826566ec0ede60)]
    fn rust_02826566ec0ede60(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_02826566ec0ede60"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_02826566ec0ede60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_02826566EC0EDE60,
        GROUP_NAME,
        "count_rust_s_at_generator_next_02826566ec0ede60"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_02826566ec0ede60)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_02826566ec0ede60)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_02826566ec0ede60)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_02826566ec0ede60)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_02826566ec0ede60)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_02826566ec0ede60)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_02826566ec0ede60)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_02826566ec0ede60)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_02826566ec0ede60)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_02826566ec0ede60)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_02826566ec0ede60)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_02826566ec0ede60)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_02826566ec0ede60)]
    fn reference_02826566ec0ede60(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_02826566ec0ede60"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0371c7d04bd87528(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0371C7D04BD87528,
        GROUP_NAME,
        "count_javascript_s_at_0371c7d04bd87528"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0371c7d04bd87528)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0371c7d04bd87528)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0371c7d04bd87528)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0371c7d04bd87528)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0371c7d04bd87528)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0371c7d04bd87528)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0371c7d04bd87528)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0371c7d04bd87528)]
    #[bench::space_run(args = (8usize), setup = setup_native_0371c7d04bd87528)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0371c7d04bd87528)]
    #[bench::alternating(args = (10usize), setup = setup_native_0371c7d04bd87528)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0371c7d04bd87528)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0371c7d04bd87528)]
    fn native_0371c7d04bd87528(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0371c7d04bd87528"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0371c7d04bd87528(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0371C7D04BD87528, GROUP_NAME, "count_rust_s_at_0371c7d04bd87528")]
    #[bench::empty(args = (0usize), setup = setup_rust_0371c7d04bd87528)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0371c7d04bd87528)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0371c7d04bd87528)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0371c7d04bd87528)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0371c7d04bd87528)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0371c7d04bd87528)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0371c7d04bd87528)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0371c7d04bd87528)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0371c7d04bd87528)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0371c7d04bd87528)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0371c7d04bd87528)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0371c7d04bd87528)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0371c7d04bd87528)]
    fn rust_0371c7d04bd87528(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0371c7d04bd87528"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0371c7d04bd87528(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0371C7D04BD87528,
        GROUP_NAME,
        "count_rust_s_at_0371c7d04bd87528"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0371c7d04bd87528)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0371c7d04bd87528)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0371c7d04bd87528)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0371c7d04bd87528)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0371c7d04bd87528)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0371c7d04bd87528)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0371c7d04bd87528)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0371c7d04bd87528)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0371c7d04bd87528)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0371c7d04bd87528)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0371c7d04bd87528)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0371c7d04bd87528)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0371c7d04bd87528)]
    fn reference_0371c7d04bd87528(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0371c7d04bd87528"
        );
        std::hint::black_box(result)
    }
    fn setup_native_08c1b7a86cf16ed9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_08C1B7A86CF16ED9,
        GROUP_NAME,
        "count_javascript_w_08c1b7a86cf16ed9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_08c1b7a86cf16ed9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_08c1b7a86cf16ed9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_08c1b7a86cf16ed9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_08c1b7a86cf16ed9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_08c1b7a86cf16ed9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_08c1b7a86cf16ed9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_08c1b7a86cf16ed9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_08c1b7a86cf16ed9)]
    #[bench::space_run(args = (8usize), setup = setup_native_08c1b7a86cf16ed9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_08c1b7a86cf16ed9)]
    #[bench::alternating(args = (10usize), setup = setup_native_08c1b7a86cf16ed9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_08c1b7a86cf16ed9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_08c1b7a86cf16ed9)]
    fn native_08c1b7a86cf16ed9(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_08c1b7a86cf16ed9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_08c1b7a86cf16ed9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_08C1B7A86CF16ED9, GROUP_NAME, "count_rust_w_08c1b7a86cf16ed9")]
    #[bench::empty(args = (0usize), setup = setup_rust_08c1b7a86cf16ed9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_08c1b7a86cf16ed9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_08c1b7a86cf16ed9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_08c1b7a86cf16ed9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_08c1b7a86cf16ed9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_08c1b7a86cf16ed9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_08c1b7a86cf16ed9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_08c1b7a86cf16ed9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_08c1b7a86cf16ed9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_08c1b7a86cf16ed9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_08c1b7a86cf16ed9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_08c1b7a86cf16ed9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_08c1b7a86cf16ed9)]
    fn rust_08c1b7a86cf16ed9(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_08c1b7a86cf16ed9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08c1b7a86cf16ed9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08C1B7A86CF16ED9,
        GROUP_NAME,
        "count_rust_w_08c1b7a86cf16ed9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08c1b7a86cf16ed9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08c1b7a86cf16ed9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08c1b7a86cf16ed9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08c1b7a86cf16ed9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08c1b7a86cf16ed9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08c1b7a86cf16ed9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08c1b7a86cf16ed9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08c1b7a86cf16ed9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08c1b7a86cf16ed9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08c1b7a86cf16ed9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08c1b7a86cf16ed9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08c1b7a86cf16ed9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08c1b7a86cf16ed9)]
    fn reference_08c1b7a86cf16ed9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08c1b7a86cf16ed9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_50fe48852f9e7c1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_50FE48852F9E7C1D,
        GROUP_NAME,
        "count_javascript_s_at_anonymous_50fe48852f9e7c1d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_50fe48852f9e7c1d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_50fe48852f9e7c1d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_50fe48852f9e7c1d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_50fe48852f9e7c1d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_50fe48852f9e7c1d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_50fe48852f9e7c1d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_50fe48852f9e7c1d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_50fe48852f9e7c1d)]
    #[bench::space_run(args = (8usize), setup = setup_native_50fe48852f9e7c1d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_50fe48852f9e7c1d)]
    #[bench::alternating(args = (10usize), setup = setup_native_50fe48852f9e7c1d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_50fe48852f9e7c1d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_50fe48852f9e7c1d)]
    fn native_50fe48852f9e7c1d(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_50fe48852f9e7c1d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_50fe48852f9e7c1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_50FE48852F9E7C1D,
        GROUP_NAME,
        "count_rust_s_at_anonymous_50fe48852f9e7c1d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_50fe48852f9e7c1d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_50fe48852f9e7c1d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_50fe48852f9e7c1d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_50fe48852f9e7c1d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_50fe48852f9e7c1d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_50fe48852f9e7c1d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_50fe48852f9e7c1d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_50fe48852f9e7c1d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_50fe48852f9e7c1d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_50fe48852f9e7c1d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_50fe48852f9e7c1d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_50fe48852f9e7c1d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_50fe48852f9e7c1d)]
    fn rust_50fe48852f9e7c1d(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_50fe48852f9e7c1d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_50fe48852f9e7c1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_50FE48852F9E7C1D,
        GROUP_NAME,
        "count_rust_s_at_anonymous_50fe48852f9e7c1d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_50fe48852f9e7c1d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_50fe48852f9e7c1d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_50fe48852f9e7c1d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_50fe48852f9e7c1d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_50fe48852f9e7c1d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_50fe48852f9e7c1d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_50fe48852f9e7c1d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_50fe48852f9e7c1d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_50fe48852f9e7c1d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_50fe48852f9e7c1d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_50fe48852f9e7c1d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_50fe48852f9e7c1d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_50fe48852f9e7c1d)]
    fn reference_50fe48852f9e7c1d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_50fe48852f9e7c1d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_53d738259f9586b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_53D738259F9586B3,
        GROUP_NAME,
        "count_javascript_s_at_next_native_53d738259f9586b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_53d738259f9586b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_53d738259f9586b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_53d738259f9586b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_53d738259f9586b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_53d738259f9586b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_53d738259f9586b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_53d738259f9586b3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_53d738259f9586b3)]
    #[bench::space_run(args = (8usize), setup = setup_native_53d738259f9586b3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_53d738259f9586b3)]
    #[bench::alternating(args = (10usize), setup = setup_native_53d738259f9586b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_53d738259f9586b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_53d738259f9586b3)]
    fn native_53d738259f9586b3(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_53d738259f9586b3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_53d738259f9586b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_53D738259F9586B3,
        GROUP_NAME,
        "count_rust_s_at_next_native_53d738259f9586b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_53d738259f9586b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_53d738259f9586b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_53d738259f9586b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_53d738259f9586b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_53d738259f9586b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_53d738259f9586b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_53d738259f9586b3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_53d738259f9586b3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_53d738259f9586b3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_53d738259f9586b3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_53d738259f9586b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_53d738259f9586b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_53d738259f9586b3)]
    fn rust_53d738259f9586b3(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_53d738259f9586b3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_53d738259f9586b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_53D738259F9586B3,
        GROUP_NAME,
        "count_rust_s_at_next_native_53d738259f9586b3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_53d738259f9586b3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_53d738259f9586b3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_53d738259f9586b3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_53d738259f9586b3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_53d738259f9586b3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_53d738259f9586b3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_53d738259f9586b3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_53d738259f9586b3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_53d738259f9586b3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_53d738259f9586b3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_53d738259f9586b3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_53d738259f9586b3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_53d738259f9586b3)]
    fn reference_53d738259f9586b3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_53d738259f9586b3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_adead1595dabc817(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ADEAD1595DABC817,
        GROUP_NAME,
        "count_javascript_d_adead1595dabc817"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_adead1595dabc817)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_adead1595dabc817)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_adead1595dabc817)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_adead1595dabc817)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_adead1595dabc817)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_adead1595dabc817)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_adead1595dabc817)]
    #[bench::zero_run(args = (7usize), setup = setup_native_adead1595dabc817)]
    #[bench::space_run(args = (8usize), setup = setup_native_adead1595dabc817)]
    #[bench::newline_run(args = (9usize), setup = setup_native_adead1595dabc817)]
    #[bench::alternating(args = (10usize), setup = setup_native_adead1595dabc817)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_adead1595dabc817)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_adead1595dabc817)]
    fn native_adead1595dabc817(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_adead1595dabc817"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_adead1595dabc817(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_ADEAD1595DABC817, GROUP_NAME, "count_rust_d_adead1595dabc817")]
    #[bench::empty(args = (0usize), setup = setup_rust_adead1595dabc817)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_adead1595dabc817)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_adead1595dabc817)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_adead1595dabc817)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_adead1595dabc817)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_adead1595dabc817)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_adead1595dabc817)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_adead1595dabc817)]
    #[bench::space_run(args = (8usize), setup = setup_rust_adead1595dabc817)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_adead1595dabc817)]
    #[bench::alternating(args = (10usize), setup = setup_rust_adead1595dabc817)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_adead1595dabc817)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_adead1595dabc817)]
    fn rust_adead1595dabc817(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_adead1595dabc817"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_adead1595dabc817(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ADEAD1595DABC817,
        GROUP_NAME,
        "count_rust_d_adead1595dabc817"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_adead1595dabc817)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_adead1595dabc817)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_adead1595dabc817)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_adead1595dabc817)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_adead1595dabc817)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_adead1595dabc817)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_adead1595dabc817)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_adead1595dabc817)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_adead1595dabc817)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_adead1595dabc817)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_adead1595dabc817)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_adead1595dabc817)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_adead1595dabc817)]
    fn reference_adead1595dabc817(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_adead1595dabc817"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2584fab59aa4c734(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2584FAB59AA4C734,
        GROUP_NAME,
        "count_rust_tgz_0_9a_f_2584fab59aa4c734"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2584fab59aa4c734)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2584fab59aa4c734)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2584fab59aa4c734)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2584fab59aa4c734)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2584fab59aa4c734)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2584fab59aa4c734)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2584fab59aa4c734)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2584fab59aa4c734)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2584fab59aa4c734)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2584fab59aa4c734)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2584fab59aa4c734)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2584fab59aa4c734)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2584fab59aa4c734)]
    fn rust_2584fab59aa4c734(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2584fab59aa4c734"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2584fab59aa4c734(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2584FAB59AA4C734,
        GROUP_NAME,
        "count_rust_tgz_0_9a_f_2584fab59aa4c734"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2584fab59aa4c734)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2584fab59aa4c734)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2584fab59aa4c734)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2584fab59aa4c734)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2584fab59aa4c734)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2584fab59aa4c734)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2584fab59aa4c734)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2584fab59aa4c734)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2584fab59aa4c734)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2584fab59aa4c734)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2584fab59aa4c734)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2584fab59aa4c734)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2584fab59aa4c734)]
    fn reference_2584fab59aa4c734(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2584fab59aa4c734"
        );
        std::hint::black_box(result)
    }
    fn setup_native_08a5ea4e3c096152(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_08A5EA4E3C096152,
        GROUP_NAME,
        "count_javascript_s_at_s_08a5ea4e3c096152"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_08a5ea4e3c096152)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_08a5ea4e3c096152)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_08a5ea4e3c096152)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_08a5ea4e3c096152)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_08a5ea4e3c096152)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_08a5ea4e3c096152)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_08a5ea4e3c096152)]
    #[bench::zero_run(args = (7usize), setup = setup_native_08a5ea4e3c096152)]
    #[bench::space_run(args = (8usize), setup = setup_native_08a5ea4e3c096152)]
    #[bench::newline_run(args = (9usize), setup = setup_native_08a5ea4e3c096152)]
    #[bench::alternating(args = (10usize), setup = setup_native_08a5ea4e3c096152)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_08a5ea4e3c096152)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_08a5ea4e3c096152)]
    fn native_08a5ea4e3c096152(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_08a5ea4e3c096152"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_08a5ea4e3c096152(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_08A5EA4E3C096152,
        GROUP_NAME,
        "count_rust_s_at_s_08a5ea4e3c096152"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_08a5ea4e3c096152)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_08a5ea4e3c096152)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_08a5ea4e3c096152)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_08a5ea4e3c096152)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_08a5ea4e3c096152)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_08a5ea4e3c096152)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_08a5ea4e3c096152)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_08a5ea4e3c096152)]
    #[bench::space_run(args = (8usize), setup = setup_rust_08a5ea4e3c096152)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_08a5ea4e3c096152)]
    #[bench::alternating(args = (10usize), setup = setup_rust_08a5ea4e3c096152)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_08a5ea4e3c096152)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_08a5ea4e3c096152)]
    fn rust_08a5ea4e3c096152(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_08a5ea4e3c096152"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08a5ea4e3c096152(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08A5EA4E3C096152,
        GROUP_NAME,
        "count_rust_s_at_s_08a5ea4e3c096152"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08a5ea4e3c096152)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08a5ea4e3c096152)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08a5ea4e3c096152)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08a5ea4e3c096152)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08a5ea4e3c096152)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08a5ea4e3c096152)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08a5ea4e3c096152)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08a5ea4e3c096152)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08a5ea4e3c096152)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08a5ea4e3c096152)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08a5ea4e3c096152)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08a5ea4e3c096152)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08a5ea4e3c096152)]
    fn reference_08a5ea4e3c096152(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08a5ea4e3c096152"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e0921674e4de72af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E0921674E4DE72AF,
        GROUP_NAME,
        "count_javascript_d_d_e0921674e4de72af"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e0921674e4de72af)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e0921674e4de72af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e0921674e4de72af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e0921674e4de72af)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e0921674e4de72af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e0921674e4de72af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e0921674e4de72af)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e0921674e4de72af)]
    #[bench::space_run(args = (8usize), setup = setup_native_e0921674e4de72af)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e0921674e4de72af)]
    #[bench::alternating(args = (10usize), setup = setup_native_e0921674e4de72af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e0921674e4de72af)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e0921674e4de72af)]
    fn native_e0921674e4de72af(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e0921674e4de72af"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e0921674e4de72af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E0921674E4DE72AF, GROUP_NAME, "count_rust_d_d_e0921674e4de72af")]
    #[bench::empty(args = (0usize), setup = setup_rust_e0921674e4de72af)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e0921674e4de72af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e0921674e4de72af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e0921674e4de72af)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e0921674e4de72af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e0921674e4de72af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e0921674e4de72af)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e0921674e4de72af)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e0921674e4de72af)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e0921674e4de72af)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e0921674e4de72af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e0921674e4de72af)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e0921674e4de72af)]
    fn rust_e0921674e4de72af(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e0921674e4de72af"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0921674e4de72af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0921674E4DE72AF,
        GROUP_NAME,
        "count_rust_d_d_e0921674e4de72af"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0921674e4de72af)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0921674e4de72af)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0921674e4de72af)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0921674e4de72af)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0921674e4de72af)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0921674e4de72af)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0921674e4de72af)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0921674e4de72af)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0921674e4de72af)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0921674e4de72af)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0921674e4de72af)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0921674e4de72af)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0921674e4de72af)]
    fn reference_e0921674e4de72af(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0921674e4de72af"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eef5f27f0dc80dec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EEF5F27F0DC80DEC,
        GROUP_NAME,
        "count_javascript_d_d_eef5f27f0dc80dec"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eef5f27f0dc80dec)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eef5f27f0dc80dec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eef5f27f0dc80dec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eef5f27f0dc80dec)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eef5f27f0dc80dec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eef5f27f0dc80dec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eef5f27f0dc80dec)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eef5f27f0dc80dec)]
    #[bench::space_run(args = (8usize), setup = setup_native_eef5f27f0dc80dec)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eef5f27f0dc80dec)]
    #[bench::alternating(args = (10usize), setup = setup_native_eef5f27f0dc80dec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eef5f27f0dc80dec)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eef5f27f0dc80dec)]
    fn native_eef5f27f0dc80dec(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eef5f27f0dc80dec"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eef5f27f0dc80dec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EEF5F27F0DC80DEC, GROUP_NAME, "count_rust_d_d_eef5f27f0dc80dec")]
    #[bench::empty(args = (0usize), setup = setup_rust_eef5f27f0dc80dec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eef5f27f0dc80dec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eef5f27f0dc80dec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eef5f27f0dc80dec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eef5f27f0dc80dec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eef5f27f0dc80dec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eef5f27f0dc80dec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eef5f27f0dc80dec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eef5f27f0dc80dec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eef5f27f0dc80dec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eef5f27f0dc80dec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eef5f27f0dc80dec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eef5f27f0dc80dec)]
    fn rust_eef5f27f0dc80dec(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eef5f27f0dc80dec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eef5f27f0dc80dec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EEF5F27F0DC80DEC,
        GROUP_NAME,
        "count_rust_d_d_eef5f27f0dc80dec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eef5f27f0dc80dec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eef5f27f0dc80dec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eef5f27f0dc80dec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eef5f27f0dc80dec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eef5f27f0dc80dec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eef5f27f0dc80dec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eef5f27f0dc80dec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eef5f27f0dc80dec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eef5f27f0dc80dec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eef5f27f0dc80dec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eef5f27f0dc80dec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eef5f27f0dc80dec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eef5f27f0dc80dec)]
    fn reference_eef5f27f0dc80dec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eef5f27f0dc80dec"
        );
        std::hint::black_box(result)
    }
    fn setup_native_76e134f4e2ebaf28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_76E134F4E2EBAF28,
        GROUP_NAME,
        "count_javascript_d_d_d_76e134f4e2ebaf28"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_76e134f4e2ebaf28)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_76e134f4e2ebaf28)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_76e134f4e2ebaf28)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_76e134f4e2ebaf28)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_76e134f4e2ebaf28)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_76e134f4e2ebaf28)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_76e134f4e2ebaf28)]
    #[bench::zero_run(args = (7usize), setup = setup_native_76e134f4e2ebaf28)]
    #[bench::space_run(args = (8usize), setup = setup_native_76e134f4e2ebaf28)]
    #[bench::newline_run(args = (9usize), setup = setup_native_76e134f4e2ebaf28)]
    #[bench::alternating(args = (10usize), setup = setup_native_76e134f4e2ebaf28)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_76e134f4e2ebaf28)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_76e134f4e2ebaf28)]
    fn native_76e134f4e2ebaf28(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_76e134f4e2ebaf28"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_76e134f4e2ebaf28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_76E134F4E2EBAF28, GROUP_NAME, "count_rust_d_d_d_76e134f4e2ebaf28")]
    #[bench::empty(args = (0usize), setup = setup_rust_76e134f4e2ebaf28)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_76e134f4e2ebaf28)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_76e134f4e2ebaf28)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_76e134f4e2ebaf28)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_76e134f4e2ebaf28)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_76e134f4e2ebaf28)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_76e134f4e2ebaf28)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_76e134f4e2ebaf28)]
    #[bench::space_run(args = (8usize), setup = setup_rust_76e134f4e2ebaf28)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_76e134f4e2ebaf28)]
    #[bench::alternating(args = (10usize), setup = setup_rust_76e134f4e2ebaf28)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_76e134f4e2ebaf28)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_76e134f4e2ebaf28)]
    fn rust_76e134f4e2ebaf28(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_76e134f4e2ebaf28"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_76e134f4e2ebaf28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_76E134F4E2EBAF28,
        GROUP_NAME,
        "count_rust_d_d_d_76e134f4e2ebaf28"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_76e134f4e2ebaf28)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_76e134f4e2ebaf28)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_76e134f4e2ebaf28)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_76e134f4e2ebaf28)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_76e134f4e2ebaf28)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_76e134f4e2ebaf28)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_76e134f4e2ebaf28)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_76e134f4e2ebaf28)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_76e134f4e2ebaf28)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_76e134f4e2ebaf28)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_76e134f4e2ebaf28)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_76e134f4e2ebaf28)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_76e134f4e2ebaf28)]
    fn reference_76e134f4e2ebaf28(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_76e134f4e2ebaf28"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ec5c081d967a7164(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EC5C081D967A7164,
        GROUP_NAME,
        "count_javascript_d_d_d_ec5c081d967a7164"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ec5c081d967a7164)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ec5c081d967a7164)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ec5c081d967a7164)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ec5c081d967a7164)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ec5c081d967a7164)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ec5c081d967a7164)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ec5c081d967a7164)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ec5c081d967a7164)]
    #[bench::space_run(args = (8usize), setup = setup_native_ec5c081d967a7164)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ec5c081d967a7164)]
    #[bench::alternating(args = (10usize), setup = setup_native_ec5c081d967a7164)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ec5c081d967a7164)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ec5c081d967a7164)]
    fn native_ec5c081d967a7164(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ec5c081d967a7164"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec5c081d967a7164(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EC5C081D967A7164, GROUP_NAME, "count_rust_d_d_d_ec5c081d967a7164")]
    #[bench::empty(args = (0usize), setup = setup_rust_ec5c081d967a7164)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec5c081d967a7164)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec5c081d967a7164)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec5c081d967a7164)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec5c081d967a7164)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec5c081d967a7164)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec5c081d967a7164)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec5c081d967a7164)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec5c081d967a7164)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec5c081d967a7164)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec5c081d967a7164)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec5c081d967a7164)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec5c081d967a7164)]
    fn rust_ec5c081d967a7164(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec5c081d967a7164"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec5c081d967a7164(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC5C081D967A7164,
        GROUP_NAME,
        "count_rust_d_d_d_ec5c081d967a7164"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec5c081d967a7164)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec5c081d967a7164)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec5c081d967a7164)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec5c081d967a7164)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec5c081d967a7164)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec5c081d967a7164)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec5c081d967a7164)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec5c081d967a7164)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec5c081d967a7164)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec5c081d967a7164)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec5c081d967a7164)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec5c081d967a7164)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec5c081d967a7164)]
    fn reference_ec5c081d967a7164(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec5c081d967a7164"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ce99d3888d2bab66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CE99D3888D2BAB66,
        GROUP_NAME,
        "count_javascript_w_ce99d3888d2bab66"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ce99d3888d2bab66)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ce99d3888d2bab66)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ce99d3888d2bab66)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ce99d3888d2bab66)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ce99d3888d2bab66)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ce99d3888d2bab66)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ce99d3888d2bab66)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ce99d3888d2bab66)]
    #[bench::space_run(args = (8usize), setup = setup_native_ce99d3888d2bab66)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ce99d3888d2bab66)]
    #[bench::alternating(args = (10usize), setup = setup_native_ce99d3888d2bab66)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ce99d3888d2bab66)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ce99d3888d2bab66)]
    fn native_ce99d3888d2bab66(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ce99d3888d2bab66"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ce99d3888d2bab66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CE99D3888D2BAB66, GROUP_NAME, "count_rust_w_ce99d3888d2bab66")]
    #[bench::empty(args = (0usize), setup = setup_rust_ce99d3888d2bab66)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ce99d3888d2bab66)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ce99d3888d2bab66)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ce99d3888d2bab66)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ce99d3888d2bab66)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ce99d3888d2bab66)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ce99d3888d2bab66)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ce99d3888d2bab66)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ce99d3888d2bab66)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ce99d3888d2bab66)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ce99d3888d2bab66)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ce99d3888d2bab66)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ce99d3888d2bab66)]
    fn rust_ce99d3888d2bab66(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ce99d3888d2bab66"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ce99d3888d2bab66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CE99D3888D2BAB66,
        GROUP_NAME,
        "count_rust_w_ce99d3888d2bab66"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ce99d3888d2bab66)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ce99d3888d2bab66)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ce99d3888d2bab66)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ce99d3888d2bab66)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ce99d3888d2bab66)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ce99d3888d2bab66)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ce99d3888d2bab66)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ce99d3888d2bab66)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ce99d3888d2bab66)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ce99d3888d2bab66)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ce99d3888d2bab66)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ce99d3888d2bab66)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ce99d3888d2bab66)]
    fn reference_ce99d3888d2bab66(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ce99d3888d2bab66"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7332a15647e2b708(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7332A15647E2B708,
        GROUP_NAME,
        "count_javascript_w_w_json_7332a15647e2b708"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7332a15647e2b708)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7332a15647e2b708)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7332a15647e2b708)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7332a15647e2b708)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7332a15647e2b708)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7332a15647e2b708)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7332a15647e2b708)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7332a15647e2b708)]
    #[bench::space_run(args = (8usize), setup = setup_native_7332a15647e2b708)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7332a15647e2b708)]
    #[bench::alternating(args = (10usize), setup = setup_native_7332a15647e2b708)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7332a15647e2b708)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7332a15647e2b708)]
    fn native_7332a15647e2b708(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7332a15647e2b708"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7332a15647e2b708(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7332A15647E2B708,
        GROUP_NAME,
        "count_rust_w_w_json_7332a15647e2b708"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7332a15647e2b708)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7332a15647e2b708)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7332a15647e2b708)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7332a15647e2b708)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7332a15647e2b708)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7332a15647e2b708)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7332a15647e2b708)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7332a15647e2b708)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7332a15647e2b708)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7332a15647e2b708)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7332a15647e2b708)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7332a15647e2b708)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7332a15647e2b708)]
    fn rust_7332a15647e2b708(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7332a15647e2b708"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7332a15647e2b708(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7332A15647E2B708,
        GROUP_NAME,
        "count_rust_w_w_json_7332a15647e2b708"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7332a15647e2b708)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7332a15647e2b708)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7332a15647e2b708)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7332a15647e2b708)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7332a15647e2b708)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7332a15647e2b708)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7332a15647e2b708)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7332a15647e2b708)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7332a15647e2b708)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7332a15647e2b708)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7332a15647e2b708)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7332a15647e2b708)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7332a15647e2b708)]
    fn reference_7332a15647e2b708(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7332a15647e2b708"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e3094ab597664bea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E3094AB597664BEA,
        GROUP_NAME,
        "count_javascript_s_at_new_promise_e3094ab597664bea"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e3094ab597664bea)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e3094ab597664bea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e3094ab597664bea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e3094ab597664bea)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e3094ab597664bea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e3094ab597664bea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e3094ab597664bea)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e3094ab597664bea)]
    #[bench::space_run(args = (8usize), setup = setup_native_e3094ab597664bea)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e3094ab597664bea)]
    #[bench::alternating(args = (10usize), setup = setup_native_e3094ab597664bea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e3094ab597664bea)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e3094ab597664bea)]
    fn native_e3094ab597664bea(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e3094ab597664bea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e3094ab597664bea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E3094AB597664BEA,
        GROUP_NAME,
        "count_rust_s_at_new_promise_e3094ab597664bea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e3094ab597664bea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e3094ab597664bea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e3094ab597664bea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e3094ab597664bea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e3094ab597664bea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e3094ab597664bea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e3094ab597664bea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e3094ab597664bea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e3094ab597664bea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e3094ab597664bea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e3094ab597664bea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e3094ab597664bea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e3094ab597664bea)]
    fn rust_e3094ab597664bea(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e3094ab597664bea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e3094ab597664bea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E3094AB597664BEA,
        GROUP_NAME,
        "count_rust_s_at_new_promise_e3094ab597664bea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e3094ab597664bea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e3094ab597664bea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e3094ab597664bea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e3094ab597664bea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e3094ab597664bea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e3094ab597664bea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e3094ab597664bea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e3094ab597664bea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e3094ab597664bea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e3094ab597664bea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e3094ab597664bea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e3094ab597664bea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e3094ab597664bea)]
    fn reference_e3094ab597664bea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e3094ab597664bea"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dfc3735d90378923(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DFC3735D90378923,
        GROUP_NAME,
        "count_javascript_d_4_d_2_dfc3735d90378923"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dfc3735d90378923)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dfc3735d90378923)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dfc3735d90378923)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dfc3735d90378923)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dfc3735d90378923)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dfc3735d90378923)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dfc3735d90378923)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dfc3735d90378923)]
    #[bench::space_run(args = (8usize), setup = setup_native_dfc3735d90378923)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dfc3735d90378923)]
    #[bench::alternating(args = (10usize), setup = setup_native_dfc3735d90378923)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dfc3735d90378923)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dfc3735d90378923)]
    fn native_dfc3735d90378923(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dfc3735d90378923"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dfc3735d90378923(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DFC3735D90378923,
        GROUP_NAME,
        "count_rust_d_4_d_2_dfc3735d90378923"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dfc3735d90378923)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dfc3735d90378923)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dfc3735d90378923)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dfc3735d90378923)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dfc3735d90378923)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dfc3735d90378923)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dfc3735d90378923)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dfc3735d90378923)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dfc3735d90378923)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dfc3735d90378923)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dfc3735d90378923)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dfc3735d90378923)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dfc3735d90378923)]
    fn rust_dfc3735d90378923(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dfc3735d90378923"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dfc3735d90378923(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DFC3735D90378923,
        GROUP_NAME,
        "count_rust_d_4_d_2_dfc3735d90378923"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dfc3735d90378923)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dfc3735d90378923)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dfc3735d90378923)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dfc3735d90378923)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dfc3735d90378923)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dfc3735d90378923)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dfc3735d90378923)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dfc3735d90378923)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dfc3735d90378923)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dfc3735d90378923)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dfc3735d90378923)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dfc3735d90378923)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dfc3735d90378923)]
    fn reference_dfc3735d90378923(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dfc3735d90378923"
        );
        std::hint::black_box(result)
    }
    fn setup_native_45399634a93f2d83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_45399634A93F2D83,
        GROUP_NAME,
        "count_javascript_d_4_d_2_45399634a93f2d83"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_45399634a93f2d83)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_45399634a93f2d83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_45399634a93f2d83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_45399634a93f2d83)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_45399634a93f2d83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_45399634a93f2d83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_45399634a93f2d83)]
    #[bench::zero_run(args = (7usize), setup = setup_native_45399634a93f2d83)]
    #[bench::space_run(args = (8usize), setup = setup_native_45399634a93f2d83)]
    #[bench::newline_run(args = (9usize), setup = setup_native_45399634a93f2d83)]
    #[bench::alternating(args = (10usize), setup = setup_native_45399634a93f2d83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_45399634a93f2d83)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_45399634a93f2d83)]
    fn native_45399634a93f2d83(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_45399634a93f2d83"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_45399634a93f2d83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_45399634A93F2D83,
        GROUP_NAME,
        "count_rust_d_4_d_2_45399634a93f2d83"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_45399634a93f2d83)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_45399634a93f2d83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_45399634a93f2d83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_45399634a93f2d83)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_45399634a93f2d83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_45399634a93f2d83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_45399634a93f2d83)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_45399634a93f2d83)]
    #[bench::space_run(args = (8usize), setup = setup_rust_45399634a93f2d83)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_45399634a93f2d83)]
    #[bench::alternating(args = (10usize), setup = setup_rust_45399634a93f2d83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_45399634a93f2d83)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_45399634a93f2d83)]
    fn rust_45399634a93f2d83(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_45399634a93f2d83"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_45399634a93f2d83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_45399634A93F2D83,
        GROUP_NAME,
        "count_rust_d_4_d_2_45399634a93f2d83"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_45399634a93f2d83)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_45399634a93f2d83)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_45399634a93f2d83)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_45399634a93f2d83)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_45399634a93f2d83)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_45399634a93f2d83)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_45399634a93f2d83)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_45399634a93f2d83)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_45399634a93f2d83)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_45399634a93f2d83)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_45399634a93f2d83)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_45399634a93f2d83)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_45399634a93f2d83)]
    fn reference_45399634a93f2d83(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_45399634a93f2d83"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dec7067292439a69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DEC7067292439A69,
        GROUP_NAME,
        "count_javascript_3_dec7067292439a69"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dec7067292439a69)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dec7067292439a69)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dec7067292439a69)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dec7067292439a69)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dec7067292439a69)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dec7067292439a69)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dec7067292439a69)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dec7067292439a69)]
    #[bench::space_run(args = (8usize), setup = setup_native_dec7067292439a69)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dec7067292439a69)]
    #[bench::alternating(args = (10usize), setup = setup_native_dec7067292439a69)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dec7067292439a69)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dec7067292439a69)]
    fn native_dec7067292439a69(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dec7067292439a69"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dec7067292439a69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DEC7067292439A69, GROUP_NAME, "count_rust_3_dec7067292439a69")]
    #[bench::empty(args = (0usize), setup = setup_rust_dec7067292439a69)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dec7067292439a69)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dec7067292439a69)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dec7067292439a69)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dec7067292439a69)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dec7067292439a69)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dec7067292439a69)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dec7067292439a69)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dec7067292439a69)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dec7067292439a69)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dec7067292439a69)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dec7067292439a69)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dec7067292439a69)]
    fn rust_dec7067292439a69(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dec7067292439a69"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dec7067292439a69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DEC7067292439A69,
        GROUP_NAME,
        "count_rust_3_dec7067292439a69"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dec7067292439a69)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dec7067292439a69)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dec7067292439a69)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dec7067292439a69)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dec7067292439a69)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dec7067292439a69)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dec7067292439a69)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dec7067292439a69)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dec7067292439a69)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dec7067292439a69)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dec7067292439a69)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dec7067292439a69)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dec7067292439a69)]
    fn reference_dec7067292439a69(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dec7067292439a69"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e3f0597588600a0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E3F0597588600A0F,
        GROUP_NAME,
        "count_javascript_2_s_e3f0597588600a0f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e3f0597588600a0f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e3f0597588600a0f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e3f0597588600a0f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e3f0597588600a0f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e3f0597588600a0f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e3f0597588600a0f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e3f0597588600a0f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e3f0597588600a0f)]
    #[bench::space_run(args = (8usize), setup = setup_native_e3f0597588600a0f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e3f0597588600a0f)]
    #[bench::alternating(args = (10usize), setup = setup_native_e3f0597588600a0f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e3f0597588600a0f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e3f0597588600a0f)]
    fn native_e3f0597588600a0f(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e3f0597588600a0f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e3f0597588600a0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E3F0597588600A0F, GROUP_NAME, "count_rust_2_s_e3f0597588600a0f")]
    #[bench::empty(args = (0usize), setup = setup_rust_e3f0597588600a0f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e3f0597588600a0f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e3f0597588600a0f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e3f0597588600a0f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e3f0597588600a0f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e3f0597588600a0f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e3f0597588600a0f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e3f0597588600a0f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e3f0597588600a0f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e3f0597588600a0f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e3f0597588600a0f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e3f0597588600a0f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e3f0597588600a0f)]
    fn rust_e3f0597588600a0f(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e3f0597588600a0f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e3f0597588600a0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E3F0597588600A0F,
        GROUP_NAME,
        "count_rust_2_s_e3f0597588600a0f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e3f0597588600a0f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e3f0597588600a0f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e3f0597588600a0f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e3f0597588600a0f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e3f0597588600a0f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e3f0597588600a0f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e3f0597588600a0f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e3f0597588600a0f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e3f0597588600a0f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e3f0597588600a0f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e3f0597588600a0f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e3f0597588600a0f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e3f0597588600a0f)]
    fn reference_e3f0597588600a0f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e3f0597588600a0f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a968dab236cf8710(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A968DAB236CF8710,
        GROUP_NAME,
        "count_javascript_2_s_a968dab236cf8710"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a968dab236cf8710)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a968dab236cf8710)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a968dab236cf8710)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a968dab236cf8710)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a968dab236cf8710)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a968dab236cf8710)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a968dab236cf8710)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a968dab236cf8710)]
    #[bench::space_run(args = (8usize), setup = setup_native_a968dab236cf8710)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a968dab236cf8710)]
    #[bench::alternating(args = (10usize), setup = setup_native_a968dab236cf8710)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a968dab236cf8710)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a968dab236cf8710)]
    fn native_a968dab236cf8710(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a968dab236cf8710"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a968dab236cf8710(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A968DAB236CF8710, GROUP_NAME, "count_rust_2_s_a968dab236cf8710")]
    #[bench::empty(args = (0usize), setup = setup_rust_a968dab236cf8710)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a968dab236cf8710)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a968dab236cf8710)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a968dab236cf8710)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a968dab236cf8710)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a968dab236cf8710)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a968dab236cf8710)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a968dab236cf8710)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a968dab236cf8710)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a968dab236cf8710)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a968dab236cf8710)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a968dab236cf8710)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a968dab236cf8710)]
    fn rust_a968dab236cf8710(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a968dab236cf8710"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a968dab236cf8710(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A968DAB236CF8710,
        GROUP_NAME,
        "count_rust_2_s_a968dab236cf8710"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a968dab236cf8710)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a968dab236cf8710)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a968dab236cf8710)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a968dab236cf8710)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a968dab236cf8710)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a968dab236cf8710)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a968dab236cf8710)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a968dab236cf8710)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a968dab236cf8710)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a968dab236cf8710)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a968dab236cf8710)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a968dab236cf8710)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a968dab236cf8710)]
    fn reference_a968dab236cf8710(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a968dab236cf8710"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b45b944b519be3ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B45B944B519BE3CA,
        GROUP_NAME,
        "count_javascript_4_s_b45b944b519be3ca"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b45b944b519be3ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b45b944b519be3ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b45b944b519be3ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b45b944b519be3ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b45b944b519be3ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b45b944b519be3ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b45b944b519be3ca)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b45b944b519be3ca)]
    #[bench::space_run(args = (8usize), setup = setup_native_b45b944b519be3ca)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b45b944b519be3ca)]
    #[bench::alternating(args = (10usize), setup = setup_native_b45b944b519be3ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b45b944b519be3ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b45b944b519be3ca)]
    fn native_b45b944b519be3ca(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b45b944b519be3ca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b45b944b519be3ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B45B944B519BE3CA, GROUP_NAME, "count_rust_4_s_b45b944b519be3ca")]
    #[bench::empty(args = (0usize), setup = setup_rust_b45b944b519be3ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b45b944b519be3ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b45b944b519be3ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b45b944b519be3ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b45b944b519be3ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b45b944b519be3ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b45b944b519be3ca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b45b944b519be3ca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b45b944b519be3ca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b45b944b519be3ca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b45b944b519be3ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b45b944b519be3ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b45b944b519be3ca)]
    fn rust_b45b944b519be3ca(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b45b944b519be3ca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b45b944b519be3ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B45B944B519BE3CA,
        GROUP_NAME,
        "count_rust_4_s_b45b944b519be3ca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b45b944b519be3ca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b45b944b519be3ca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b45b944b519be3ca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b45b944b519be3ca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b45b944b519be3ca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b45b944b519be3ca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b45b944b519be3ca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b45b944b519be3ca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b45b944b519be3ca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b45b944b519be3ca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b45b944b519be3ca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b45b944b519be3ca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b45b944b519be3ca)]
    fn reference_b45b944b519be3ca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b45b944b519be3ca"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4a3127beb947673e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4A3127BEB947673E,
        GROUP_NAME,
        "count_javascript_1_2_4a3127beb947673e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4a3127beb947673e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4a3127beb947673e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4a3127beb947673e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4a3127beb947673e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4a3127beb947673e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4a3127beb947673e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4a3127beb947673e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4a3127beb947673e)]
    #[bench::space_run(args = (8usize), setup = setup_native_4a3127beb947673e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4a3127beb947673e)]
    #[bench::alternating(args = (10usize), setup = setup_native_4a3127beb947673e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4a3127beb947673e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4a3127beb947673e)]
    fn native_4a3127beb947673e(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4a3127beb947673e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4a3127beb947673e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4A3127BEB947673E, GROUP_NAME, "count_rust_1_2_4a3127beb947673e")]
    #[bench::empty(args = (0usize), setup = setup_rust_4a3127beb947673e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4a3127beb947673e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4a3127beb947673e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4a3127beb947673e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4a3127beb947673e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4a3127beb947673e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4a3127beb947673e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4a3127beb947673e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4a3127beb947673e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4a3127beb947673e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4a3127beb947673e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4a3127beb947673e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4a3127beb947673e)]
    fn rust_4a3127beb947673e(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4a3127beb947673e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4a3127beb947673e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4A3127BEB947673E,
        GROUP_NAME,
        "count_rust_1_2_4a3127beb947673e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4a3127beb947673e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4a3127beb947673e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4a3127beb947673e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4a3127beb947673e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4a3127beb947673e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4a3127beb947673e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4a3127beb947673e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4a3127beb947673e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4a3127beb947673e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4a3127beb947673e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4a3127beb947673e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4a3127beb947673e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4a3127beb947673e)]
    fn reference_4a3127beb947673e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4a3127beb947673e"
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
                criterion::BenchmarkId::new(RUST_1537EBC0185A9134.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1537ebc0185a9134(regime);
                    bencher.iter(|| rust_1537ebc0185a9134(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1537EBC0185A9134.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1537ebc0185a9134(regime);
                    bencher.iter(|| reference_1537ebc0185a9134(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3D8EB6469401830A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3d8eb6469401830a(regime);
                    bencher.iter(|| native_3d8eb6469401830a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3D8EB6469401830A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3d8eb6469401830a(regime);
                    bencher.iter(|| rust_3d8eb6469401830a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3D8EB6469401830A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3d8eb6469401830a(regime);
                    bencher.iter(|| reference_3d8eb6469401830a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_56177020503E91A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_56177020503e91a3(regime);
                    bencher.iter(|| native_56177020503e91a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_56177020503E91A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_56177020503e91a3(regime);
                    bencher.iter(|| rust_56177020503e91a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_56177020503E91A3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_56177020503e91a3(regime);
                    bencher.iter(|| reference_56177020503e91a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_663AD00EC9D03C57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_663ad00ec9d03c57(regime);
                    bencher.iter(|| native_663ad00ec9d03c57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_663AD00EC9D03C57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_663ad00ec9d03c57(regime);
                    bencher.iter(|| rust_663ad00ec9d03c57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_663AD00EC9D03C57.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_663ad00ec9d03c57(regime);
                    bencher.iter(|| reference_663ad00ec9d03c57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_76CAC01F7F6C125E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_76cac01f7f6c125e(regime);
                    bencher.iter(|| native_76cac01f7f6c125e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_76CAC01F7F6C125E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_76cac01f7f6c125e(regime);
                    bencher.iter(|| rust_76cac01f7f6c125e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_76CAC01F7F6C125E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_76cac01f7f6c125e(regime);
                    bencher.iter(|| reference_76cac01f7f6c125e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8B8702114866B95B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8b8702114866b95b(regime);
                    bencher.iter(|| native_8b8702114866b95b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8B8702114866B95B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8b8702114866b95b(regime);
                    bencher.iter(|| rust_8b8702114866b95b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8B8702114866B95B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8b8702114866b95b(regime);
                    bencher.iter(|| reference_8b8702114866b95b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C1F6391FFC188476.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c1f6391ffc188476(regime);
                    bencher.iter(|| native_c1f6391ffc188476(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C1F6391FFC188476.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c1f6391ffc188476(regime);
                    bencher.iter(|| rust_c1f6391ffc188476(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C1F6391FFC188476.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c1f6391ffc188476(regime);
                    bencher.iter(|| reference_c1f6391ffc188476(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_35431C1A384C6A05.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_35431c1a384c6a05(regime);
                    bencher.iter(|| rust_35431c1a384c6a05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_35431C1A384C6A05.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_35431c1a384c6a05(regime);
                    bencher.iter(|| reference_35431c1a384c6a05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_947FCBA1D0A2993F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_947fcba1d0a2993f(regime);
                    bencher.iter(|| rust_947fcba1d0a2993f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_947FCBA1D0A2993F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_947fcba1d0a2993f(regime);
                    bencher.iter(|| reference_947fcba1d0a2993f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D29C3310F3E8F459.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d29c3310f3e8f459(regime);
                    bencher.iter(|| native_d29c3310f3e8f459(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D29C3310F3E8F459.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d29c3310f3e8f459(regime);
                    bencher.iter(|| rust_d29c3310f3e8f459(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D29C3310F3E8F459.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d29c3310f3e8f459(regime);
                    bencher.iter(|| reference_d29c3310f3e8f459(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_02826566EC0EDE60.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_02826566ec0ede60(regime);
                    bencher.iter(|| native_02826566ec0ede60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_02826566EC0EDE60.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_02826566ec0ede60(regime);
                    bencher.iter(|| rust_02826566ec0ede60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_02826566EC0EDE60.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_02826566ec0ede60(regime);
                    bencher.iter(|| reference_02826566ec0ede60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0371C7D04BD87528.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0371c7d04bd87528(regime);
                    bencher.iter(|| native_0371c7d04bd87528(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0371C7D04BD87528.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0371c7d04bd87528(regime);
                    bencher.iter(|| rust_0371c7d04bd87528(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0371C7D04BD87528.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0371c7d04bd87528(regime);
                    bencher.iter(|| reference_0371c7d04bd87528(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_08C1B7A86CF16ED9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_08c1b7a86cf16ed9(regime);
                    bencher.iter(|| native_08c1b7a86cf16ed9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_08C1B7A86CF16ED9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_08c1b7a86cf16ed9(regime);
                    bencher.iter(|| rust_08c1b7a86cf16ed9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08C1B7A86CF16ED9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08c1b7a86cf16ed9(regime);
                    bencher.iter(|| reference_08c1b7a86cf16ed9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_50FE48852F9E7C1D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_50fe48852f9e7c1d(regime);
                    bencher.iter(|| native_50fe48852f9e7c1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_50FE48852F9E7C1D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_50fe48852f9e7c1d(regime);
                    bencher.iter(|| rust_50fe48852f9e7c1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_50FE48852F9E7C1D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_50fe48852f9e7c1d(regime);
                    bencher.iter(|| reference_50fe48852f9e7c1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_53D738259F9586B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_53d738259f9586b3(regime);
                    bencher.iter(|| native_53d738259f9586b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_53D738259F9586B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_53d738259f9586b3(regime);
                    bencher.iter(|| rust_53d738259f9586b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_53D738259F9586B3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_53d738259f9586b3(regime);
                    bencher.iter(|| reference_53d738259f9586b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ADEAD1595DABC817.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_adead1595dabc817(regime);
                    bencher.iter(|| native_adead1595dabc817(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ADEAD1595DABC817.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_adead1595dabc817(regime);
                    bencher.iter(|| rust_adead1595dabc817(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ADEAD1595DABC817.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_adead1595dabc817(regime);
                    bencher.iter(|| reference_adead1595dabc817(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2584FAB59AA4C734.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2584fab59aa4c734(regime);
                    bencher.iter(|| rust_2584fab59aa4c734(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2584FAB59AA4C734.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2584fab59aa4c734(regime);
                    bencher.iter(|| reference_2584fab59aa4c734(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_08A5EA4E3C096152.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_08a5ea4e3c096152(regime);
                    bencher.iter(|| native_08a5ea4e3c096152(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_08A5EA4E3C096152.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_08a5ea4e3c096152(regime);
                    bencher.iter(|| rust_08a5ea4e3c096152(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08A5EA4E3C096152.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08a5ea4e3c096152(regime);
                    bencher.iter(|| reference_08a5ea4e3c096152(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E0921674E4DE72AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e0921674e4de72af(regime);
                    bencher.iter(|| native_e0921674e4de72af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E0921674E4DE72AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e0921674e4de72af(regime);
                    bencher.iter(|| rust_e0921674e4de72af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0921674E4DE72AF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0921674e4de72af(regime);
                    bencher.iter(|| reference_e0921674e4de72af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EEF5F27F0DC80DEC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eef5f27f0dc80dec(regime);
                    bencher.iter(|| native_eef5f27f0dc80dec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EEF5F27F0DC80DEC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eef5f27f0dc80dec(regime);
                    bencher.iter(|| rust_eef5f27f0dc80dec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EEF5F27F0DC80DEC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eef5f27f0dc80dec(regime);
                    bencher.iter(|| reference_eef5f27f0dc80dec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_76E134F4E2EBAF28.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_76e134f4e2ebaf28(regime);
                    bencher.iter(|| native_76e134f4e2ebaf28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_76E134F4E2EBAF28.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_76e134f4e2ebaf28(regime);
                    bencher.iter(|| rust_76e134f4e2ebaf28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_76E134F4E2EBAF28.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_76e134f4e2ebaf28(regime);
                    bencher.iter(|| reference_76e134f4e2ebaf28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EC5C081D967A7164.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ec5c081d967a7164(regime);
                    bencher.iter(|| native_ec5c081d967a7164(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC5C081D967A7164.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec5c081d967a7164(regime);
                    bencher.iter(|| rust_ec5c081d967a7164(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC5C081D967A7164.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec5c081d967a7164(regime);
                    bencher.iter(|| reference_ec5c081d967a7164(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CE99D3888D2BAB66.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ce99d3888d2bab66(regime);
                    bencher.iter(|| native_ce99d3888d2bab66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CE99D3888D2BAB66.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ce99d3888d2bab66(regime);
                    bencher.iter(|| rust_ce99d3888d2bab66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CE99D3888D2BAB66.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ce99d3888d2bab66(regime);
                    bencher.iter(|| reference_ce99d3888d2bab66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7332A15647E2B708.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7332a15647e2b708(regime);
                    bencher.iter(|| native_7332a15647e2b708(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7332A15647E2B708.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7332a15647e2b708(regime);
                    bencher.iter(|| rust_7332a15647e2b708(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7332A15647E2B708.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7332a15647e2b708(regime);
                    bencher.iter(|| reference_7332a15647e2b708(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E3094AB597664BEA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e3094ab597664bea(regime);
                    bencher.iter(|| native_e3094ab597664bea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E3094AB597664BEA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e3094ab597664bea(regime);
                    bencher.iter(|| rust_e3094ab597664bea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E3094AB597664BEA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e3094ab597664bea(regime);
                    bencher.iter(|| reference_e3094ab597664bea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DFC3735D90378923.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dfc3735d90378923(regime);
                    bencher.iter(|| native_dfc3735d90378923(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DFC3735D90378923.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dfc3735d90378923(regime);
                    bencher.iter(|| rust_dfc3735d90378923(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DFC3735D90378923.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dfc3735d90378923(regime);
                    bencher.iter(|| reference_dfc3735d90378923(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_45399634A93F2D83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_45399634a93f2d83(regime);
                    bencher.iter(|| native_45399634a93f2d83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_45399634A93F2D83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_45399634a93f2d83(regime);
                    bencher.iter(|| rust_45399634a93f2d83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_45399634A93F2D83.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_45399634a93f2d83(regime);
                    bencher.iter(|| reference_45399634a93f2d83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DEC7067292439A69.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dec7067292439a69(regime);
                    bencher.iter(|| native_dec7067292439a69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DEC7067292439A69.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dec7067292439a69(regime);
                    bencher.iter(|| rust_dec7067292439a69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DEC7067292439A69.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dec7067292439a69(regime);
                    bencher.iter(|| reference_dec7067292439a69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E3F0597588600A0F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e3f0597588600a0f(regime);
                    bencher.iter(|| native_e3f0597588600a0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E3F0597588600A0F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e3f0597588600a0f(regime);
                    bencher.iter(|| rust_e3f0597588600a0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E3F0597588600A0F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e3f0597588600a0f(regime);
                    bencher.iter(|| reference_e3f0597588600a0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A968DAB236CF8710.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a968dab236cf8710(regime);
                    bencher.iter(|| native_a968dab236cf8710(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A968DAB236CF8710.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a968dab236cf8710(regime);
                    bencher.iter(|| rust_a968dab236cf8710(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A968DAB236CF8710.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a968dab236cf8710(regime);
                    bencher.iter(|| reference_a968dab236cf8710(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B45B944B519BE3CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b45b944b519be3ca(regime);
                    bencher.iter(|| native_b45b944b519be3ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B45B944B519BE3CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b45b944b519be3ca(regime);
                    bencher.iter(|| rust_b45b944b519be3ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B45B944B519BE3CA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b45b944b519be3ca(regime);
                    bencher.iter(|| reference_b45b944b519be3ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4A3127BEB947673E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4a3127beb947673e(regime);
                    bencher.iter(|| native_4a3127beb947673e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4A3127BEB947673E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4a3127beb947673e(regime);
                    bencher.iter(|| rust_4a3127beb947673e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4A3127BEB947673E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4a3127beb947673e(regime);
                    bencher.iter(|| reference_4a3127beb947673e(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_1537EBC0185A9134 , REFERENCE_1537EBC0185A9134 , NATIVE_3D8EB6469401830A , RUST_3D8EB6469401830A , REFERENCE_3D8EB6469401830A , NATIVE_56177020503E91A3 , RUST_56177020503E91A3 , REFERENCE_56177020503E91A3 , NATIVE_663AD00EC9D03C57 , RUST_663AD00EC9D03C57 , REFERENCE_663AD00EC9D03C57 , NATIVE_76CAC01F7F6C125E , RUST_76CAC01F7F6C125E , REFERENCE_76CAC01F7F6C125E , NATIVE_8B8702114866B95B , RUST_8B8702114866B95B , REFERENCE_8B8702114866B95B , NATIVE_C1F6391FFC188476 , RUST_C1F6391FFC188476 , REFERENCE_C1F6391FFC188476 , RUST_35431C1A384C6A05 , REFERENCE_35431C1A384C6A05 , RUST_947FCBA1D0A2993F , REFERENCE_947FCBA1D0A2993F , NATIVE_D29C3310F3E8F459 , RUST_D29C3310F3E8F459 , REFERENCE_D29C3310F3E8F459 , NATIVE_02826566EC0EDE60 , RUST_02826566EC0EDE60 , REFERENCE_02826566EC0EDE60 , NATIVE_0371C7D04BD87528 , RUST_0371C7D04BD87528 , REFERENCE_0371C7D04BD87528 , NATIVE_08C1B7A86CF16ED9 , RUST_08C1B7A86CF16ED9 , REFERENCE_08C1B7A86CF16ED9 , NATIVE_50FE48852F9E7C1D , RUST_50FE48852F9E7C1D , REFERENCE_50FE48852F9E7C1D , NATIVE_53D738259F9586B3 , RUST_53D738259F9586B3 , REFERENCE_53D738259F9586B3 , NATIVE_ADEAD1595DABC817 , RUST_ADEAD1595DABC817 , REFERENCE_ADEAD1595DABC817 , RUST_2584FAB59AA4C734 , REFERENCE_2584FAB59AA4C734 , NATIVE_08A5EA4E3C096152 , RUST_08A5EA4E3C096152 , REFERENCE_08A5EA4E3C096152 , NATIVE_E0921674E4DE72AF , RUST_E0921674E4DE72AF , REFERENCE_E0921674E4DE72AF , NATIVE_EEF5F27F0DC80DEC , RUST_EEF5F27F0DC80DEC , REFERENCE_EEF5F27F0DC80DEC , NATIVE_76E134F4E2EBAF28 , RUST_76E134F4E2EBAF28 , REFERENCE_76E134F4E2EBAF28 , NATIVE_EC5C081D967A7164 , RUST_EC5C081D967A7164 , REFERENCE_EC5C081D967A7164 , NATIVE_CE99D3888D2BAB66 , RUST_CE99D3888D2BAB66 , REFERENCE_CE99D3888D2BAB66 , NATIVE_7332A15647E2B708 , RUST_7332A15647E2B708 , REFERENCE_7332A15647E2B708 , NATIVE_E3094AB597664BEA , RUST_E3094AB597664BEA , REFERENCE_E3094AB597664BEA , NATIVE_DFC3735D90378923 , RUST_DFC3735D90378923 , REFERENCE_DFC3735D90378923 , NATIVE_45399634A93F2D83 , RUST_45399634A93F2D83 , REFERENCE_45399634A93F2D83 , NATIVE_DEC7067292439A69 , RUST_DEC7067292439A69 , REFERENCE_DEC7067292439A69 , NATIVE_E3F0597588600A0F , RUST_E3F0597588600A0F , REFERENCE_E3F0597588600A0F , NATIVE_A968DAB236CF8710 , RUST_A968DAB236CF8710 , REFERENCE_A968DAB236CF8710 , NATIVE_B45B944B519BE3CA , RUST_B45B944B519BE3CA , REFERENCE_B45B944B519BE3CA , NATIVE_4A3127BEB947673E , RUST_4A3127BEB947673E , REFERENCE_4A3127BEB947673E] , } , } ,);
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
