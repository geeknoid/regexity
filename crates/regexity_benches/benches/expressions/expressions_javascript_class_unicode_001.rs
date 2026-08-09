//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_class_unicode_001";
regexity::regex!(Native0, "\\s", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\s", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\w", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\w", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "\\d", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\d", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "[\\s'\"]", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "[\\s'\"]", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "[^a-z0-9.-]", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "[^a-z0-9.-]", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "[\\t\\p{C}]", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "[\\t\\p{C}]", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "[^a-zA-Z0-9]", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "[^a-zA-Z0-9]", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "[\\s=/>\"']", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "[\\s=/>\"']", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "[\\w-]", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "[\\w-]", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "[\\w$]", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "[\\w$]", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "[\\s\\]]", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "[\\s\\]]", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "[^\\w.-]", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "[^\\w.-]", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "[\\s\\n]", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "[\\s\\n]", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "[\\S\\n\\u2028\\u2029]", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "[\\S\\n\\u2028\\u2029]", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "[^ \\t\\r\\n]", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "[^ \\t\\r\\n]", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "[\\.\\?\\w$\\xA0-\\uFFFF]", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "[\\.\\?\\w$\\xA0-\\uFFFF]", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "['\\n\\r\\u2028\\u2029\\\\]",
    dialect = JavaScript
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "['\\n\\r\\u2028\\u2029\\\\]", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "[\\s'\">/=\\u{FDD0}-\\u{FDEF}\\u{FFFE}\\u{FFFF}\\u{1FFFE}\\u{1FFFF}\\u{2FFFE}\\u{2FFFF}\\u{3FFFE}\\u{3FFFF}\\u{4FFFE}\\u{4FFFF}\\u{5FFFE}\\u{5FFFF}\\u{6FFFE}\\u{6FFFF}\\u{7FFFE}\\u{7FFFF}\\u{8FFFE}\\u{8FFFF}\\u{9FFFE}\\u{9FFFF}\\u{AFFFE}\\u{AFFFF}\\u{BFFFE}\\u{BFFFF}\\u{CFFFE}\\u{CFFFF}\\u{DFFFE}\\u{DFFFF}\\u{EFFFE}\\u{EFFFF}\\u{FFFFE}\\u{FFFFF}\\u{10FFFE}\\u{10FFFF}]",
    dialect = JavaScript
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "[\\s'\">/=\\u{FDD0}-\\u{FDEF}\\u{FFFE}\\u{FFFF}\\u{1FFFE}\\u{1FFFF}\\u{2FFFE}\\u{2FFFF}\\u{3FFFE}\\u{3FFFF}\\u{4FFFE}\\u{4FFFF}\\u{5FFFE}\\u{5FFFF}\\u{6FFFE}\\u{6FFFF}\\u{7FFFE}\\u{7FFFF}\\u{8FFFE}\\u{8FFFF}\\u{9FFFE}\\u{9FFFF}\\u{AFFFE}\\u{AFFFF}\\u{BFFFE}\\u{BFFFF}\\u{CFFFE}\\u{CFFFF}\\u{DFFFE}\\u{DFFFF}\\u{EFFFE}\\u{EFFFF}\\u{FFFFE}\\u{FFFFF}\\u{10FFFE}\\u{10FFFF}]",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "[\\s\"'\\\\]", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "[\\s\"'\\\\]", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\p{Lu}", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\p{Lu}", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\p{Ll}", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\p{Ll}", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "[^a-z]", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "[^a-z]", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "[-\\w\\P{ASCII}*]", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "[-\\w\\P{ASCII}*]", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "['\\t\\p{C}]", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "['\\t\\p{C}]", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "\\p{Script_Extensions=Hangul}",
    dialect = JavaScript
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\p{Script_Extensions=Hangul}", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "[\\s\"'()\\\\\\u0000-\\u001F\\u007F]",
    dialect = JavaScript
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "[\\s\"'()\\\\\\u0000-\\u001F\\u007F]",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "[^\\x20-\\x7F]", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "[^\\x20-\\x7F]", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "[^\\x20-\\x7E]", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "[^\\x20-\\x7E]", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "[\\s\"'>/=]", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "[\\s\"'>/=]", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "[\\u007f-\\uffff]", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "[\\u007f-\\uffff]", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "[^\\n ]", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "[^\\n ]", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "[^!]", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "[^!]", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 8147usize,
        id: "09504d07b5de7c38",
        pattern: "\\s",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/capitalized-comments.js",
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
        index: 8379usize,
        id: "09505107b5de8304",
        pattern: "\\w",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/expect/src/spyMatchers.ts",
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
        index: 8008usize,
        id: "09506407b5dea34d",
        pattern: "\\d",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/utils/log-file.js",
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
        index: 5725usize,
        id: "0bab424dc62b3f05",
        pattern: "[\\s'\"]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/text/comments-parser/src/insertComments.ts",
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
        index: 6056usize,
        id: "1041a6e7081a62e6",
        pattern: "[^a-z0-9.-]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/deps/compliance/sbom/src/serializeSpdx.ts",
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
        index: 5762usize,
        id: "119212e29f647632",
        pattern: "[\\t\\p{C}]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-parsers/sources/shell.ts",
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
        index: 6094usize,
        id: "13d34a856973e0e1",
        pattern: "[^a-zA-Z0-9]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-diff/src/cleanupSemantic.ts",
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
        index: 5735usize,
        id: "18a50472a47928c3",
        pattern: "[\\s=/>\"']",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/1-parse/state/element.js",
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
        index: 5793usize,
        id: "1bdc430b6fba7231",
        pattern: "[\\w-]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/object/property-path/src/token/Identifier.ts",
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
        index: 5789usize,
        id: "1bfb7f0b6fd588b4",
        pattern: "[\\w$]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-internal-serializables.js",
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
        index: 5738usize,
        id: "20c6914f855deb47",
        pattern: "[\\s\\]]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/1-parse/read/style.js",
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
        index: 6016usize,
        id: "210a1e63a01729cb",
        pattern: "[^\\w.-]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/lockfile/fs/src/lockfileName.ts",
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
        index: 5739usize,
        id: "2173d14f85f10ddc",
        pattern: "[\\s\\n]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/migrate/index.js",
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
        index: 5633usize,
        id: "2448b21e15074dd1",
        pattern: "[\\S\\n\\u2028\\u2029]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/main/comments/attach.js",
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
        index: 5854usize,
        id: "29dc9f234d09a8df",
        pattern: "[^ \\t\\r\\n]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/patterns.js",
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
        index: 5624usize,
        id: "29e6c3a84361af6a",
        pattern: "[\\.\\?\\w$\\xA0-\\uFFFF]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/compiler-core/src/utils.ts",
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
        index: 5386usize,
        id: "2e669d7c686cfd27",
        pattern: "['\\n\\r\\u2028\\u2029\\\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lodash.js",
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
        index: 5723usize,
        id: "371f9d9ead22784e",
        pattern: "[\\s'\">/=\\u{FDD0}-\\u{FDEF}\\u{FFFE}\\u{FFFF}\\u{1FFFE}\\u{1FFFF}\\u{2FFFE}\\u{2FFFF}\\u{3FFFE}\\u{3FFFF}\\u{4FFFE}\\u{4FFFF}\\u{5FFFE}\\u{5FFFF}\\u{6FFFE}\\u{6FFFF}\\u{7FFFE}\\u{7FFFF}\\u{8FFFE}\\u{8FFFF}\\u{9FFFE}\\u{9FFFF}\\u{AFFFE}\\u{AFFFF}\\u{BFFFE}\\u{BFFFF}\\u{CFFFE}\\u{CFFFF}\\u{DFFFE}\\u{DFFFF}\\u{EFFFE}\\u{EFFFF}\\u{FFFFE}\\u{FFFFF}\\u{10FFFE}\\u{10FFFF}]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/internal/server/index.js",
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
        index: 5721usize,
        id: "374a93fc35c7cc7b",
        pattern: "[\\s\"'\\\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/exec/lifecycle/src/index.ts",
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
        index: 8116usize,
        id: "3f69dab0cf92cc0c",
        pattern: "\\p{Lu}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/util/conventions.js",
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
        index: 8115usize,
        id: "3fb7deb0cfd4f429",
        pattern: "\\p{Ll}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/util/conventions.js",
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
        index: 6114usize,
        id: "4028a0cf8e355fd3",
        pattern: "[^a-z]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/1-parse/state/element.js",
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
        index: 5436usize,
        id: "405e1a8b1f648452",
        pattern: "[-\\w\\P{ASCII}*]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/puppeteer/puppeteer/blob/18d58ff50af8075115c1c15916c97c16fac45796/packages/puppeteer-core/src/injected/PQuerySelector.ts",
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
        index: 5387usize,
        id: "478afaf01ee4e7e3",
        pattern: "['\\t\\p{C}]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-parsers/sources/shell.ts",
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
        index: 8122usize,
        id: "4a4c528d4d41db51",
        pattern: "\\p{Script_Extensions=Hangul}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-markdown/utilities.js",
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
        index: 5719usize,
        id: "4bf69cea596702c0",
        pattern: "[\\s\"'()\\\\\\u0000-\\u001F\\u007F]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 6039usize,
        id: "4cc705d385893b5b",
        pattern: "[^\\x20-\\x7F]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/utilities/get-string-width.js",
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
        index: 6038usize,
        id: "4cd105d385918fe0",
        pattern: "[^\\x20-\\x7E]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/create-astro/src/actions/project-name.ts",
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
        index: 5720usize,
        id: "4dd5c596076fb01d",
        pattern: "[\\s\"'>/=]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/runtime/server/render/util.ts",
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
        index: 5777usize,
        id: "5292a186a9bcc043",
        pattern: "[\\u007f-\\uffff]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/utils/ascii.ts",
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
        index: 5985usize,
        id: "54be68dcc54c89a9",
        pattern: "[^\\n ]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-markdown/print/mdast.js",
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
        index: 5857usize,
        id: "57894c6664eb2fde",
        pattern: "[^!]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-core/sources/Manifest.ts",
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
    fn setup_native_09504d07b5de7c38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_09504D07B5DE7C38,
        GROUP_NAME,
        "count_javascript_s_09504d07b5de7c38"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_09504d07b5de7c38)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_09504d07b5de7c38)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_09504d07b5de7c38)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_09504d07b5de7c38)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_09504d07b5de7c38)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_09504d07b5de7c38)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_09504d07b5de7c38)]
    #[bench::zero_run(args = (7usize), setup = setup_native_09504d07b5de7c38)]
    #[bench::space_run(args = (8usize), setup = setup_native_09504d07b5de7c38)]
    #[bench::newline_run(args = (9usize), setup = setup_native_09504d07b5de7c38)]
    #[bench::alternating(args = (10usize), setup = setup_native_09504d07b5de7c38)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_09504d07b5de7c38)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_09504d07b5de7c38)]
    fn native_09504d07b5de7c38(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_09504d07b5de7c38"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09504d07b5de7c38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_09504D07B5DE7C38, GROUP_NAME, "count_rust_s_09504d07b5de7c38")]
    #[bench::empty(args = (0usize), setup = setup_rust_09504d07b5de7c38)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09504d07b5de7c38)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09504d07b5de7c38)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09504d07b5de7c38)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09504d07b5de7c38)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09504d07b5de7c38)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09504d07b5de7c38)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09504d07b5de7c38)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09504d07b5de7c38)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09504d07b5de7c38)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09504d07b5de7c38)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09504d07b5de7c38)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09504d07b5de7c38)]
    fn rust_09504d07b5de7c38(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09504d07b5de7c38"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09504d07b5de7c38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09504D07B5DE7C38,
        GROUP_NAME,
        "count_rust_s_09504d07b5de7c38"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09504d07b5de7c38)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09504d07b5de7c38)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09504d07b5de7c38)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09504d07b5de7c38)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09504d07b5de7c38)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09504d07b5de7c38)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09504d07b5de7c38)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09504d07b5de7c38)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09504d07b5de7c38)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09504d07b5de7c38)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09504d07b5de7c38)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09504d07b5de7c38)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09504d07b5de7c38)]
    fn reference_09504d07b5de7c38(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09504d07b5de7c38"
        );
        std::hint::black_box(result)
    }
    fn setup_native_09505107b5de8304(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_09505107B5DE8304,
        GROUP_NAME,
        "count_javascript_w_09505107b5de8304"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_09505107b5de8304)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_09505107b5de8304)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_09505107b5de8304)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_09505107b5de8304)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_09505107b5de8304)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_09505107b5de8304)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_09505107b5de8304)]
    #[bench::zero_run(args = (7usize), setup = setup_native_09505107b5de8304)]
    #[bench::space_run(args = (8usize), setup = setup_native_09505107b5de8304)]
    #[bench::newline_run(args = (9usize), setup = setup_native_09505107b5de8304)]
    #[bench::alternating(args = (10usize), setup = setup_native_09505107b5de8304)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_09505107b5de8304)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_09505107b5de8304)]
    fn native_09505107b5de8304(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_09505107b5de8304"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09505107b5de8304(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_09505107B5DE8304, GROUP_NAME, "count_rust_w_09505107b5de8304")]
    #[bench::empty(args = (0usize), setup = setup_rust_09505107b5de8304)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09505107b5de8304)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09505107b5de8304)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09505107b5de8304)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09505107b5de8304)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09505107b5de8304)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09505107b5de8304)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09505107b5de8304)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09505107b5de8304)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09505107b5de8304)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09505107b5de8304)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09505107b5de8304)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09505107b5de8304)]
    fn rust_09505107b5de8304(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09505107b5de8304"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09505107b5de8304(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09505107B5DE8304,
        GROUP_NAME,
        "count_rust_w_09505107b5de8304"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09505107b5de8304)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09505107b5de8304)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09505107b5de8304)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09505107b5de8304)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09505107b5de8304)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09505107b5de8304)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09505107b5de8304)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09505107b5de8304)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09505107b5de8304)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09505107b5de8304)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09505107b5de8304)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09505107b5de8304)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09505107b5de8304)]
    fn reference_09505107b5de8304(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09505107b5de8304"
        );
        std::hint::black_box(result)
    }
    fn setup_native_09506407b5dea34d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_09506407B5DEA34D,
        GROUP_NAME,
        "count_javascript_d_09506407b5dea34d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_09506407b5dea34d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_09506407b5dea34d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_09506407b5dea34d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_09506407b5dea34d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_09506407b5dea34d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_09506407b5dea34d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_09506407b5dea34d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_09506407b5dea34d)]
    #[bench::space_run(args = (8usize), setup = setup_native_09506407b5dea34d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_09506407b5dea34d)]
    #[bench::alternating(args = (10usize), setup = setup_native_09506407b5dea34d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_09506407b5dea34d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_09506407b5dea34d)]
    fn native_09506407b5dea34d(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_09506407b5dea34d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09506407b5dea34d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_09506407B5DEA34D, GROUP_NAME, "count_rust_d_09506407b5dea34d")]
    #[bench::empty(args = (0usize), setup = setup_rust_09506407b5dea34d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09506407b5dea34d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09506407b5dea34d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09506407b5dea34d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09506407b5dea34d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09506407b5dea34d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09506407b5dea34d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09506407b5dea34d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09506407b5dea34d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09506407b5dea34d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09506407b5dea34d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09506407b5dea34d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09506407b5dea34d)]
    fn rust_09506407b5dea34d(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09506407b5dea34d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09506407b5dea34d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09506407B5DEA34D,
        GROUP_NAME,
        "count_rust_d_09506407b5dea34d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09506407b5dea34d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09506407b5dea34d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09506407b5dea34d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09506407b5dea34d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09506407b5dea34d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09506407b5dea34d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09506407b5dea34d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09506407b5dea34d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09506407b5dea34d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09506407b5dea34d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09506407b5dea34d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09506407b5dea34d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09506407b5dea34d)]
    fn reference_09506407b5dea34d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09506407b5dea34d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0bab424dc62b3f05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0BAB424DC62B3F05,
        GROUP_NAME,
        "count_javascript_s_0bab424dc62b3f05"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0bab424dc62b3f05)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0bab424dc62b3f05)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0bab424dc62b3f05)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0bab424dc62b3f05)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0bab424dc62b3f05)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0bab424dc62b3f05)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0bab424dc62b3f05)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0bab424dc62b3f05)]
    #[bench::space_run(args = (8usize), setup = setup_native_0bab424dc62b3f05)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0bab424dc62b3f05)]
    #[bench::alternating(args = (10usize), setup = setup_native_0bab424dc62b3f05)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0bab424dc62b3f05)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0bab424dc62b3f05)]
    fn native_0bab424dc62b3f05(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0bab424dc62b3f05"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0bab424dc62b3f05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0BAB424DC62B3F05, GROUP_NAME, "count_rust_s_0bab424dc62b3f05")]
    #[bench::empty(args = (0usize), setup = setup_rust_0bab424dc62b3f05)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0bab424dc62b3f05)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0bab424dc62b3f05)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0bab424dc62b3f05)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0bab424dc62b3f05)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0bab424dc62b3f05)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0bab424dc62b3f05)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0bab424dc62b3f05)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0bab424dc62b3f05)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0bab424dc62b3f05)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0bab424dc62b3f05)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0bab424dc62b3f05)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0bab424dc62b3f05)]
    fn rust_0bab424dc62b3f05(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0bab424dc62b3f05"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0bab424dc62b3f05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0BAB424DC62B3F05,
        GROUP_NAME,
        "count_rust_s_0bab424dc62b3f05"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0bab424dc62b3f05)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0bab424dc62b3f05)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0bab424dc62b3f05)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0bab424dc62b3f05)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0bab424dc62b3f05)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0bab424dc62b3f05)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0bab424dc62b3f05)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0bab424dc62b3f05)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0bab424dc62b3f05)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0bab424dc62b3f05)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0bab424dc62b3f05)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0bab424dc62b3f05)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0bab424dc62b3f05)]
    fn reference_0bab424dc62b3f05(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0bab424dc62b3f05"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1041a6e7081a62e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1041A6E7081A62E6,
        GROUP_NAME,
        "count_rust_a_z0_9_1041a6e7081a62e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1041a6e7081a62e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1041a6e7081a62e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1041a6e7081a62e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1041a6e7081a62e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1041a6e7081a62e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1041a6e7081a62e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1041a6e7081a62e6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1041a6e7081a62e6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1041a6e7081a62e6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1041a6e7081a62e6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1041a6e7081a62e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1041a6e7081a62e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1041a6e7081a62e6)]
    fn rust_1041a6e7081a62e6(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1041a6e7081a62e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1041a6e7081a62e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1041A6E7081A62E6,
        GROUP_NAME,
        "count_rust_a_z0_9_1041a6e7081a62e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1041a6e7081a62e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1041a6e7081a62e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1041a6e7081a62e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1041a6e7081a62e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1041a6e7081a62e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1041a6e7081a62e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1041a6e7081a62e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1041a6e7081a62e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1041a6e7081a62e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1041a6e7081a62e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1041a6e7081a62e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1041a6e7081a62e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1041a6e7081a62e6)]
    fn reference_1041a6e7081a62e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1041a6e7081a62e6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_119212e29f647632(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_119212E29F647632, GROUP_NAME, "count_rust_t_p_c_119212e29f647632")]
    #[bench::empty(args = (0usize), setup = setup_rust_119212e29f647632)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_119212e29f647632)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_119212e29f647632)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_119212e29f647632)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_119212e29f647632)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_119212e29f647632)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_119212e29f647632)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_119212e29f647632)]
    #[bench::space_run(args = (8usize), setup = setup_rust_119212e29f647632)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_119212e29f647632)]
    #[bench::alternating(args = (10usize), setup = setup_rust_119212e29f647632)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_119212e29f647632)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_119212e29f647632)]
    fn rust_119212e29f647632(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_119212e29f647632"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_119212e29f647632(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_119212E29F647632,
        GROUP_NAME,
        "count_rust_t_p_c_119212e29f647632"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_119212e29f647632)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_119212e29f647632)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_119212e29f647632)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_119212e29f647632)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_119212e29f647632)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_119212e29f647632)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_119212e29f647632)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_119212e29f647632)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_119212e29f647632)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_119212e29f647632)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_119212e29f647632)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_119212e29f647632)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_119212e29f647632)]
    fn reference_119212e29f647632(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_119212e29f647632"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_13d34a856973e0e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_13D34A856973E0E1,
        GROUP_NAME,
        "count_rust_a_za_z0_9_13d34a856973e0e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_13d34a856973e0e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_13d34a856973e0e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_13d34a856973e0e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_13d34a856973e0e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_13d34a856973e0e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_13d34a856973e0e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_13d34a856973e0e1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_13d34a856973e0e1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_13d34a856973e0e1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_13d34a856973e0e1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_13d34a856973e0e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_13d34a856973e0e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_13d34a856973e0e1)]
    fn rust_13d34a856973e0e1(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_13d34a856973e0e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_13d34a856973e0e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_13D34A856973E0E1,
        GROUP_NAME,
        "count_rust_a_za_z0_9_13d34a856973e0e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_13d34a856973e0e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_13d34a856973e0e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_13d34a856973e0e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_13d34a856973e0e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_13d34a856973e0e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_13d34a856973e0e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_13d34a856973e0e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_13d34a856973e0e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_13d34a856973e0e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_13d34a856973e0e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_13d34a856973e0e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_13d34a856973e0e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_13d34a856973e0e1)]
    fn reference_13d34a856973e0e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_13d34a856973e0e1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_18a50472a47928c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_18A50472A47928C3,
        GROUP_NAME,
        "count_javascript_s_18a50472a47928c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_18a50472a47928c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_18a50472a47928c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_18a50472a47928c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_18a50472a47928c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_18a50472a47928c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_18a50472a47928c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_18a50472a47928c3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_18a50472a47928c3)]
    #[bench::space_run(args = (8usize), setup = setup_native_18a50472a47928c3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_18a50472a47928c3)]
    #[bench::alternating(args = (10usize), setup = setup_native_18a50472a47928c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_18a50472a47928c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_18a50472a47928c3)]
    fn native_18a50472a47928c3(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_18a50472a47928c3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_18a50472a47928c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_18A50472A47928C3, GROUP_NAME, "count_rust_s_18a50472a47928c3")]
    #[bench::empty(args = (0usize), setup = setup_rust_18a50472a47928c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_18a50472a47928c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_18a50472a47928c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_18a50472a47928c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_18a50472a47928c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_18a50472a47928c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_18a50472a47928c3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_18a50472a47928c3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_18a50472a47928c3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_18a50472a47928c3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_18a50472a47928c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_18a50472a47928c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_18a50472a47928c3)]
    fn rust_18a50472a47928c3(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_18a50472a47928c3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_18a50472a47928c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_18A50472A47928C3,
        GROUP_NAME,
        "count_rust_s_18a50472a47928c3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_18a50472a47928c3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_18a50472a47928c3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_18a50472a47928c3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_18a50472a47928c3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_18a50472a47928c3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_18a50472a47928c3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_18a50472a47928c3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_18a50472a47928c3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_18a50472a47928c3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_18a50472a47928c3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_18a50472a47928c3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_18a50472a47928c3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_18a50472a47928c3)]
    fn reference_18a50472a47928c3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_18a50472a47928c3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1bdc430b6fba7231(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1BDC430B6FBA7231,
        GROUP_NAME,
        "count_javascript_w_1bdc430b6fba7231"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1bdc430b6fba7231)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1bdc430b6fba7231)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1bdc430b6fba7231)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1bdc430b6fba7231)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1bdc430b6fba7231)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1bdc430b6fba7231)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1bdc430b6fba7231)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1bdc430b6fba7231)]
    #[bench::space_run(args = (8usize), setup = setup_native_1bdc430b6fba7231)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1bdc430b6fba7231)]
    #[bench::alternating(args = (10usize), setup = setup_native_1bdc430b6fba7231)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1bdc430b6fba7231)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1bdc430b6fba7231)]
    fn native_1bdc430b6fba7231(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1bdc430b6fba7231"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1bdc430b6fba7231(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1BDC430B6FBA7231, GROUP_NAME, "count_rust_w_1bdc430b6fba7231")]
    #[bench::empty(args = (0usize), setup = setup_rust_1bdc430b6fba7231)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1bdc430b6fba7231)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1bdc430b6fba7231)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1bdc430b6fba7231)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1bdc430b6fba7231)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1bdc430b6fba7231)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1bdc430b6fba7231)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1bdc430b6fba7231)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1bdc430b6fba7231)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1bdc430b6fba7231)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1bdc430b6fba7231)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1bdc430b6fba7231)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1bdc430b6fba7231)]
    fn rust_1bdc430b6fba7231(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1bdc430b6fba7231"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1bdc430b6fba7231(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1BDC430B6FBA7231,
        GROUP_NAME,
        "count_rust_w_1bdc430b6fba7231"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1bdc430b6fba7231)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1bdc430b6fba7231)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1bdc430b6fba7231)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1bdc430b6fba7231)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1bdc430b6fba7231)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1bdc430b6fba7231)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1bdc430b6fba7231)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1bdc430b6fba7231)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1bdc430b6fba7231)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1bdc430b6fba7231)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1bdc430b6fba7231)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1bdc430b6fba7231)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1bdc430b6fba7231)]
    fn reference_1bdc430b6fba7231(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1bdc430b6fba7231"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1bfb7f0b6fd588b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1BFB7F0B6FD588B4,
        GROUP_NAME,
        "count_javascript_w_1bfb7f0b6fd588b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1bfb7f0b6fd588b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1bfb7f0b6fd588b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1bfb7f0b6fd588b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1bfb7f0b6fd588b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1bfb7f0b6fd588b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1bfb7f0b6fd588b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1bfb7f0b6fd588b4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1bfb7f0b6fd588b4)]
    #[bench::space_run(args = (8usize), setup = setup_native_1bfb7f0b6fd588b4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1bfb7f0b6fd588b4)]
    #[bench::alternating(args = (10usize), setup = setup_native_1bfb7f0b6fd588b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1bfb7f0b6fd588b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1bfb7f0b6fd588b4)]
    fn native_1bfb7f0b6fd588b4(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1bfb7f0b6fd588b4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1bfb7f0b6fd588b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1BFB7F0B6FD588B4, GROUP_NAME, "count_rust_w_1bfb7f0b6fd588b4")]
    #[bench::empty(args = (0usize), setup = setup_rust_1bfb7f0b6fd588b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1bfb7f0b6fd588b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1bfb7f0b6fd588b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1bfb7f0b6fd588b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1bfb7f0b6fd588b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1bfb7f0b6fd588b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1bfb7f0b6fd588b4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1bfb7f0b6fd588b4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1bfb7f0b6fd588b4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1bfb7f0b6fd588b4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1bfb7f0b6fd588b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1bfb7f0b6fd588b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1bfb7f0b6fd588b4)]
    fn rust_1bfb7f0b6fd588b4(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1bfb7f0b6fd588b4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1bfb7f0b6fd588b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1BFB7F0B6FD588B4,
        GROUP_NAME,
        "count_rust_w_1bfb7f0b6fd588b4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1bfb7f0b6fd588b4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1bfb7f0b6fd588b4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1bfb7f0b6fd588b4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1bfb7f0b6fd588b4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1bfb7f0b6fd588b4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1bfb7f0b6fd588b4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1bfb7f0b6fd588b4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1bfb7f0b6fd588b4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1bfb7f0b6fd588b4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1bfb7f0b6fd588b4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1bfb7f0b6fd588b4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1bfb7f0b6fd588b4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1bfb7f0b6fd588b4)]
    fn reference_1bfb7f0b6fd588b4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1bfb7f0b6fd588b4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_20c6914f855deb47(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_20C6914F855DEB47,
        GROUP_NAME,
        "count_javascript_s_20c6914f855deb47"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_20c6914f855deb47)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_20c6914f855deb47)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_20c6914f855deb47)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_20c6914f855deb47)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_20c6914f855deb47)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_20c6914f855deb47)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_20c6914f855deb47)]
    #[bench::zero_run(args = (7usize), setup = setup_native_20c6914f855deb47)]
    #[bench::space_run(args = (8usize), setup = setup_native_20c6914f855deb47)]
    #[bench::newline_run(args = (9usize), setup = setup_native_20c6914f855deb47)]
    #[bench::alternating(args = (10usize), setup = setup_native_20c6914f855deb47)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_20c6914f855deb47)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_20c6914f855deb47)]
    fn native_20c6914f855deb47(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_20c6914f855deb47"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_20c6914f855deb47(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_20C6914F855DEB47, GROUP_NAME, "count_rust_s_20c6914f855deb47")]
    #[bench::empty(args = (0usize), setup = setup_rust_20c6914f855deb47)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_20c6914f855deb47)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_20c6914f855deb47)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_20c6914f855deb47)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_20c6914f855deb47)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_20c6914f855deb47)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_20c6914f855deb47)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_20c6914f855deb47)]
    #[bench::space_run(args = (8usize), setup = setup_rust_20c6914f855deb47)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_20c6914f855deb47)]
    #[bench::alternating(args = (10usize), setup = setup_rust_20c6914f855deb47)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_20c6914f855deb47)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_20c6914f855deb47)]
    fn rust_20c6914f855deb47(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_20c6914f855deb47"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_20c6914f855deb47(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_20C6914F855DEB47,
        GROUP_NAME,
        "count_rust_s_20c6914f855deb47"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_20c6914f855deb47)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_20c6914f855deb47)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_20c6914f855deb47)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_20c6914f855deb47)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_20c6914f855deb47)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_20c6914f855deb47)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_20c6914f855deb47)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_20c6914f855deb47)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_20c6914f855deb47)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_20c6914f855deb47)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_20c6914f855deb47)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_20c6914f855deb47)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_20c6914f855deb47)]
    fn reference_20c6914f855deb47(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_20c6914f855deb47"
        );
        std::hint::black_box(result)
    }
    fn setup_native_210a1e63a01729cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_210A1E63A01729CB,
        GROUP_NAME,
        "count_javascript_w_210a1e63a01729cb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_210a1e63a01729cb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_210a1e63a01729cb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_210a1e63a01729cb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_210a1e63a01729cb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_210a1e63a01729cb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_210a1e63a01729cb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_210a1e63a01729cb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_210a1e63a01729cb)]
    #[bench::space_run(args = (8usize), setup = setup_native_210a1e63a01729cb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_210a1e63a01729cb)]
    #[bench::alternating(args = (10usize), setup = setup_native_210a1e63a01729cb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_210a1e63a01729cb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_210a1e63a01729cb)]
    fn native_210a1e63a01729cb(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_210a1e63a01729cb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_210a1e63a01729cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_210A1E63A01729CB, GROUP_NAME, "count_rust_w_210a1e63a01729cb")]
    #[bench::empty(args = (0usize), setup = setup_rust_210a1e63a01729cb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_210a1e63a01729cb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_210a1e63a01729cb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_210a1e63a01729cb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_210a1e63a01729cb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_210a1e63a01729cb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_210a1e63a01729cb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_210a1e63a01729cb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_210a1e63a01729cb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_210a1e63a01729cb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_210a1e63a01729cb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_210a1e63a01729cb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_210a1e63a01729cb)]
    fn rust_210a1e63a01729cb(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_210a1e63a01729cb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_210a1e63a01729cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_210A1E63A01729CB,
        GROUP_NAME,
        "count_rust_w_210a1e63a01729cb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_210a1e63a01729cb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_210a1e63a01729cb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_210a1e63a01729cb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_210a1e63a01729cb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_210a1e63a01729cb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_210a1e63a01729cb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_210a1e63a01729cb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_210a1e63a01729cb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_210a1e63a01729cb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_210a1e63a01729cb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_210a1e63a01729cb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_210a1e63a01729cb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_210a1e63a01729cb)]
    fn reference_210a1e63a01729cb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_210a1e63a01729cb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2173d14f85f10ddc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2173D14F85F10DDC,
        GROUP_NAME,
        "count_javascript_s_n_2173d14f85f10ddc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2173d14f85f10ddc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2173d14f85f10ddc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2173d14f85f10ddc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2173d14f85f10ddc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2173d14f85f10ddc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2173d14f85f10ddc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2173d14f85f10ddc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2173d14f85f10ddc)]
    #[bench::space_run(args = (8usize), setup = setup_native_2173d14f85f10ddc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2173d14f85f10ddc)]
    #[bench::alternating(args = (10usize), setup = setup_native_2173d14f85f10ddc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2173d14f85f10ddc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2173d14f85f10ddc)]
    fn native_2173d14f85f10ddc(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2173d14f85f10ddc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2173d14f85f10ddc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2173D14F85F10DDC, GROUP_NAME, "count_rust_s_n_2173d14f85f10ddc")]
    #[bench::empty(args = (0usize), setup = setup_rust_2173d14f85f10ddc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2173d14f85f10ddc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2173d14f85f10ddc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2173d14f85f10ddc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2173d14f85f10ddc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2173d14f85f10ddc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2173d14f85f10ddc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2173d14f85f10ddc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2173d14f85f10ddc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2173d14f85f10ddc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2173d14f85f10ddc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2173d14f85f10ddc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2173d14f85f10ddc)]
    fn rust_2173d14f85f10ddc(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2173d14f85f10ddc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2173d14f85f10ddc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2173D14F85F10DDC,
        GROUP_NAME,
        "count_rust_s_n_2173d14f85f10ddc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2173d14f85f10ddc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2173d14f85f10ddc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2173d14f85f10ddc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2173d14f85f10ddc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2173d14f85f10ddc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2173d14f85f10ddc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2173d14f85f10ddc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2173d14f85f10ddc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2173d14f85f10ddc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2173d14f85f10ddc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2173d14f85f10ddc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2173d14f85f10ddc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2173d14f85f10ddc)]
    fn reference_2173d14f85f10ddc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2173d14f85f10ddc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2448b21e15074dd1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2448B21E15074DD1,
        GROUP_NAME,
        "count_javascript_s_n_u2028_u2029_2448b21e15074dd1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2448b21e15074dd1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2448b21e15074dd1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2448b21e15074dd1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2448b21e15074dd1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2448b21e15074dd1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2448b21e15074dd1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2448b21e15074dd1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2448b21e15074dd1)]
    #[bench::space_run(args = (8usize), setup = setup_native_2448b21e15074dd1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2448b21e15074dd1)]
    #[bench::alternating(args = (10usize), setup = setup_native_2448b21e15074dd1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2448b21e15074dd1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2448b21e15074dd1)]
    fn native_2448b21e15074dd1(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2448b21e15074dd1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2448b21e15074dd1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2448B21E15074DD1,
        GROUP_NAME,
        "count_rust_s_n_u2028_u2029_2448b21e15074dd1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2448b21e15074dd1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2448b21e15074dd1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2448b21e15074dd1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2448b21e15074dd1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2448b21e15074dd1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2448b21e15074dd1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2448b21e15074dd1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2448b21e15074dd1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2448b21e15074dd1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2448b21e15074dd1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2448b21e15074dd1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2448b21e15074dd1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2448b21e15074dd1)]
    fn rust_2448b21e15074dd1(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2448b21e15074dd1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2448b21e15074dd1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2448B21E15074DD1,
        GROUP_NAME,
        "count_rust_s_n_u2028_u2029_2448b21e15074dd1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2448b21e15074dd1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2448b21e15074dd1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2448b21e15074dd1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2448b21e15074dd1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2448b21e15074dd1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2448b21e15074dd1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2448b21e15074dd1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2448b21e15074dd1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2448b21e15074dd1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2448b21e15074dd1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2448b21e15074dd1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2448b21e15074dd1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2448b21e15074dd1)]
    fn reference_2448b21e15074dd1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2448b21e15074dd1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_29dc9f234d09a8df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_29DC9F234D09A8DF, GROUP_NAME, "count_rust_t_r_n_29dc9f234d09a8df")]
    #[bench::empty(args = (0usize), setup = setup_rust_29dc9f234d09a8df)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_29dc9f234d09a8df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_29dc9f234d09a8df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_29dc9f234d09a8df)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_29dc9f234d09a8df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_29dc9f234d09a8df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_29dc9f234d09a8df)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_29dc9f234d09a8df)]
    #[bench::space_run(args = (8usize), setup = setup_rust_29dc9f234d09a8df)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_29dc9f234d09a8df)]
    #[bench::alternating(args = (10usize), setup = setup_rust_29dc9f234d09a8df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_29dc9f234d09a8df)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_29dc9f234d09a8df)]
    fn rust_29dc9f234d09a8df(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_29dc9f234d09a8df"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_29dc9f234d09a8df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_29DC9F234D09A8DF,
        GROUP_NAME,
        "count_rust_t_r_n_29dc9f234d09a8df"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_29dc9f234d09a8df)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_29dc9f234d09a8df)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_29dc9f234d09a8df)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_29dc9f234d09a8df)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_29dc9f234d09a8df)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_29dc9f234d09a8df)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_29dc9f234d09a8df)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_29dc9f234d09a8df)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_29dc9f234d09a8df)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_29dc9f234d09a8df)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_29dc9f234d09a8df)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_29dc9f234d09a8df)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_29dc9f234d09a8df)]
    fn reference_29dc9f234d09a8df(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_29dc9f234d09a8df"
        );
        std::hint::black_box(result)
    }
    fn setup_native_29e6c3a84361af6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_29E6C3A84361AF6A,
        GROUP_NAME,
        "count_javascript_w_xa0_uffff_29e6c3a84361af6a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_29e6c3a84361af6a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_29e6c3a84361af6a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_29e6c3a84361af6a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_29e6c3a84361af6a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_29e6c3a84361af6a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_29e6c3a84361af6a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_29e6c3a84361af6a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_29e6c3a84361af6a)]
    #[bench::space_run(args = (8usize), setup = setup_native_29e6c3a84361af6a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_29e6c3a84361af6a)]
    #[bench::alternating(args = (10usize), setup = setup_native_29e6c3a84361af6a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_29e6c3a84361af6a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_29e6c3a84361af6a)]
    fn native_29e6c3a84361af6a(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_29e6c3a84361af6a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_29e6c3a84361af6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_29E6C3A84361AF6A,
        GROUP_NAME,
        "count_rust_w_xa0_uffff_29e6c3a84361af6a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_29e6c3a84361af6a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_29e6c3a84361af6a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_29e6c3a84361af6a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_29e6c3a84361af6a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_29e6c3a84361af6a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_29e6c3a84361af6a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_29e6c3a84361af6a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_29e6c3a84361af6a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_29e6c3a84361af6a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_29e6c3a84361af6a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_29e6c3a84361af6a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_29e6c3a84361af6a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_29e6c3a84361af6a)]
    fn rust_29e6c3a84361af6a(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_29e6c3a84361af6a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_29e6c3a84361af6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_29E6C3A84361AF6A,
        GROUP_NAME,
        "count_rust_w_xa0_uffff_29e6c3a84361af6a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_29e6c3a84361af6a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_29e6c3a84361af6a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_29e6c3a84361af6a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_29e6c3a84361af6a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_29e6c3a84361af6a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_29e6c3a84361af6a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_29e6c3a84361af6a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_29e6c3a84361af6a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_29e6c3a84361af6a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_29e6c3a84361af6a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_29e6c3a84361af6a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_29e6c3a84361af6a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_29e6c3a84361af6a)]
    fn reference_29e6c3a84361af6a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_29e6c3a84361af6a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2e669d7c686cfd27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2E669D7C686CFD27,
        GROUP_NAME,
        "count_rust_n_r_u2028_u2029_2e669d7c686cfd27"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2e669d7c686cfd27)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2e669d7c686cfd27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2e669d7c686cfd27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2e669d7c686cfd27)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2e669d7c686cfd27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2e669d7c686cfd27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2e669d7c686cfd27)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2e669d7c686cfd27)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2e669d7c686cfd27)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2e669d7c686cfd27)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2e669d7c686cfd27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2e669d7c686cfd27)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2e669d7c686cfd27)]
    fn rust_2e669d7c686cfd27(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2e669d7c686cfd27"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2e669d7c686cfd27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2E669D7C686CFD27,
        GROUP_NAME,
        "count_rust_n_r_u2028_u2029_2e669d7c686cfd27"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2e669d7c686cfd27)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2e669d7c686cfd27)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2e669d7c686cfd27)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2e669d7c686cfd27)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2e669d7c686cfd27)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2e669d7c686cfd27)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2e669d7c686cfd27)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2e669d7c686cfd27)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2e669d7c686cfd27)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2e669d7c686cfd27)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2e669d7c686cfd27)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2e669d7c686cfd27)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2e669d7c686cfd27)]
    fn reference_2e669d7c686cfd27(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2e669d7c686cfd27"
        );
        std::hint::black_box(result)
    }
    fn setup_native_371f9d9ead22784e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_371F9D9EAD22784E,
        GROUP_NAME,
        "count_javascript_s_u_fdd0_u_371f9d9ead22784e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_371f9d9ead22784e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_371f9d9ead22784e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_371f9d9ead22784e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_371f9d9ead22784e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_371f9d9ead22784e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_371f9d9ead22784e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_371f9d9ead22784e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_371f9d9ead22784e)]
    #[bench::space_run(args = (8usize), setup = setup_native_371f9d9ead22784e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_371f9d9ead22784e)]
    #[bench::alternating(args = (10usize), setup = setup_native_371f9d9ead22784e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_371f9d9ead22784e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_371f9d9ead22784e)]
    fn native_371f9d9ead22784e(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_371f9d9ead22784e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_371f9d9ead22784e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_371F9D9EAD22784E,
        GROUP_NAME,
        "count_rust_s_u_fdd0_u_371f9d9ead22784e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_371f9d9ead22784e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_371f9d9ead22784e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_371f9d9ead22784e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_371f9d9ead22784e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_371f9d9ead22784e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_371f9d9ead22784e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_371f9d9ead22784e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_371f9d9ead22784e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_371f9d9ead22784e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_371f9d9ead22784e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_371f9d9ead22784e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_371f9d9ead22784e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_371f9d9ead22784e)]
    fn rust_371f9d9ead22784e(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_371f9d9ead22784e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_371f9d9ead22784e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_371F9D9EAD22784E,
        GROUP_NAME,
        "count_rust_s_u_fdd0_u_371f9d9ead22784e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_371f9d9ead22784e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_371f9d9ead22784e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_371f9d9ead22784e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_371f9d9ead22784e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_371f9d9ead22784e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_371f9d9ead22784e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_371f9d9ead22784e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_371f9d9ead22784e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_371f9d9ead22784e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_371f9d9ead22784e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_371f9d9ead22784e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_371f9d9ead22784e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_371f9d9ead22784e)]
    fn reference_371f9d9ead22784e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_371f9d9ead22784e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_374a93fc35c7cc7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_374A93FC35C7CC7B,
        GROUP_NAME,
        "count_javascript_s_374a93fc35c7cc7b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_374a93fc35c7cc7b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_374a93fc35c7cc7b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_374a93fc35c7cc7b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_374a93fc35c7cc7b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_374a93fc35c7cc7b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_374a93fc35c7cc7b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_374a93fc35c7cc7b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_374a93fc35c7cc7b)]
    #[bench::space_run(args = (8usize), setup = setup_native_374a93fc35c7cc7b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_374a93fc35c7cc7b)]
    #[bench::alternating(args = (10usize), setup = setup_native_374a93fc35c7cc7b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_374a93fc35c7cc7b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_374a93fc35c7cc7b)]
    fn native_374a93fc35c7cc7b(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_374a93fc35c7cc7b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_374a93fc35c7cc7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_374A93FC35C7CC7B, GROUP_NAME, "count_rust_s_374a93fc35c7cc7b")]
    #[bench::empty(args = (0usize), setup = setup_rust_374a93fc35c7cc7b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_374a93fc35c7cc7b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_374a93fc35c7cc7b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_374a93fc35c7cc7b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_374a93fc35c7cc7b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_374a93fc35c7cc7b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_374a93fc35c7cc7b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_374a93fc35c7cc7b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_374a93fc35c7cc7b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_374a93fc35c7cc7b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_374a93fc35c7cc7b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_374a93fc35c7cc7b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_374a93fc35c7cc7b)]
    fn rust_374a93fc35c7cc7b(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_374a93fc35c7cc7b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_374a93fc35c7cc7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_374A93FC35C7CC7B,
        GROUP_NAME,
        "count_rust_s_374a93fc35c7cc7b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_374a93fc35c7cc7b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_374a93fc35c7cc7b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_374a93fc35c7cc7b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_374a93fc35c7cc7b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_374a93fc35c7cc7b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_374a93fc35c7cc7b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_374a93fc35c7cc7b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_374a93fc35c7cc7b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_374a93fc35c7cc7b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_374a93fc35c7cc7b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_374a93fc35c7cc7b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_374a93fc35c7cc7b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_374a93fc35c7cc7b)]
    fn reference_374a93fc35c7cc7b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_374a93fc35c7cc7b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3f69dab0cf92cc0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3F69DAB0CF92CC0C, GROUP_NAME, "count_rust_p_lu_3f69dab0cf92cc0c")]
    #[bench::empty(args = (0usize), setup = setup_rust_3f69dab0cf92cc0c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3f69dab0cf92cc0c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3f69dab0cf92cc0c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3f69dab0cf92cc0c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3f69dab0cf92cc0c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3f69dab0cf92cc0c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3f69dab0cf92cc0c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3f69dab0cf92cc0c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3f69dab0cf92cc0c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3f69dab0cf92cc0c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3f69dab0cf92cc0c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3f69dab0cf92cc0c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3f69dab0cf92cc0c)]
    fn rust_3f69dab0cf92cc0c(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3f69dab0cf92cc0c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3f69dab0cf92cc0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3F69DAB0CF92CC0C,
        GROUP_NAME,
        "count_rust_p_lu_3f69dab0cf92cc0c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3f69dab0cf92cc0c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3f69dab0cf92cc0c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3f69dab0cf92cc0c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3f69dab0cf92cc0c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3f69dab0cf92cc0c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3f69dab0cf92cc0c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3f69dab0cf92cc0c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3f69dab0cf92cc0c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3f69dab0cf92cc0c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3f69dab0cf92cc0c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3f69dab0cf92cc0c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3f69dab0cf92cc0c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3f69dab0cf92cc0c)]
    fn reference_3f69dab0cf92cc0c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3f69dab0cf92cc0c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3fb7deb0cfd4f429(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3FB7DEB0CFD4F429, GROUP_NAME, "count_rust_p_ll_3fb7deb0cfd4f429")]
    #[bench::empty(args = (0usize), setup = setup_rust_3fb7deb0cfd4f429)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3fb7deb0cfd4f429)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3fb7deb0cfd4f429)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3fb7deb0cfd4f429)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3fb7deb0cfd4f429)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3fb7deb0cfd4f429)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3fb7deb0cfd4f429)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3fb7deb0cfd4f429)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3fb7deb0cfd4f429)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3fb7deb0cfd4f429)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3fb7deb0cfd4f429)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3fb7deb0cfd4f429)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3fb7deb0cfd4f429)]
    fn rust_3fb7deb0cfd4f429(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3fb7deb0cfd4f429"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3fb7deb0cfd4f429(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3FB7DEB0CFD4F429,
        GROUP_NAME,
        "count_rust_p_ll_3fb7deb0cfd4f429"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3fb7deb0cfd4f429)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3fb7deb0cfd4f429)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3fb7deb0cfd4f429)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3fb7deb0cfd4f429)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3fb7deb0cfd4f429)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3fb7deb0cfd4f429)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3fb7deb0cfd4f429)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3fb7deb0cfd4f429)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3fb7deb0cfd4f429)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3fb7deb0cfd4f429)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3fb7deb0cfd4f429)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3fb7deb0cfd4f429)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3fb7deb0cfd4f429)]
    fn reference_3fb7deb0cfd4f429(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3fb7deb0cfd4f429"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4028a0cf8e355fd3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4028A0CF8E355FD3, GROUP_NAME, "count_rust_a_z_4028a0cf8e355fd3")]
    #[bench::empty(args = (0usize), setup = setup_rust_4028a0cf8e355fd3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4028a0cf8e355fd3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4028a0cf8e355fd3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4028a0cf8e355fd3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4028a0cf8e355fd3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4028a0cf8e355fd3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4028a0cf8e355fd3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4028a0cf8e355fd3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4028a0cf8e355fd3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4028a0cf8e355fd3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4028a0cf8e355fd3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4028a0cf8e355fd3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4028a0cf8e355fd3)]
    fn rust_4028a0cf8e355fd3(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4028a0cf8e355fd3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4028a0cf8e355fd3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4028A0CF8E355FD3,
        GROUP_NAME,
        "count_rust_a_z_4028a0cf8e355fd3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4028a0cf8e355fd3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4028a0cf8e355fd3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4028a0cf8e355fd3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4028a0cf8e355fd3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4028a0cf8e355fd3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4028a0cf8e355fd3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4028a0cf8e355fd3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4028a0cf8e355fd3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4028a0cf8e355fd3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4028a0cf8e355fd3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4028a0cf8e355fd3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4028a0cf8e355fd3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4028a0cf8e355fd3)]
    fn reference_4028a0cf8e355fd3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4028a0cf8e355fd3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_405e1a8b1f648452(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_405E1A8B1F648452,
        GROUP_NAME,
        "count_javascript_w_p_ascii_405e1a8b1f648452"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_405e1a8b1f648452)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_405e1a8b1f648452)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_405e1a8b1f648452)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_405e1a8b1f648452)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_405e1a8b1f648452)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_405e1a8b1f648452)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_405e1a8b1f648452)]
    #[bench::zero_run(args = (7usize), setup = setup_native_405e1a8b1f648452)]
    #[bench::space_run(args = (8usize), setup = setup_native_405e1a8b1f648452)]
    #[bench::newline_run(args = (9usize), setup = setup_native_405e1a8b1f648452)]
    #[bench::alternating(args = (10usize), setup = setup_native_405e1a8b1f648452)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_405e1a8b1f648452)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_405e1a8b1f648452)]
    fn native_405e1a8b1f648452(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_405e1a8b1f648452"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_405e1a8b1f648452(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_405E1A8B1F648452,
        GROUP_NAME,
        "count_rust_w_p_ascii_405e1a8b1f648452"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_405e1a8b1f648452)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_405e1a8b1f648452)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_405e1a8b1f648452)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_405e1a8b1f648452)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_405e1a8b1f648452)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_405e1a8b1f648452)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_405e1a8b1f648452)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_405e1a8b1f648452)]
    #[bench::space_run(args = (8usize), setup = setup_rust_405e1a8b1f648452)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_405e1a8b1f648452)]
    #[bench::alternating(args = (10usize), setup = setup_rust_405e1a8b1f648452)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_405e1a8b1f648452)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_405e1a8b1f648452)]
    fn rust_405e1a8b1f648452(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_405e1a8b1f648452"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_405e1a8b1f648452(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_405E1A8B1F648452,
        GROUP_NAME,
        "count_rust_w_p_ascii_405e1a8b1f648452"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_405e1a8b1f648452)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_405e1a8b1f648452)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_405e1a8b1f648452)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_405e1a8b1f648452)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_405e1a8b1f648452)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_405e1a8b1f648452)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_405e1a8b1f648452)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_405e1a8b1f648452)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_405e1a8b1f648452)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_405e1a8b1f648452)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_405e1a8b1f648452)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_405e1a8b1f648452)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_405e1a8b1f648452)]
    fn reference_405e1a8b1f648452(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_405e1a8b1f648452"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_478afaf01ee4e7e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_478AFAF01EE4E7E3, GROUP_NAME, "count_rust_t_p_c_478afaf01ee4e7e3")]
    #[bench::empty(args = (0usize), setup = setup_rust_478afaf01ee4e7e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_478afaf01ee4e7e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_478afaf01ee4e7e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_478afaf01ee4e7e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_478afaf01ee4e7e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_478afaf01ee4e7e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_478afaf01ee4e7e3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_478afaf01ee4e7e3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_478afaf01ee4e7e3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_478afaf01ee4e7e3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_478afaf01ee4e7e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_478afaf01ee4e7e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_478afaf01ee4e7e3)]
    fn rust_478afaf01ee4e7e3(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_478afaf01ee4e7e3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_478afaf01ee4e7e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_478AFAF01EE4E7E3,
        GROUP_NAME,
        "count_rust_t_p_c_478afaf01ee4e7e3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_478afaf01ee4e7e3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_478afaf01ee4e7e3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_478afaf01ee4e7e3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_478afaf01ee4e7e3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_478afaf01ee4e7e3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_478afaf01ee4e7e3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_478afaf01ee4e7e3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_478afaf01ee4e7e3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_478afaf01ee4e7e3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_478afaf01ee4e7e3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_478afaf01ee4e7e3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_478afaf01ee4e7e3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_478afaf01ee4e7e3)]
    fn reference_478afaf01ee4e7e3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_478afaf01ee4e7e3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4a4c528d4d41db51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4A4C528D4D41DB51,
        GROUP_NAME,
        "count_rust_p_script_extensions_hangul_4a4c528d4d41db51"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4a4c528d4d41db51)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4a4c528d4d41db51)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4a4c528d4d41db51)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4a4c528d4d41db51)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4a4c528d4d41db51)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4a4c528d4d41db51)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4a4c528d4d41db51)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4a4c528d4d41db51)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4a4c528d4d41db51)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4a4c528d4d41db51)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4a4c528d4d41db51)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4a4c528d4d41db51)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4a4c528d4d41db51)]
    fn rust_4a4c528d4d41db51(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4a4c528d4d41db51"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4a4c528d4d41db51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4A4C528D4D41DB51,
        GROUP_NAME,
        "count_rust_p_script_extensions_hangul_4a4c528d4d41db51"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4a4c528d4d41db51)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4a4c528d4d41db51)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4a4c528d4d41db51)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4a4c528d4d41db51)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4a4c528d4d41db51)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4a4c528d4d41db51)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4a4c528d4d41db51)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4a4c528d4d41db51)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4a4c528d4d41db51)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4a4c528d4d41db51)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4a4c528d4d41db51)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4a4c528d4d41db51)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4a4c528d4d41db51)]
    fn reference_4a4c528d4d41db51(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4a4c528d4d41db51"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4bf69cea596702c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4BF69CEA596702C0,
        GROUP_NAME,
        "count_javascript_s_u0000_u001f_u007f_4bf69cea596702c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4bf69cea596702c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4bf69cea596702c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4bf69cea596702c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4bf69cea596702c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4bf69cea596702c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4bf69cea596702c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4bf69cea596702c0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4bf69cea596702c0)]
    #[bench::space_run(args = (8usize), setup = setup_native_4bf69cea596702c0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4bf69cea596702c0)]
    #[bench::alternating(args = (10usize), setup = setup_native_4bf69cea596702c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4bf69cea596702c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4bf69cea596702c0)]
    fn native_4bf69cea596702c0(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4bf69cea596702c0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4bf69cea596702c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4BF69CEA596702C0,
        GROUP_NAME,
        "count_rust_s_u0000_u001f_u007f_4bf69cea596702c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4bf69cea596702c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4bf69cea596702c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4bf69cea596702c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4bf69cea596702c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4bf69cea596702c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4bf69cea596702c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4bf69cea596702c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4bf69cea596702c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4bf69cea596702c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4bf69cea596702c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4bf69cea596702c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4bf69cea596702c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4bf69cea596702c0)]
    fn rust_4bf69cea596702c0(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4bf69cea596702c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4bf69cea596702c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4BF69CEA596702C0,
        GROUP_NAME,
        "count_rust_s_u0000_u001f_u007f_4bf69cea596702c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4bf69cea596702c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4bf69cea596702c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4bf69cea596702c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4bf69cea596702c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4bf69cea596702c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4bf69cea596702c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4bf69cea596702c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4bf69cea596702c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4bf69cea596702c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4bf69cea596702c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4bf69cea596702c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4bf69cea596702c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4bf69cea596702c0)]
    fn reference_4bf69cea596702c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4bf69cea596702c0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4cc705d385893b5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4CC705D385893B5B,
        GROUP_NAME,
        "count_rust_x20_x7f_4cc705d385893b5b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4cc705d385893b5b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4cc705d385893b5b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4cc705d385893b5b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4cc705d385893b5b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4cc705d385893b5b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4cc705d385893b5b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4cc705d385893b5b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4cc705d385893b5b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4cc705d385893b5b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4cc705d385893b5b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4cc705d385893b5b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4cc705d385893b5b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4cc705d385893b5b)]
    fn rust_4cc705d385893b5b(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4cc705d385893b5b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4cc705d385893b5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4CC705D385893B5B,
        GROUP_NAME,
        "count_rust_x20_x7f_4cc705d385893b5b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4cc705d385893b5b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4cc705d385893b5b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4cc705d385893b5b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4cc705d385893b5b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4cc705d385893b5b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4cc705d385893b5b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4cc705d385893b5b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4cc705d385893b5b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4cc705d385893b5b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4cc705d385893b5b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4cc705d385893b5b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4cc705d385893b5b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4cc705d385893b5b)]
    fn reference_4cc705d385893b5b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4cc705d385893b5b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4cd105d385918fe0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4CD105D385918FE0,
        GROUP_NAME,
        "count_rust_x20_x7e_4cd105d385918fe0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4cd105d385918fe0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4cd105d385918fe0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4cd105d385918fe0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4cd105d385918fe0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4cd105d385918fe0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4cd105d385918fe0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4cd105d385918fe0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4cd105d385918fe0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4cd105d385918fe0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4cd105d385918fe0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4cd105d385918fe0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4cd105d385918fe0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4cd105d385918fe0)]
    fn rust_4cd105d385918fe0(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4cd105d385918fe0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4cd105d385918fe0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4CD105D385918FE0,
        GROUP_NAME,
        "count_rust_x20_x7e_4cd105d385918fe0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4cd105d385918fe0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4cd105d385918fe0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4cd105d385918fe0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4cd105d385918fe0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4cd105d385918fe0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4cd105d385918fe0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4cd105d385918fe0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4cd105d385918fe0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4cd105d385918fe0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4cd105d385918fe0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4cd105d385918fe0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4cd105d385918fe0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4cd105d385918fe0)]
    fn reference_4cd105d385918fe0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4cd105d385918fe0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4dd5c596076fb01d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4DD5C596076FB01D,
        GROUP_NAME,
        "count_javascript_s_4dd5c596076fb01d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4dd5c596076fb01d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4dd5c596076fb01d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4dd5c596076fb01d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4dd5c596076fb01d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4dd5c596076fb01d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4dd5c596076fb01d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4dd5c596076fb01d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4dd5c596076fb01d)]
    #[bench::space_run(args = (8usize), setup = setup_native_4dd5c596076fb01d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4dd5c596076fb01d)]
    #[bench::alternating(args = (10usize), setup = setup_native_4dd5c596076fb01d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4dd5c596076fb01d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4dd5c596076fb01d)]
    fn native_4dd5c596076fb01d(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4dd5c596076fb01d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4dd5c596076fb01d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4DD5C596076FB01D, GROUP_NAME, "count_rust_s_4dd5c596076fb01d")]
    #[bench::empty(args = (0usize), setup = setup_rust_4dd5c596076fb01d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4dd5c596076fb01d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4dd5c596076fb01d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4dd5c596076fb01d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4dd5c596076fb01d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4dd5c596076fb01d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4dd5c596076fb01d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4dd5c596076fb01d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4dd5c596076fb01d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4dd5c596076fb01d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4dd5c596076fb01d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4dd5c596076fb01d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4dd5c596076fb01d)]
    fn rust_4dd5c596076fb01d(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4dd5c596076fb01d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4dd5c596076fb01d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4DD5C596076FB01D,
        GROUP_NAME,
        "count_rust_s_4dd5c596076fb01d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4dd5c596076fb01d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4dd5c596076fb01d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4dd5c596076fb01d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4dd5c596076fb01d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4dd5c596076fb01d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4dd5c596076fb01d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4dd5c596076fb01d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4dd5c596076fb01d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4dd5c596076fb01d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4dd5c596076fb01d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4dd5c596076fb01d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4dd5c596076fb01d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4dd5c596076fb01d)]
    fn reference_4dd5c596076fb01d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4dd5c596076fb01d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5292a186a9bcc043(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5292A186A9BCC043,
        GROUP_NAME,
        "count_rust_u007f_uffff_5292a186a9bcc043"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5292a186a9bcc043)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5292a186a9bcc043)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5292a186a9bcc043)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5292a186a9bcc043)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5292a186a9bcc043)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5292a186a9bcc043)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5292a186a9bcc043)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5292a186a9bcc043)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5292a186a9bcc043)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5292a186a9bcc043)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5292a186a9bcc043)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5292a186a9bcc043)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5292a186a9bcc043)]
    fn rust_5292a186a9bcc043(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5292a186a9bcc043"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5292a186a9bcc043(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5292A186A9BCC043,
        GROUP_NAME,
        "count_rust_u007f_uffff_5292a186a9bcc043"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5292a186a9bcc043)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5292a186a9bcc043)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5292a186a9bcc043)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5292a186a9bcc043)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5292a186a9bcc043)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5292a186a9bcc043)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5292a186a9bcc043)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5292a186a9bcc043)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5292a186a9bcc043)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5292a186a9bcc043)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5292a186a9bcc043)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5292a186a9bcc043)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5292a186a9bcc043)]
    fn reference_5292a186a9bcc043(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5292a186a9bcc043"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_54be68dcc54c89a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_54BE68DCC54C89A9, GROUP_NAME, "count_rust_n_54be68dcc54c89a9")]
    #[bench::empty(args = (0usize), setup = setup_rust_54be68dcc54c89a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_54be68dcc54c89a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_54be68dcc54c89a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_54be68dcc54c89a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_54be68dcc54c89a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_54be68dcc54c89a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_54be68dcc54c89a9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_54be68dcc54c89a9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_54be68dcc54c89a9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_54be68dcc54c89a9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_54be68dcc54c89a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_54be68dcc54c89a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_54be68dcc54c89a9)]
    fn rust_54be68dcc54c89a9(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_54be68dcc54c89a9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_54be68dcc54c89a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_54BE68DCC54C89A9,
        GROUP_NAME,
        "count_rust_n_54be68dcc54c89a9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_54be68dcc54c89a9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_54be68dcc54c89a9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_54be68dcc54c89a9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_54be68dcc54c89a9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_54be68dcc54c89a9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_54be68dcc54c89a9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_54be68dcc54c89a9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_54be68dcc54c89a9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_54be68dcc54c89a9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_54be68dcc54c89a9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_54be68dcc54c89a9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_54be68dcc54c89a9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_54be68dcc54c89a9)]
    fn reference_54be68dcc54c89a9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_54be68dcc54c89a9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_57894c6664eb2fde(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_57894C6664EB2FDE,
        GROUP_NAME,
        "count_rust_pattern_57894c6664eb2fde"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_57894c6664eb2fde)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_57894c6664eb2fde)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_57894c6664eb2fde)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_57894c6664eb2fde)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_57894c6664eb2fde)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_57894c6664eb2fde)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_57894c6664eb2fde)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_57894c6664eb2fde)]
    #[bench::space_run(args = (8usize), setup = setup_rust_57894c6664eb2fde)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_57894c6664eb2fde)]
    #[bench::alternating(args = (10usize), setup = setup_rust_57894c6664eb2fde)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_57894c6664eb2fde)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_57894c6664eb2fde)]
    fn rust_57894c6664eb2fde(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_57894c6664eb2fde"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_57894c6664eb2fde(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_57894C6664EB2FDE,
        GROUP_NAME,
        "count_rust_pattern_57894c6664eb2fde"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_57894c6664eb2fde)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_57894c6664eb2fde)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_57894c6664eb2fde)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_57894c6664eb2fde)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_57894c6664eb2fde)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_57894c6664eb2fde)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_57894c6664eb2fde)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_57894c6664eb2fde)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_57894c6664eb2fde)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_57894c6664eb2fde)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_57894c6664eb2fde)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_57894c6664eb2fde)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_57894c6664eb2fde)]
    fn reference_57894c6664eb2fde(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_57894c6664eb2fde"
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
                criterion::BenchmarkId::new(NATIVE_09504D07B5DE7C38.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_09504d07b5de7c38(regime);
                    bencher.iter(|| native_09504d07b5de7c38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09504D07B5DE7C38.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09504d07b5de7c38(regime);
                    bencher.iter(|| rust_09504d07b5de7c38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09504D07B5DE7C38.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09504d07b5de7c38(regime);
                    bencher.iter(|| reference_09504d07b5de7c38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_09505107B5DE8304.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_09505107b5de8304(regime);
                    bencher.iter(|| native_09505107b5de8304(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09505107B5DE8304.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09505107b5de8304(regime);
                    bencher.iter(|| rust_09505107b5de8304(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09505107B5DE8304.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09505107b5de8304(regime);
                    bencher.iter(|| reference_09505107b5de8304(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_09506407B5DEA34D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_09506407b5dea34d(regime);
                    bencher.iter(|| native_09506407b5dea34d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09506407B5DEA34D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09506407b5dea34d(regime);
                    bencher.iter(|| rust_09506407b5dea34d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09506407B5DEA34D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09506407b5dea34d(regime);
                    bencher.iter(|| reference_09506407b5dea34d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0BAB424DC62B3F05.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0bab424dc62b3f05(regime);
                    bencher.iter(|| native_0bab424dc62b3f05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0BAB424DC62B3F05.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0bab424dc62b3f05(regime);
                    bencher.iter(|| rust_0bab424dc62b3f05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0BAB424DC62B3F05.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0bab424dc62b3f05(regime);
                    bencher.iter(|| reference_0bab424dc62b3f05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1041A6E7081A62E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1041a6e7081a62e6(regime);
                    bencher.iter(|| rust_1041a6e7081a62e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1041A6E7081A62E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1041a6e7081a62e6(regime);
                    bencher.iter(|| reference_1041a6e7081a62e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_119212E29F647632.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_119212e29f647632(regime);
                    bencher.iter(|| rust_119212e29f647632(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_119212E29F647632.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_119212e29f647632(regime);
                    bencher.iter(|| reference_119212e29f647632(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_13D34A856973E0E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_13d34a856973e0e1(regime);
                    bencher.iter(|| rust_13d34a856973e0e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_13D34A856973E0E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_13d34a856973e0e1(regime);
                    bencher.iter(|| reference_13d34a856973e0e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_18A50472A47928C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_18a50472a47928c3(regime);
                    bencher.iter(|| native_18a50472a47928c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_18A50472A47928C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_18a50472a47928c3(regime);
                    bencher.iter(|| rust_18a50472a47928c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_18A50472A47928C3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_18a50472a47928c3(regime);
                    bencher.iter(|| reference_18a50472a47928c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1BDC430B6FBA7231.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1bdc430b6fba7231(regime);
                    bencher.iter(|| native_1bdc430b6fba7231(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1BDC430B6FBA7231.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1bdc430b6fba7231(regime);
                    bencher.iter(|| rust_1bdc430b6fba7231(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1BDC430B6FBA7231.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1bdc430b6fba7231(regime);
                    bencher.iter(|| reference_1bdc430b6fba7231(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1BFB7F0B6FD588B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1bfb7f0b6fd588b4(regime);
                    bencher.iter(|| native_1bfb7f0b6fd588b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1BFB7F0B6FD588B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1bfb7f0b6fd588b4(regime);
                    bencher.iter(|| rust_1bfb7f0b6fd588b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1BFB7F0B6FD588B4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1bfb7f0b6fd588b4(regime);
                    bencher.iter(|| reference_1bfb7f0b6fd588b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_20C6914F855DEB47.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_20c6914f855deb47(regime);
                    bencher.iter(|| native_20c6914f855deb47(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_20C6914F855DEB47.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_20c6914f855deb47(regime);
                    bencher.iter(|| rust_20c6914f855deb47(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_20C6914F855DEB47.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_20c6914f855deb47(regime);
                    bencher.iter(|| reference_20c6914f855deb47(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_210A1E63A01729CB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_210a1e63a01729cb(regime);
                    bencher.iter(|| native_210a1e63a01729cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_210A1E63A01729CB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_210a1e63a01729cb(regime);
                    bencher.iter(|| rust_210a1e63a01729cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_210A1E63A01729CB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_210a1e63a01729cb(regime);
                    bencher.iter(|| reference_210a1e63a01729cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2173D14F85F10DDC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2173d14f85f10ddc(regime);
                    bencher.iter(|| native_2173d14f85f10ddc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2173D14F85F10DDC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2173d14f85f10ddc(regime);
                    bencher.iter(|| rust_2173d14f85f10ddc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2173D14F85F10DDC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2173d14f85f10ddc(regime);
                    bencher.iter(|| reference_2173d14f85f10ddc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2448B21E15074DD1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2448b21e15074dd1(regime);
                    bencher.iter(|| native_2448b21e15074dd1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2448B21E15074DD1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2448b21e15074dd1(regime);
                    bencher.iter(|| rust_2448b21e15074dd1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2448B21E15074DD1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2448b21e15074dd1(regime);
                    bencher.iter(|| reference_2448b21e15074dd1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_29DC9F234D09A8DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_29dc9f234d09a8df(regime);
                    bencher.iter(|| rust_29dc9f234d09a8df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_29DC9F234D09A8DF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_29dc9f234d09a8df(regime);
                    bencher.iter(|| reference_29dc9f234d09a8df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_29E6C3A84361AF6A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_29e6c3a84361af6a(regime);
                    bencher.iter(|| native_29e6c3a84361af6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_29E6C3A84361AF6A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_29e6c3a84361af6a(regime);
                    bencher.iter(|| rust_29e6c3a84361af6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_29E6C3A84361AF6A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_29e6c3a84361af6a(regime);
                    bencher.iter(|| reference_29e6c3a84361af6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2E669D7C686CFD27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2e669d7c686cfd27(regime);
                    bencher.iter(|| rust_2e669d7c686cfd27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2E669D7C686CFD27.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2e669d7c686cfd27(regime);
                    bencher.iter(|| reference_2e669d7c686cfd27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_371F9D9EAD22784E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_371f9d9ead22784e(regime);
                    bencher.iter(|| native_371f9d9ead22784e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_371F9D9EAD22784E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_371f9d9ead22784e(regime);
                    bencher.iter(|| rust_371f9d9ead22784e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_371F9D9EAD22784E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_371f9d9ead22784e(regime);
                    bencher.iter(|| reference_371f9d9ead22784e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_374A93FC35C7CC7B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_374a93fc35c7cc7b(regime);
                    bencher.iter(|| native_374a93fc35c7cc7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_374A93FC35C7CC7B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_374a93fc35c7cc7b(regime);
                    bencher.iter(|| rust_374a93fc35c7cc7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_374A93FC35C7CC7B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_374a93fc35c7cc7b(regime);
                    bencher.iter(|| reference_374a93fc35c7cc7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3F69DAB0CF92CC0C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3f69dab0cf92cc0c(regime);
                    bencher.iter(|| rust_3f69dab0cf92cc0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3F69DAB0CF92CC0C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3f69dab0cf92cc0c(regime);
                    bencher.iter(|| reference_3f69dab0cf92cc0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3FB7DEB0CFD4F429.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3fb7deb0cfd4f429(regime);
                    bencher.iter(|| rust_3fb7deb0cfd4f429(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3FB7DEB0CFD4F429.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3fb7deb0cfd4f429(regime);
                    bencher.iter(|| reference_3fb7deb0cfd4f429(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4028A0CF8E355FD3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4028a0cf8e355fd3(regime);
                    bencher.iter(|| rust_4028a0cf8e355fd3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4028A0CF8E355FD3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4028a0cf8e355fd3(regime);
                    bencher.iter(|| reference_4028a0cf8e355fd3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_405E1A8B1F648452.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_405e1a8b1f648452(regime);
                    bencher.iter(|| native_405e1a8b1f648452(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_405E1A8B1F648452.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_405e1a8b1f648452(regime);
                    bencher.iter(|| rust_405e1a8b1f648452(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_405E1A8B1F648452.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_405e1a8b1f648452(regime);
                    bencher.iter(|| reference_405e1a8b1f648452(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_478AFAF01EE4E7E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_478afaf01ee4e7e3(regime);
                    bencher.iter(|| rust_478afaf01ee4e7e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_478AFAF01EE4E7E3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_478afaf01ee4e7e3(regime);
                    bencher.iter(|| reference_478afaf01ee4e7e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4A4C528D4D41DB51.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4a4c528d4d41db51(regime);
                    bencher.iter(|| rust_4a4c528d4d41db51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4A4C528D4D41DB51.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4a4c528d4d41db51(regime);
                    bencher.iter(|| reference_4a4c528d4d41db51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4BF69CEA596702C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4bf69cea596702c0(regime);
                    bencher.iter(|| native_4bf69cea596702c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4BF69CEA596702C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4bf69cea596702c0(regime);
                    bencher.iter(|| rust_4bf69cea596702c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4BF69CEA596702C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4bf69cea596702c0(regime);
                    bencher.iter(|| reference_4bf69cea596702c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4CC705D385893B5B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4cc705d385893b5b(regime);
                    bencher.iter(|| rust_4cc705d385893b5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4CC705D385893B5B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4cc705d385893b5b(regime);
                    bencher.iter(|| reference_4cc705d385893b5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4CD105D385918FE0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4cd105d385918fe0(regime);
                    bencher.iter(|| rust_4cd105d385918fe0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4CD105D385918FE0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4cd105d385918fe0(regime);
                    bencher.iter(|| reference_4cd105d385918fe0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4DD5C596076FB01D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4dd5c596076fb01d(regime);
                    bencher.iter(|| native_4dd5c596076fb01d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4DD5C596076FB01D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4dd5c596076fb01d(regime);
                    bencher.iter(|| rust_4dd5c596076fb01d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4DD5C596076FB01D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4dd5c596076fb01d(regime);
                    bencher.iter(|| reference_4dd5c596076fb01d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5292A186A9BCC043.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5292a186a9bcc043(regime);
                    bencher.iter(|| rust_5292a186a9bcc043(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5292A186A9BCC043.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5292a186a9bcc043(regime);
                    bencher.iter(|| reference_5292a186a9bcc043(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_54BE68DCC54C89A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_54be68dcc54c89a9(regime);
                    bencher.iter(|| rust_54be68dcc54c89a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_54BE68DCC54C89A9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_54be68dcc54c89a9(regime);
                    bencher.iter(|| reference_54be68dcc54c89a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_57894C6664EB2FDE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_57894c6664eb2fde(regime);
                    bencher.iter(|| rust_57894c6664eb2fde(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_57894C6664EB2FDE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_57894c6664eb2fde(regime);
                    bencher.iter(|| reference_57894c6664eb2fde(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_09504D07B5DE7C38 , RUST_09504D07B5DE7C38 , REFERENCE_09504D07B5DE7C38 , NATIVE_09505107B5DE8304 , RUST_09505107B5DE8304 , REFERENCE_09505107B5DE8304 , NATIVE_09506407B5DEA34D , RUST_09506407B5DEA34D , REFERENCE_09506407B5DEA34D , NATIVE_0BAB424DC62B3F05 , RUST_0BAB424DC62B3F05 , REFERENCE_0BAB424DC62B3F05 , RUST_1041A6E7081A62E6 , REFERENCE_1041A6E7081A62E6 , RUST_119212E29F647632 , REFERENCE_119212E29F647632 , RUST_13D34A856973E0E1 , REFERENCE_13D34A856973E0E1 , NATIVE_18A50472A47928C3 , RUST_18A50472A47928C3 , REFERENCE_18A50472A47928C3 , NATIVE_1BDC430B6FBA7231 , RUST_1BDC430B6FBA7231 , REFERENCE_1BDC430B6FBA7231 , NATIVE_1BFB7F0B6FD588B4 , RUST_1BFB7F0B6FD588B4 , REFERENCE_1BFB7F0B6FD588B4 , NATIVE_20C6914F855DEB47 , RUST_20C6914F855DEB47 , REFERENCE_20C6914F855DEB47 , NATIVE_210A1E63A01729CB , RUST_210A1E63A01729CB , REFERENCE_210A1E63A01729CB , NATIVE_2173D14F85F10DDC , RUST_2173D14F85F10DDC , REFERENCE_2173D14F85F10DDC , NATIVE_2448B21E15074DD1 , RUST_2448B21E15074DD1 , REFERENCE_2448B21E15074DD1 , RUST_29DC9F234D09A8DF , REFERENCE_29DC9F234D09A8DF , NATIVE_29E6C3A84361AF6A , RUST_29E6C3A84361AF6A , REFERENCE_29E6C3A84361AF6A , RUST_2E669D7C686CFD27 , REFERENCE_2E669D7C686CFD27 , NATIVE_371F9D9EAD22784E , RUST_371F9D9EAD22784E , REFERENCE_371F9D9EAD22784E , NATIVE_374A93FC35C7CC7B , RUST_374A93FC35C7CC7B , REFERENCE_374A93FC35C7CC7B , RUST_3F69DAB0CF92CC0C , REFERENCE_3F69DAB0CF92CC0C , RUST_3FB7DEB0CFD4F429 , REFERENCE_3FB7DEB0CFD4F429 , RUST_4028A0CF8E355FD3 , REFERENCE_4028A0CF8E355FD3 , NATIVE_405E1A8B1F648452 , RUST_405E1A8B1F648452 , REFERENCE_405E1A8B1F648452 , RUST_478AFAF01EE4E7E3 , REFERENCE_478AFAF01EE4E7E3 , RUST_4A4C528D4D41DB51 , REFERENCE_4A4C528D4D41DB51 , NATIVE_4BF69CEA596702C0 , RUST_4BF69CEA596702C0 , REFERENCE_4BF69CEA596702C0 , RUST_4CC705D385893B5B , REFERENCE_4CC705D385893B5B , RUST_4CD105D385918FE0 , REFERENCE_4CD105D385918FE0 , NATIVE_4DD5C596076FB01D , RUST_4DD5C596076FB01D , REFERENCE_4DD5C596076FB01D , RUST_5292A186A9BCC043 , REFERENCE_5292A186A9BCC043 , RUST_54BE68DCC54C89A9 , REFERENCE_54BE68DCC54C89A9 , RUST_57894C6664EB2FDE , REFERENCE_57894C6664EB2FDE] , } , } ,);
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
