//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_nested_repeat_unicode_anchored_004";
regexity::regex!(Native0, "^git(?:\\+[^:]+)?:", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^git(?:\\+[^:]+)?:", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^@(?:-\\w+-)?keyframes$", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^@(?:-\\w+-)?keyframes$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^#!\\/(?:usr\\/(?:local\\/)?)?bin\\/(\\S+)",
    dialect = JavaScript
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^#!\\/(?:usr\\/(?:local\\/)?)?bin\\/(\\S+)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^refs\\/tags\\/v?\\d+\\.\\d+\\.\\d+(?:[-+].+)?(?:\\^\\{\\})?$",
    dialect = JavaScript
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "^refs\\/tags\\/v?\\d+\\.\\d+\\.\\d+(?:[-+].+)?(?:\\^\\{\\})?$",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^https?:(\\/\\/(?:[^/]+\\.)?npmjs.org(?:$|\\/))",
    dialect = JavaScript
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^https?:(\\/\\/(?:[^/]+\\.)?npmjs.org(?:$|\\/))",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^## (?:<small>)?\\[([^\\]]+)\\]\\(([^)]+)\\)(?: \\((\\d{4}-\\d{2}-\\d{2})\\))?",
    dialect = JavaScript
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^## (?:<small>)?\\[([^\\]]+)\\]\\(([^)]+)\\)(?: \\((\\d{4}-\\d{2}-\\d{2})\\))?",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^https?:\\/\\/(?:([^/]+?)@)?github.com\\/([^/#]+)\\/([^/#]+?)(?:\\.git)?(?:#(.*))?$",
    dialect = JavaScript
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "^https?:\\/\\/(?:([^/]+?)@)?github.com\\/([^/#]+)\\/([^/#]+?)(?:\\.git)?(?:#(.*))?$",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^https?:\\/\\/(?:([^/]+?)@)?github.com\\/([^/#]+)\\/([^/#]+)\\/tarball\\/([^/#]+)(?:#(.*))?$",
    dialect = JavaScript
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^https?:\\/\\/(?:([^/]+?)@)?github.com\\/([^/#]+)\\/([^/#]+)\\/tarball\\/([^/#]+)(?:#(.*))?$",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^https?:\\/\\/(?:(?:[^:]+\\.)?localhost|127\\.0\\.0\\.1|\\[::1\\])(?::\\d+)?$",
    dialect = JavaScript
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "^https?:\\/\\/(?:(?:[^:]+\\.)?localhost|127\\.0\\.0\\.1|\\[::1\\])(?::\\d+)?$",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^u\\+(?:([\\da-f]{0,6})(\\?{1,6})|([\\da-f]{1,6})(?:-([\\da-f]{1,6}))?)$",
    dialect = JavaScript
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^u\\+(?:([\\da-f]{0,6})(\\?{1,6})|([\\da-f]{1,6})(?:-([\\da-f]{1,6}))?)$",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^<(?:(?:(?:\\.\\.\\/)*|\\/?)(?:[\\w-]+(?:\\/[\\w-]+)+)?[\\w-]+\\.h(?:h|pp|\\+\\+)?|[a-z]\\w*)>",
    dialect = JavaScript
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^<(?:(?:(?:\\.\\.\\/)*|\\/?)(?:[\\w-]+(?:\\/[\\w-]+)+)?[\\w-]+\\.h(?:h|pp|\\+\\+)?|[a-z]\\w*)>",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^(?:[^/.]+(?:\\.[^/.]+)+|localhost)$",
    dialect = JavaScript
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^(?:[^/.]+(?:\\.[^/.]+)+|localhost)$",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^(?:\\d+(?:\\.\\d+)?%|to)$", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^(?:\\d+(?:\\.\\d+)?%|to)$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^(?:\\d*\\.\\d+|\\d+)(?:%|[a-z]+)?$",
    dialect = JavaScript
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^(?:\\d*\\.\\d+|\\d+)(?:%|[a-z]+)?$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^(?:\\p{Lu}[$\\u200c\\u200d\\p{ID_Continue}.]*|\\p{ID_Start}[$\\u200c\\u200d\\p{ID_Continue}]*(?:\\.[$\\u200c\\u200d\\p{ID_Continue}]+)+)$",
    dialect = JavaScript
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^(?:\\p{Lu}[$\\u200c\\u200d\\p{ID_Continue}.]*|\\p{ID_Start}[$\\u200c\\u200d\\p{ID_Continue}]*(?:\\.[$\\u200c\\u200d\\p{ID_Continue}]+)+)$",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^(?:0|[1-9]\\d*)\\.(?:0|[1-9]\\d*)\\.(?:0|[1-9]\\d*)(?:-(?:0|[1-9]\\d*|\\d*[a-z-][0-9a-z-]*)(?:\\.(?:0|[1-9]\\d*|\\d*[a-z-][0-9a-z-]*))*)?(?:\\+[0-9a-z-]+(?:\\.[0-9a-z-]+)*)?$",
    dialect = JavaScript
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "^(?:0|[1-9]\\d*)\\.(?:0|[1-9]\\d*)\\.(?:0|[1-9]\\d*)(?:-(?:0|[1-9]\\d*|\\d*[a-z-][0-9a-z-]*)(?:\\.(?:0|[1-9]\\d*|\\d*[a-z-][0-9a-z-]*))*)?(?:\\+[0-9a-z-]+(?:\\.[0-9a-z-]+)*)?$",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^(?:::|(?:0{1,4}:){1,4}:|(?:0{1,4}:){5})ffff:(\\d+\\.\\d+\\.\\d+\\.\\d+)$",
    dialect = JavaScript
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "^(?:::|(?:0{1,4}:){1,4}:|(?:0{1,4}:){5})ffff:(\\d+\\.\\d+\\.\\d+\\.\\d+)$",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^(?:0|0[0-7]*[89]\\d*|[1-9](?:_?\\d)*)$",
    dialect = JavaScript
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^(?:0|0[0-7]*[89]\\d*|[1-9](?:_?\\d)*)$",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^(?:nwjs|node-webkit)((\\d+)(?:\\.(\\d+))?)?$",
    dialect = JavaScript
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^(?:nwjs|node-webkit)((\\d+)(?:\\.(\\d+))?)?$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^(?:con|prn|aux|nul|com[1-9]|lpt[1-9])(?:\\..*)?$",
    dialect = JavaScript
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "^(?:con|prn|aux|nul|com[1-9]|lpt[1-9])(?:\\..*)?$",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\blinenums\\b(?::(\\d+))?", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\blinenums\\b(?::(\\d+))?", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "\\bnew\\s+URL\\s*\\(\\s*('[^']+'|\"[^\"]+\"|`[^`]+`)\\s*,\\s*import\\.meta\\.url\\s*(?:,\\s*)?\\)",
    dialect = JavaScript
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "\\bnew\\s+URL\\s*\\(\\s*('[^']+'|\"[^\"]+\"|`[^`]+`)\\s*,\\s*import\\.meta\\.url\\s*(?:,\\s*)?\\)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "\\bnew\\s+(?:Worker|SharedWorker)\\s*\\(\\s*(new\\s+URL\\s*\\(\\s*('[^']+'|\"[^\"]+\"|`[^`]+`)\\s*,\\s*import\\.meta\\.url\\s*(?:,\\s*)?\\))",
    dialect = JavaScript
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "\\bnew\\s+(?:Worker|SharedWorker)\\s*\\(\\s*(new\\s+URL\\s*\\(\\s*('[^']+'|\"[^\"]+\"|`[^`]+`)\\s*,\\s*import\\.meta\\.url\\s*(?:,\\s*)?\\))",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "\\bimport\\.meta\\.glob(?:<\\w+>)?\\s*\\(",
    dialect = JavaScript
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "\\bimport\\.meta\\.glob(?:<\\w+>)?\\s*\\(",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "([\\n\\r][^\\S\\n\\r]*)+$", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "([\\n\\r][^\\S\\n\\r]*)+$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "[\\w\\-@$]+(?:\\/[\\w\\-$]+)+$",
    dialect = JavaScript
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "[\\w\\-@$]+(?:\\/[\\w\\-$]+)+$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "(Seed:.*\\n)?Test Suites:.*\\nTests.*\\nSnapshots.*\\nTime.*(\\nRan all test suites)*.*\\n*$",
    dialect = JavaScript
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "(Seed:.*\\n)?Test Suites:.*\\nTests.*\\nSnapshots.*\\nTime.*(\\nRan all test suites)*.*\\n*$",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "\\(?(.+?)(?::(\\d+))?(?::(\\d+))?\\)?$",
    dialect = JavaScript
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "\\(?(.+?)(?::(\\d+))?(?::(\\d+))?\\)?$",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "-?\\d+(\\.\\d*)?(e-?\\d+)?$",
    dialect = JavaScript
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "-?\\d+(\\.\\d*)?(e-?\\d+)?$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "\\.(\\d+)(\\.[^/\\\\]*)?$", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\.(\\d+)(\\.[^/\\\\]*)?$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    ",([^,\\}\\]]*)(?:,([^,\\}\\]]*))?$",
    dialect = JavaScript
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, ",([^,\\}\\]]*)(?:,([^,\\}\\]]*))?$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    ",([^,\\]}]*)(?:,([^,\\]}]*))?$",
    dialect = JavaScript
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, ",([^,\\]}]*)(?:,([^,\\]}]*))?$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 12534usize,
        id: "47f5a5bdabcb69d4",
        pattern: "^git(?:\\+[^:]+)?:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-git/sources/gitUtils.ts",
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
        index: 10630usize,
        id: "e7abc2b0397dbff5",
        pattern: "^@(?:-\\w+-)?keyframes$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/CssParser.js",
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
        index: 8656usize,
        id: "ec2e1824f84838a4",
        pattern: "^#!\\/(?:usr\\/(?:local\\/)?)?bin\\/(\\S+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/utilities/get-interpreter.js",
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
        index: 12826usize,
        id: "660cfef733db0391",
        pattern: "^refs\\/tags\\/v?\\d+\\.\\d+\\.\\d+(?:[-+].+)?(?:\\^\\{\\})?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/resolving/git-resolver/src/index.ts",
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
        index: 12630usize,
        id: "f621c9ba0137fffa",
        pattern: "^https?:(\\/\\/(?:[^/]+\\.)?npmjs.org(?:$|\\/))",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-npm/sources/NpmSemverFetcher.ts",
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
        index: 8661usize,
        id: "4a2ec0cdd1f4d6f5",
        pattern: "^## (?:<small>)?\\[([^\\]]+)\\]\\(([^)]+)\\)(?: \\((\\d{4}-\\d{2}-\\d{2})\\))?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/scripts/mergeChangelog.ts",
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
        index: 12659usize,
        id: "3ff56a79f80c1361",
        pattern: "^https?:\\/\\/(?:([^/]+?)@)?github.com\\/([^/#]+)\\/([^/#]+?)(?:\\.git)?(?:#(.*))?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-github/sources/githubUtils.ts",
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
        index: 12658usize,
        id: "f7ac2b3a6f18a31f",
        pattern: "^https?:\\/\\/(?:([^/]+?)@)?github.com\\/([^/#]+)\\/([^/#]+)\\/tarball\\/([^/#]+)(?:#(.*))?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-github/sources/githubUtils.ts",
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
        index: 12657usize,
        id: "3043b217210cc16e",
        pattern: "^https?:\\/\\/(?:(?:[^:]+\\.)?localhost|127\\.0\\.0\\.1|\\[::1\\])(?::\\d+)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/constants.ts",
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
        index: 12887usize,
        id: "b032e01a0ae20ab9",
        pattern: "^u\\+(?:([\\da-f]{0,6})(\\?{1,6})|([\\da-f]{1,6})(?:-([\\da-f]{1,6}))?)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 10566usize,
        id: "c5ac0ec2b2aeba5c",
        pattern: "^<(?:(?:(?:\\.\\.\\/)*|\\/?)(?:[\\w-]+(?:\\/[\\w-]+)+)?[\\w-]+\\.h(?:h|pp|\\+\\+)?|[a-z]\\w*)>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
        index: 9149usize,
        id: "673c3ed967e36de9",
        pattern: "^(?:[^/.]+(?:\\.[^/.]+)+|localhost)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/sharing/utils.js",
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
        index: 9216usize,
        id: "96f0b3acb36de8f6",
        pattern: "^(?:\\d+(?:\\.\\d+)?%|to)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 9215usize,
        id: "cb3241420d4f4818",
        pattern: "^(?:\\d*\\.\\d+|\\d+)(?:%|[a-z]+)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 9220usize,
        id: "452ad734c1ecab38",
        pattern: "^(?:\\p{Lu}[$\\u200c\\u200d\\p{ID_Continue}.]*|\\p{ID_Start}[$\\u200c\\u200d\\p{ID_Continue}]*(?:\\.[$\\u200c\\u200d\\p{ID_Continue}]+)+)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/1-parse/state/element.js",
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
        index: 9068usize,
        id: "c8a82e17987c90a8",
        pattern: "^(?:0|[1-9]\\d*)\\.(?:0|[1-9]\\d*)\\.(?:0|[1-9]\\d*)(?:-(?:0|[1-9]\\d*|\\d*[a-z-][0-9a-z-]*)(?:\\.(?:0|[1-9]\\d*|\\d*[a-z-][0-9a-z-]*))*)?(?:\\+[0-9a-z-]+(?:\\.[0-9a-z-]+)*)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/setup/setup.js",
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
        index: 9073usize,
        id: "da4299124b749086",
        pattern: "^(?:::|(?:0{1,4}:){1,4}:|(?:0{1,4}:){5})ffff:(\\d+\\.\\d+\\.\\d+\\.\\d+)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/helpers/shouldBypassProxy.js",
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
        index: 9065usize,
        id: "558adc69609978db",
        pattern: "^(?:0|0[0-7]*[89]\\d*|[1-9](?:_?\\d)*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/utils/ast-utils.js",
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
        index: 9299usize,
        id: "a7058f0dca314805",
        pattern: "^(?:nwjs|node-webkit)((\\d+)(?:\\.(\\d+))?)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/config/target.js",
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
        index: 9252usize,
        id: "dca5c14f110b42de",
        pattern: "^(?:con|prn|aux|nul|com[1-9]|lpt[1-9])(?:\\..*)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/releasing/commands/src/pack-app/packApp.ts",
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
        index: 7931usize,
        id: "9b8ca954498f574d",
        pattern: "\\blinenums\\b(?::(\\d+))?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
        index: 7939usize,
        id: "8fb79c259b81fc90",
        pattern: "\\bnew\\s+URL\\s*\\(\\s*('[^']+'|\"[^\"]+\"|`[^`]+`)\\s*,\\s*import\\.meta\\.url\\s*(?:,\\s*)?\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/assetImportMetaUrl.ts",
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
        index: 7938usize,
        id: "614ac41041f4f15c",
        pattern: "\\bnew\\s+(?:Worker|SharedWorker)\\s*\\(\\s*(new\\s+URL\\s*\\(\\s*('[^']+'|\"[^\"]+\"|`[^`]+`)\\s*,\\s*import\\.meta\\.url\\s*(?:,\\s*)?\\))",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/workerImportMetaUrl.ts",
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
        index: 7920usize,
        id: "e0437e0626226b9f",
        pattern: "\\bimport\\.meta\\.glob(?:<\\w+>)?\\s*\\(",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/importMetaGlob.ts",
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
        index: 2419usize,
        id: "db1a559c5295d94c",
        pattern: "([\\n\\r][^\\S\\n\\r]*)+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-handlebars/printer-glimmer.js",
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
        index: 5797usize,
        id: "700e88878325791f",
        pattern: "[\\w\\-@$]+(?:\\/[\\w\\-$]+)+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/config/flat-config-schema.js",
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
        index: 2156usize,
        id: "b60f7bdd2a9849a4",
        pattern: "(Seed:.*\\n)?Test Suites:.*\\nTests.*\\nSnapshots.*\\nTime.*(\\nRan all test suites)*.*\\n*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/e2e/Utils.ts",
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
        index: 6502usize,
        id: "b83baadcc0eaf55f",
        pattern: "\\(?(.+?)(?::(\\d+))?(?::(\\d+))?\\)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/parcel-bundler/parcel/blob/59484858a1a0bcbb71f74088956bb437a2db6505/packages/utils/error-overlay/src/utils/parser.js",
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
        index: 3361usize,
        id: "be2e00b78c2befd2",
        pattern: "-?\\d+(\\.\\d*)?(e-?\\d+)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/tools/cli-client/minimist.ts",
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
        index: 6630usize,
        id: "840e59458caa0ebe",
        pattern: "\\.(\\d+)(\\.[^/\\\\]*)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/commands/help.js",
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
        index: 3269usize,
        id: "2bf03b56cd113f64",
        pattern: ",([^,\\}\\]]*)(?:,([^,\\}\\]]*))?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/compiler-core/src/parser.ts",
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
        index: 3268usize,
        id: "bbf53532353e9e00",
        pattern: ",([^,\\]}]*)(?:,([^,\\]}]*))?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-html/embed/vue-v-for-directive.js",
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
    fn setup_rust_47f5a5bdabcb69d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_47F5A5BDABCB69D4, GROUP_NAME, "count_rust_git_47f5a5bdabcb69d4")]
    #[bench::empty(args = (0usize), setup = setup_rust_47f5a5bdabcb69d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_47f5a5bdabcb69d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_47f5a5bdabcb69d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_47f5a5bdabcb69d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_47f5a5bdabcb69d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_47f5a5bdabcb69d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_47f5a5bdabcb69d4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_47f5a5bdabcb69d4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_47f5a5bdabcb69d4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_47f5a5bdabcb69d4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_47f5a5bdabcb69d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_47f5a5bdabcb69d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_47f5a5bdabcb69d4)]
    fn rust_47f5a5bdabcb69d4(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_47f5a5bdabcb69d4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_47f5a5bdabcb69d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_47F5A5BDABCB69D4,
        GROUP_NAME,
        "count_rust_git_47f5a5bdabcb69d4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_47f5a5bdabcb69d4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_47f5a5bdabcb69d4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_47f5a5bdabcb69d4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_47f5a5bdabcb69d4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_47f5a5bdabcb69d4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_47f5a5bdabcb69d4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_47f5a5bdabcb69d4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_47f5a5bdabcb69d4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_47f5a5bdabcb69d4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_47f5a5bdabcb69d4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_47f5a5bdabcb69d4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_47f5a5bdabcb69d4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_47f5a5bdabcb69d4)]
    fn reference_47f5a5bdabcb69d4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_47f5a5bdabcb69d4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e7abc2b0397dbff5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E7ABC2B0397DBFF5,
        GROUP_NAME,
        "count_javascript_w_keyframes_e7abc2b0397dbff5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e7abc2b0397dbff5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e7abc2b0397dbff5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e7abc2b0397dbff5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e7abc2b0397dbff5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e7abc2b0397dbff5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e7abc2b0397dbff5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e7abc2b0397dbff5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e7abc2b0397dbff5)]
    #[bench::space_run(args = (8usize), setup = setup_native_e7abc2b0397dbff5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e7abc2b0397dbff5)]
    #[bench::alternating(args = (10usize), setup = setup_native_e7abc2b0397dbff5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e7abc2b0397dbff5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e7abc2b0397dbff5)]
    fn native_e7abc2b0397dbff5(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e7abc2b0397dbff5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e7abc2b0397dbff5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E7ABC2B0397DBFF5,
        GROUP_NAME,
        "count_rust_w_keyframes_e7abc2b0397dbff5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e7abc2b0397dbff5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e7abc2b0397dbff5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e7abc2b0397dbff5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e7abc2b0397dbff5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e7abc2b0397dbff5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e7abc2b0397dbff5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e7abc2b0397dbff5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e7abc2b0397dbff5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e7abc2b0397dbff5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e7abc2b0397dbff5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e7abc2b0397dbff5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e7abc2b0397dbff5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e7abc2b0397dbff5)]
    fn rust_e7abc2b0397dbff5(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e7abc2b0397dbff5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e7abc2b0397dbff5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E7ABC2B0397DBFF5,
        GROUP_NAME,
        "count_rust_w_keyframes_e7abc2b0397dbff5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e7abc2b0397dbff5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e7abc2b0397dbff5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e7abc2b0397dbff5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e7abc2b0397dbff5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e7abc2b0397dbff5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e7abc2b0397dbff5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e7abc2b0397dbff5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e7abc2b0397dbff5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e7abc2b0397dbff5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e7abc2b0397dbff5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e7abc2b0397dbff5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e7abc2b0397dbff5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e7abc2b0397dbff5)]
    fn reference_e7abc2b0397dbff5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e7abc2b0397dbff5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ec2e1824f84838a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EC2E1824F84838A4,
        GROUP_NAME,
        "count_javascript_usr_local_bin_s_ec2e1824f84838a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ec2e1824f84838a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ec2e1824f84838a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ec2e1824f84838a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ec2e1824f84838a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ec2e1824f84838a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ec2e1824f84838a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ec2e1824f84838a4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ec2e1824f84838a4)]
    #[bench::space_run(args = (8usize), setup = setup_native_ec2e1824f84838a4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ec2e1824f84838a4)]
    #[bench::alternating(args = (10usize), setup = setup_native_ec2e1824f84838a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ec2e1824f84838a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ec2e1824f84838a4)]
    fn native_ec2e1824f84838a4(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ec2e1824f84838a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec2e1824f84838a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EC2E1824F84838A4,
        GROUP_NAME,
        "count_rust_usr_local_bin_s_ec2e1824f84838a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ec2e1824f84838a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec2e1824f84838a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec2e1824f84838a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec2e1824f84838a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec2e1824f84838a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec2e1824f84838a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec2e1824f84838a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec2e1824f84838a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec2e1824f84838a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec2e1824f84838a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec2e1824f84838a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec2e1824f84838a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec2e1824f84838a4)]
    fn rust_ec2e1824f84838a4(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec2e1824f84838a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec2e1824f84838a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC2E1824F84838A4,
        GROUP_NAME,
        "count_rust_usr_local_bin_s_ec2e1824f84838a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec2e1824f84838a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec2e1824f84838a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec2e1824f84838a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec2e1824f84838a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec2e1824f84838a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec2e1824f84838a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec2e1824f84838a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec2e1824f84838a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec2e1824f84838a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec2e1824f84838a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec2e1824f84838a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec2e1824f84838a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec2e1824f84838a4)]
    fn reference_ec2e1824f84838a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec2e1824f84838a4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_660cfef733db0391(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_660CFEF733DB0391,
        GROUP_NAME,
        "count_javascript_refs_tags_v_d_660cfef733db0391"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_660cfef733db0391)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_660cfef733db0391)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_660cfef733db0391)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_660cfef733db0391)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_660cfef733db0391)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_660cfef733db0391)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_660cfef733db0391)]
    #[bench::zero_run(args = (7usize), setup = setup_native_660cfef733db0391)]
    #[bench::space_run(args = (8usize), setup = setup_native_660cfef733db0391)]
    #[bench::newline_run(args = (9usize), setup = setup_native_660cfef733db0391)]
    #[bench::alternating(args = (10usize), setup = setup_native_660cfef733db0391)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_660cfef733db0391)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_660cfef733db0391)]
    fn native_660cfef733db0391(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_660cfef733db0391"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_660cfef733db0391(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_660CFEF733DB0391,
        GROUP_NAME,
        "count_rust_refs_tags_v_d_660cfef733db0391"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_660cfef733db0391)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_660cfef733db0391)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_660cfef733db0391)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_660cfef733db0391)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_660cfef733db0391)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_660cfef733db0391)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_660cfef733db0391)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_660cfef733db0391)]
    #[bench::space_run(args = (8usize), setup = setup_rust_660cfef733db0391)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_660cfef733db0391)]
    #[bench::alternating(args = (10usize), setup = setup_rust_660cfef733db0391)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_660cfef733db0391)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_660cfef733db0391)]
    fn rust_660cfef733db0391(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_660cfef733db0391"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_660cfef733db0391(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_660CFEF733DB0391,
        GROUP_NAME,
        "count_rust_refs_tags_v_d_660cfef733db0391"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_660cfef733db0391)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_660cfef733db0391)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_660cfef733db0391)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_660cfef733db0391)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_660cfef733db0391)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_660cfef733db0391)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_660cfef733db0391)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_660cfef733db0391)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_660cfef733db0391)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_660cfef733db0391)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_660cfef733db0391)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_660cfef733db0391)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_660cfef733db0391)]
    fn reference_660cfef733db0391(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_660cfef733db0391"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f621c9ba0137fffa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F621C9BA0137FFFA,
        GROUP_NAME,
        "count_javascript_https_npmjs_org_f621c9ba0137fffa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f621c9ba0137fffa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f621c9ba0137fffa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f621c9ba0137fffa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f621c9ba0137fffa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f621c9ba0137fffa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f621c9ba0137fffa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f621c9ba0137fffa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f621c9ba0137fffa)]
    #[bench::space_run(args = (8usize), setup = setup_native_f621c9ba0137fffa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f621c9ba0137fffa)]
    #[bench::alternating(args = (10usize), setup = setup_native_f621c9ba0137fffa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f621c9ba0137fffa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f621c9ba0137fffa)]
    fn native_f621c9ba0137fffa(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f621c9ba0137fffa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f621c9ba0137fffa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F621C9BA0137FFFA,
        GROUP_NAME,
        "count_rust_https_npmjs_org_f621c9ba0137fffa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f621c9ba0137fffa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f621c9ba0137fffa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f621c9ba0137fffa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f621c9ba0137fffa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f621c9ba0137fffa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f621c9ba0137fffa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f621c9ba0137fffa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f621c9ba0137fffa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f621c9ba0137fffa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f621c9ba0137fffa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f621c9ba0137fffa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f621c9ba0137fffa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f621c9ba0137fffa)]
    fn rust_f621c9ba0137fffa(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f621c9ba0137fffa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f621c9ba0137fffa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F621C9BA0137FFFA,
        GROUP_NAME,
        "count_rust_https_npmjs_org_f621c9ba0137fffa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f621c9ba0137fffa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f621c9ba0137fffa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f621c9ba0137fffa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f621c9ba0137fffa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f621c9ba0137fffa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f621c9ba0137fffa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f621c9ba0137fffa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f621c9ba0137fffa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f621c9ba0137fffa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f621c9ba0137fffa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f621c9ba0137fffa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f621c9ba0137fffa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f621c9ba0137fffa)]
    fn reference_f621c9ba0137fffa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f621c9ba0137fffa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4a2ec0cdd1f4d6f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4A2EC0CDD1F4D6F5,
        GROUP_NAME,
        "count_javascript_small_d_4_d_4a2ec0cdd1f4d6f5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4a2ec0cdd1f4d6f5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4a2ec0cdd1f4d6f5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4a2ec0cdd1f4d6f5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4a2ec0cdd1f4d6f5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4a2ec0cdd1f4d6f5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4a2ec0cdd1f4d6f5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4a2ec0cdd1f4d6f5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4a2ec0cdd1f4d6f5)]
    #[bench::space_run(args = (8usize), setup = setup_native_4a2ec0cdd1f4d6f5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4a2ec0cdd1f4d6f5)]
    #[bench::alternating(args = (10usize), setup = setup_native_4a2ec0cdd1f4d6f5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4a2ec0cdd1f4d6f5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4a2ec0cdd1f4d6f5)]
    fn native_4a2ec0cdd1f4d6f5(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4a2ec0cdd1f4d6f5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4a2ec0cdd1f4d6f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4A2EC0CDD1F4D6F5,
        GROUP_NAME,
        "count_rust_small_d_4_d_4a2ec0cdd1f4d6f5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4a2ec0cdd1f4d6f5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4a2ec0cdd1f4d6f5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4a2ec0cdd1f4d6f5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4a2ec0cdd1f4d6f5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4a2ec0cdd1f4d6f5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4a2ec0cdd1f4d6f5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4a2ec0cdd1f4d6f5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4a2ec0cdd1f4d6f5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4a2ec0cdd1f4d6f5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4a2ec0cdd1f4d6f5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4a2ec0cdd1f4d6f5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4a2ec0cdd1f4d6f5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4a2ec0cdd1f4d6f5)]
    fn rust_4a2ec0cdd1f4d6f5(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4a2ec0cdd1f4d6f5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4a2ec0cdd1f4d6f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4A2EC0CDD1F4D6F5,
        GROUP_NAME,
        "count_rust_small_d_4_d_4a2ec0cdd1f4d6f5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4a2ec0cdd1f4d6f5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4a2ec0cdd1f4d6f5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4a2ec0cdd1f4d6f5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4a2ec0cdd1f4d6f5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4a2ec0cdd1f4d6f5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4a2ec0cdd1f4d6f5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4a2ec0cdd1f4d6f5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4a2ec0cdd1f4d6f5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4a2ec0cdd1f4d6f5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4a2ec0cdd1f4d6f5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4a2ec0cdd1f4d6f5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4a2ec0cdd1f4d6f5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4a2ec0cdd1f4d6f5)]
    fn reference_4a2ec0cdd1f4d6f5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4a2ec0cdd1f4d6f5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3ff56a79f80c1361(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3FF56A79F80C1361,
        GROUP_NAME,
        "count_javascript_https_github_com_git_3ff56a79f80c1361"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3ff56a79f80c1361)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3ff56a79f80c1361)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3ff56a79f80c1361)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3ff56a79f80c1361)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3ff56a79f80c1361)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3ff56a79f80c1361)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3ff56a79f80c1361)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3ff56a79f80c1361)]
    #[bench::space_run(args = (8usize), setup = setup_native_3ff56a79f80c1361)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3ff56a79f80c1361)]
    #[bench::alternating(args = (10usize), setup = setup_native_3ff56a79f80c1361)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3ff56a79f80c1361)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3ff56a79f80c1361)]
    fn native_3ff56a79f80c1361(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3ff56a79f80c1361"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3ff56a79f80c1361(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3FF56A79F80C1361,
        GROUP_NAME,
        "count_rust_https_github_com_git_3ff56a79f80c1361"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3ff56a79f80c1361)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3ff56a79f80c1361)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3ff56a79f80c1361)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3ff56a79f80c1361)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3ff56a79f80c1361)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3ff56a79f80c1361)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3ff56a79f80c1361)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3ff56a79f80c1361)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3ff56a79f80c1361)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3ff56a79f80c1361)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3ff56a79f80c1361)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3ff56a79f80c1361)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3ff56a79f80c1361)]
    fn rust_3ff56a79f80c1361(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3ff56a79f80c1361"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3ff56a79f80c1361(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3FF56A79F80C1361,
        GROUP_NAME,
        "count_rust_https_github_com_git_3ff56a79f80c1361"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3ff56a79f80c1361)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3ff56a79f80c1361)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3ff56a79f80c1361)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3ff56a79f80c1361)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3ff56a79f80c1361)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3ff56a79f80c1361)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3ff56a79f80c1361)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3ff56a79f80c1361)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3ff56a79f80c1361)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3ff56a79f80c1361)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3ff56a79f80c1361)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3ff56a79f80c1361)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3ff56a79f80c1361)]
    fn reference_3ff56a79f80c1361(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3ff56a79f80c1361"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f7ac2b3a6f18a31f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F7AC2B3A6F18A31F,
        GROUP_NAME,
        "count_javascript_https_github_com_tarball_f7ac2b3a6f18a31f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f7ac2b3a6f18a31f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f7ac2b3a6f18a31f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f7ac2b3a6f18a31f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f7ac2b3a6f18a31f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f7ac2b3a6f18a31f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f7ac2b3a6f18a31f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f7ac2b3a6f18a31f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f7ac2b3a6f18a31f)]
    #[bench::space_run(args = (8usize), setup = setup_native_f7ac2b3a6f18a31f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f7ac2b3a6f18a31f)]
    #[bench::alternating(args = (10usize), setup = setup_native_f7ac2b3a6f18a31f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f7ac2b3a6f18a31f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f7ac2b3a6f18a31f)]
    fn native_f7ac2b3a6f18a31f(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f7ac2b3a6f18a31f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f7ac2b3a6f18a31f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F7AC2B3A6F18A31F,
        GROUP_NAME,
        "count_rust_https_github_com_tarball_f7ac2b3a6f18a31f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f7ac2b3a6f18a31f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f7ac2b3a6f18a31f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f7ac2b3a6f18a31f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f7ac2b3a6f18a31f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f7ac2b3a6f18a31f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f7ac2b3a6f18a31f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f7ac2b3a6f18a31f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f7ac2b3a6f18a31f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f7ac2b3a6f18a31f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f7ac2b3a6f18a31f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f7ac2b3a6f18a31f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f7ac2b3a6f18a31f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f7ac2b3a6f18a31f)]
    fn rust_f7ac2b3a6f18a31f(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f7ac2b3a6f18a31f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f7ac2b3a6f18a31f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F7AC2B3A6F18A31F,
        GROUP_NAME,
        "count_rust_https_github_com_tarball_f7ac2b3a6f18a31f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f7ac2b3a6f18a31f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f7ac2b3a6f18a31f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f7ac2b3a6f18a31f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f7ac2b3a6f18a31f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f7ac2b3a6f18a31f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f7ac2b3a6f18a31f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f7ac2b3a6f18a31f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f7ac2b3a6f18a31f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f7ac2b3a6f18a31f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f7ac2b3a6f18a31f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f7ac2b3a6f18a31f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f7ac2b3a6f18a31f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f7ac2b3a6f18a31f)]
    fn reference_f7ac2b3a6f18a31f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f7ac2b3a6f18a31f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3043b217210cc16e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3043B217210CC16E,
        GROUP_NAME,
        "count_javascript_https_localhost_127_0_3043b217210cc16e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3043b217210cc16e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3043b217210cc16e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3043b217210cc16e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3043b217210cc16e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3043b217210cc16e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3043b217210cc16e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3043b217210cc16e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3043b217210cc16e)]
    #[bench::space_run(args = (8usize), setup = setup_native_3043b217210cc16e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3043b217210cc16e)]
    #[bench::alternating(args = (10usize), setup = setup_native_3043b217210cc16e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3043b217210cc16e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3043b217210cc16e)]
    fn native_3043b217210cc16e(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3043b217210cc16e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3043b217210cc16e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3043B217210CC16E,
        GROUP_NAME,
        "count_rust_https_localhost_127_0_3043b217210cc16e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3043b217210cc16e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3043b217210cc16e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3043b217210cc16e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3043b217210cc16e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3043b217210cc16e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3043b217210cc16e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3043b217210cc16e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3043b217210cc16e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3043b217210cc16e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3043b217210cc16e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3043b217210cc16e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3043b217210cc16e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3043b217210cc16e)]
    fn rust_3043b217210cc16e(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3043b217210cc16e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3043b217210cc16e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3043B217210CC16E,
        GROUP_NAME,
        "count_rust_https_localhost_127_0_3043b217210cc16e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3043b217210cc16e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3043b217210cc16e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3043b217210cc16e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3043b217210cc16e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3043b217210cc16e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3043b217210cc16e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3043b217210cc16e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3043b217210cc16e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3043b217210cc16e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3043b217210cc16e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3043b217210cc16e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3043b217210cc16e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3043b217210cc16e)]
    fn reference_3043b217210cc16e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3043b217210cc16e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b032e01a0ae20ab9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B032E01A0AE20AB9,
        GROUP_NAME,
        "count_javascript_u_da_f_0_b032e01a0ae20ab9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b032e01a0ae20ab9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b032e01a0ae20ab9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b032e01a0ae20ab9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b032e01a0ae20ab9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b032e01a0ae20ab9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b032e01a0ae20ab9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b032e01a0ae20ab9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b032e01a0ae20ab9)]
    #[bench::space_run(args = (8usize), setup = setup_native_b032e01a0ae20ab9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b032e01a0ae20ab9)]
    #[bench::alternating(args = (10usize), setup = setup_native_b032e01a0ae20ab9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b032e01a0ae20ab9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b032e01a0ae20ab9)]
    fn native_b032e01a0ae20ab9(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b032e01a0ae20ab9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b032e01a0ae20ab9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B032E01A0AE20AB9,
        GROUP_NAME,
        "count_rust_u_da_f_0_b032e01a0ae20ab9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b032e01a0ae20ab9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b032e01a0ae20ab9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b032e01a0ae20ab9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b032e01a0ae20ab9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b032e01a0ae20ab9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b032e01a0ae20ab9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b032e01a0ae20ab9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b032e01a0ae20ab9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b032e01a0ae20ab9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b032e01a0ae20ab9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b032e01a0ae20ab9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b032e01a0ae20ab9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b032e01a0ae20ab9)]
    fn rust_b032e01a0ae20ab9(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b032e01a0ae20ab9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b032e01a0ae20ab9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B032E01A0AE20AB9,
        GROUP_NAME,
        "count_rust_u_da_f_0_b032e01a0ae20ab9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b032e01a0ae20ab9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b032e01a0ae20ab9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b032e01a0ae20ab9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b032e01a0ae20ab9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b032e01a0ae20ab9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b032e01a0ae20ab9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b032e01a0ae20ab9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b032e01a0ae20ab9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b032e01a0ae20ab9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b032e01a0ae20ab9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b032e01a0ae20ab9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b032e01a0ae20ab9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b032e01a0ae20ab9)]
    fn reference_b032e01a0ae20ab9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b032e01a0ae20ab9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c5ac0ec2b2aeba5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C5AC0EC2B2AEBA5C,
        GROUP_NAME,
        "count_javascript_w_w_w_h_c5ac0ec2b2aeba5c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c5ac0ec2b2aeba5c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c5ac0ec2b2aeba5c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c5ac0ec2b2aeba5c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c5ac0ec2b2aeba5c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c5ac0ec2b2aeba5c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c5ac0ec2b2aeba5c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c5ac0ec2b2aeba5c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c5ac0ec2b2aeba5c)]
    #[bench::space_run(args = (8usize), setup = setup_native_c5ac0ec2b2aeba5c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c5ac0ec2b2aeba5c)]
    #[bench::alternating(args = (10usize), setup = setup_native_c5ac0ec2b2aeba5c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c5ac0ec2b2aeba5c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c5ac0ec2b2aeba5c)]
    fn native_c5ac0ec2b2aeba5c(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c5ac0ec2b2aeba5c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c5ac0ec2b2aeba5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C5AC0EC2B2AEBA5C,
        GROUP_NAME,
        "count_rust_w_w_w_h_c5ac0ec2b2aeba5c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c5ac0ec2b2aeba5c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c5ac0ec2b2aeba5c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c5ac0ec2b2aeba5c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c5ac0ec2b2aeba5c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c5ac0ec2b2aeba5c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c5ac0ec2b2aeba5c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c5ac0ec2b2aeba5c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c5ac0ec2b2aeba5c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c5ac0ec2b2aeba5c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c5ac0ec2b2aeba5c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c5ac0ec2b2aeba5c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c5ac0ec2b2aeba5c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c5ac0ec2b2aeba5c)]
    fn rust_c5ac0ec2b2aeba5c(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c5ac0ec2b2aeba5c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c5ac0ec2b2aeba5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C5AC0EC2B2AEBA5C,
        GROUP_NAME,
        "count_rust_w_w_w_h_c5ac0ec2b2aeba5c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c5ac0ec2b2aeba5c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c5ac0ec2b2aeba5c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c5ac0ec2b2aeba5c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c5ac0ec2b2aeba5c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c5ac0ec2b2aeba5c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c5ac0ec2b2aeba5c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c5ac0ec2b2aeba5c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c5ac0ec2b2aeba5c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c5ac0ec2b2aeba5c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c5ac0ec2b2aeba5c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c5ac0ec2b2aeba5c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c5ac0ec2b2aeba5c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c5ac0ec2b2aeba5c)]
    fn reference_c5ac0ec2b2aeba5c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c5ac0ec2b2aeba5c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_673c3ed967e36de9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_673C3ED967E36DE9,
        GROUP_NAME,
        "count_rust_localhost_673c3ed967e36de9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_673c3ed967e36de9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_673c3ed967e36de9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_673c3ed967e36de9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_673c3ed967e36de9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_673c3ed967e36de9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_673c3ed967e36de9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_673c3ed967e36de9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_673c3ed967e36de9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_673c3ed967e36de9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_673c3ed967e36de9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_673c3ed967e36de9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_673c3ed967e36de9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_673c3ed967e36de9)]
    fn rust_673c3ed967e36de9(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_673c3ed967e36de9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_673c3ed967e36de9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_673C3ED967E36DE9,
        GROUP_NAME,
        "count_rust_localhost_673c3ed967e36de9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_673c3ed967e36de9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_673c3ed967e36de9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_673c3ed967e36de9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_673c3ed967e36de9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_673c3ed967e36de9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_673c3ed967e36de9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_673c3ed967e36de9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_673c3ed967e36de9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_673c3ed967e36de9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_673c3ed967e36de9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_673c3ed967e36de9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_673c3ed967e36de9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_673c3ed967e36de9)]
    fn reference_673c3ed967e36de9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_673c3ed967e36de9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_96f0b3acb36de8f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_96F0B3ACB36DE8F6,
        GROUP_NAME,
        "count_javascript_d_d_to_96f0b3acb36de8f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_96f0b3acb36de8f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_96f0b3acb36de8f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_96f0b3acb36de8f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_96f0b3acb36de8f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_96f0b3acb36de8f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_96f0b3acb36de8f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_96f0b3acb36de8f6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_96f0b3acb36de8f6)]
    #[bench::space_run(args = (8usize), setup = setup_native_96f0b3acb36de8f6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_96f0b3acb36de8f6)]
    #[bench::alternating(args = (10usize), setup = setup_native_96f0b3acb36de8f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_96f0b3acb36de8f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_96f0b3acb36de8f6)]
    fn native_96f0b3acb36de8f6(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_96f0b3acb36de8f6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_96f0b3acb36de8f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_96F0B3ACB36DE8F6,
        GROUP_NAME,
        "count_rust_d_d_to_96f0b3acb36de8f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_96f0b3acb36de8f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_96f0b3acb36de8f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_96f0b3acb36de8f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_96f0b3acb36de8f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_96f0b3acb36de8f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_96f0b3acb36de8f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_96f0b3acb36de8f6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_96f0b3acb36de8f6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_96f0b3acb36de8f6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_96f0b3acb36de8f6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_96f0b3acb36de8f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_96f0b3acb36de8f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_96f0b3acb36de8f6)]
    fn rust_96f0b3acb36de8f6(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_96f0b3acb36de8f6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_96f0b3acb36de8f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_96F0B3ACB36DE8F6,
        GROUP_NAME,
        "count_rust_d_d_to_96f0b3acb36de8f6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_96f0b3acb36de8f6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_96f0b3acb36de8f6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_96f0b3acb36de8f6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_96f0b3acb36de8f6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_96f0b3acb36de8f6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_96f0b3acb36de8f6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_96f0b3acb36de8f6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_96f0b3acb36de8f6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_96f0b3acb36de8f6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_96f0b3acb36de8f6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_96f0b3acb36de8f6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_96f0b3acb36de8f6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_96f0b3acb36de8f6)]
    fn reference_96f0b3acb36de8f6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_96f0b3acb36de8f6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cb3241420d4f4818(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CB3241420D4F4818,
        GROUP_NAME,
        "count_javascript_d_d_d_a_cb3241420d4f4818"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cb3241420d4f4818)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cb3241420d4f4818)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cb3241420d4f4818)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cb3241420d4f4818)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cb3241420d4f4818)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cb3241420d4f4818)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cb3241420d4f4818)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cb3241420d4f4818)]
    #[bench::space_run(args = (8usize), setup = setup_native_cb3241420d4f4818)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cb3241420d4f4818)]
    #[bench::alternating(args = (10usize), setup = setup_native_cb3241420d4f4818)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cb3241420d4f4818)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cb3241420d4f4818)]
    fn native_cb3241420d4f4818(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cb3241420d4f4818"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cb3241420d4f4818(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CB3241420D4F4818,
        GROUP_NAME,
        "count_rust_d_d_d_a_cb3241420d4f4818"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cb3241420d4f4818)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cb3241420d4f4818)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cb3241420d4f4818)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cb3241420d4f4818)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cb3241420d4f4818)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cb3241420d4f4818)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cb3241420d4f4818)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cb3241420d4f4818)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cb3241420d4f4818)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cb3241420d4f4818)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cb3241420d4f4818)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cb3241420d4f4818)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cb3241420d4f4818)]
    fn rust_cb3241420d4f4818(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cb3241420d4f4818"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cb3241420d4f4818(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CB3241420D4F4818,
        GROUP_NAME,
        "count_rust_d_d_d_a_cb3241420d4f4818"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cb3241420d4f4818)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cb3241420d4f4818)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cb3241420d4f4818)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cb3241420d4f4818)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cb3241420d4f4818)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cb3241420d4f4818)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cb3241420d4f4818)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cb3241420d4f4818)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cb3241420d4f4818)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cb3241420d4f4818)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cb3241420d4f4818)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cb3241420d4f4818)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cb3241420d4f4818)]
    fn reference_cb3241420d4f4818(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cb3241420d4f4818"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_452ad734c1ecab38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_452AD734C1ECAB38,
        GROUP_NAME,
        "count_rust_p_lu_u200c_u200d_452ad734c1ecab38"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_452ad734c1ecab38)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_452ad734c1ecab38)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_452ad734c1ecab38)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_452ad734c1ecab38)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_452ad734c1ecab38)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_452ad734c1ecab38)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_452ad734c1ecab38)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_452ad734c1ecab38)]
    #[bench::space_run(args = (8usize), setup = setup_rust_452ad734c1ecab38)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_452ad734c1ecab38)]
    #[bench::alternating(args = (10usize), setup = setup_rust_452ad734c1ecab38)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_452ad734c1ecab38)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_452ad734c1ecab38)]
    fn rust_452ad734c1ecab38(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_452ad734c1ecab38"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_452ad734c1ecab38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_452AD734C1ECAB38,
        GROUP_NAME,
        "count_rust_p_lu_u200c_u200d_452ad734c1ecab38"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_452ad734c1ecab38)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_452ad734c1ecab38)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_452ad734c1ecab38)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_452ad734c1ecab38)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_452ad734c1ecab38)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_452ad734c1ecab38)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_452ad734c1ecab38)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_452ad734c1ecab38)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_452ad734c1ecab38)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_452ad734c1ecab38)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_452ad734c1ecab38)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_452ad734c1ecab38)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_452ad734c1ecab38)]
    fn reference_452ad734c1ecab38(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_452ad734c1ecab38"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c8a82e17987c90a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C8A82E17987C90A8,
        GROUP_NAME,
        "count_javascript_0_1_9_d_c8a82e17987c90a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c8a82e17987c90a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c8a82e17987c90a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c8a82e17987c90a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c8a82e17987c90a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c8a82e17987c90a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c8a82e17987c90a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c8a82e17987c90a8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c8a82e17987c90a8)]
    #[bench::space_run(args = (8usize), setup = setup_native_c8a82e17987c90a8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c8a82e17987c90a8)]
    #[bench::alternating(args = (10usize), setup = setup_native_c8a82e17987c90a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c8a82e17987c90a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c8a82e17987c90a8)]
    fn native_c8a82e17987c90a8(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c8a82e17987c90a8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c8a82e17987c90a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C8A82E17987C90A8,
        GROUP_NAME,
        "count_rust_0_1_9_d_c8a82e17987c90a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c8a82e17987c90a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c8a82e17987c90a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c8a82e17987c90a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c8a82e17987c90a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c8a82e17987c90a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c8a82e17987c90a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c8a82e17987c90a8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c8a82e17987c90a8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c8a82e17987c90a8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c8a82e17987c90a8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c8a82e17987c90a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c8a82e17987c90a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c8a82e17987c90a8)]
    fn rust_c8a82e17987c90a8(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c8a82e17987c90a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c8a82e17987c90a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C8A82E17987C90A8,
        GROUP_NAME,
        "count_rust_0_1_9_d_c8a82e17987c90a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c8a82e17987c90a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c8a82e17987c90a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c8a82e17987c90a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c8a82e17987c90a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c8a82e17987c90a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c8a82e17987c90a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c8a82e17987c90a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c8a82e17987c90a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c8a82e17987c90a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c8a82e17987c90a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c8a82e17987c90a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c8a82e17987c90a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c8a82e17987c90a8)]
    fn reference_c8a82e17987c90a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c8a82e17987c90a8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_da4299124b749086(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DA4299124B749086,
        GROUP_NAME,
        "count_javascript_0_1_4_1_da4299124b749086"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_da4299124b749086)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_da4299124b749086)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_da4299124b749086)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_da4299124b749086)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_da4299124b749086)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_da4299124b749086)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_da4299124b749086)]
    #[bench::zero_run(args = (7usize), setup = setup_native_da4299124b749086)]
    #[bench::space_run(args = (8usize), setup = setup_native_da4299124b749086)]
    #[bench::newline_run(args = (9usize), setup = setup_native_da4299124b749086)]
    #[bench::alternating(args = (10usize), setup = setup_native_da4299124b749086)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_da4299124b749086)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_da4299124b749086)]
    fn native_da4299124b749086(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_da4299124b749086"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_da4299124b749086(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DA4299124B749086,
        GROUP_NAME,
        "count_rust_0_1_4_1_da4299124b749086"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_da4299124b749086)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_da4299124b749086)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_da4299124b749086)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_da4299124b749086)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_da4299124b749086)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_da4299124b749086)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_da4299124b749086)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_da4299124b749086)]
    #[bench::space_run(args = (8usize), setup = setup_rust_da4299124b749086)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_da4299124b749086)]
    #[bench::alternating(args = (10usize), setup = setup_rust_da4299124b749086)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_da4299124b749086)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_da4299124b749086)]
    fn rust_da4299124b749086(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_da4299124b749086"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_da4299124b749086(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DA4299124B749086,
        GROUP_NAME,
        "count_rust_0_1_4_1_da4299124b749086"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_da4299124b749086)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_da4299124b749086)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_da4299124b749086)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_da4299124b749086)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_da4299124b749086)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_da4299124b749086)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_da4299124b749086)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_da4299124b749086)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_da4299124b749086)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_da4299124b749086)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_da4299124b749086)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_da4299124b749086)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_da4299124b749086)]
    fn reference_da4299124b749086(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_da4299124b749086"
        );
        std::hint::black_box(result)
    }
    fn setup_native_558adc69609978db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_558ADC69609978DB,
        GROUP_NAME,
        "count_javascript_0_0_0_7_558adc69609978db"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_558adc69609978db)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_558adc69609978db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_558adc69609978db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_558adc69609978db)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_558adc69609978db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_558adc69609978db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_558adc69609978db)]
    #[bench::zero_run(args = (7usize), setup = setup_native_558adc69609978db)]
    #[bench::space_run(args = (8usize), setup = setup_native_558adc69609978db)]
    #[bench::newline_run(args = (9usize), setup = setup_native_558adc69609978db)]
    #[bench::alternating(args = (10usize), setup = setup_native_558adc69609978db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_558adc69609978db)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_558adc69609978db)]
    fn native_558adc69609978db(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_558adc69609978db"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_558adc69609978db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_558ADC69609978DB,
        GROUP_NAME,
        "count_rust_0_0_0_7_558adc69609978db"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_558adc69609978db)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_558adc69609978db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_558adc69609978db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_558adc69609978db)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_558adc69609978db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_558adc69609978db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_558adc69609978db)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_558adc69609978db)]
    #[bench::space_run(args = (8usize), setup = setup_rust_558adc69609978db)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_558adc69609978db)]
    #[bench::alternating(args = (10usize), setup = setup_rust_558adc69609978db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_558adc69609978db)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_558adc69609978db)]
    fn rust_558adc69609978db(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_558adc69609978db"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_558adc69609978db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_558ADC69609978DB,
        GROUP_NAME,
        "count_rust_0_0_0_7_558adc69609978db"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_558adc69609978db)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_558adc69609978db)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_558adc69609978db)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_558adc69609978db)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_558adc69609978db)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_558adc69609978db)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_558adc69609978db)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_558adc69609978db)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_558adc69609978db)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_558adc69609978db)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_558adc69609978db)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_558adc69609978db)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_558adc69609978db)]
    fn reference_558adc69609978db(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_558adc69609978db"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a7058f0dca314805(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A7058F0DCA314805,
        GROUP_NAME,
        "count_javascript_nwjs_node_webkit_d_a7058f0dca314805"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a7058f0dca314805)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a7058f0dca314805)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a7058f0dca314805)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a7058f0dca314805)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a7058f0dca314805)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a7058f0dca314805)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a7058f0dca314805)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a7058f0dca314805)]
    #[bench::space_run(args = (8usize), setup = setup_native_a7058f0dca314805)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a7058f0dca314805)]
    #[bench::alternating(args = (10usize), setup = setup_native_a7058f0dca314805)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a7058f0dca314805)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a7058f0dca314805)]
    fn native_a7058f0dca314805(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a7058f0dca314805"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a7058f0dca314805(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A7058F0DCA314805,
        GROUP_NAME,
        "count_rust_nwjs_node_webkit_d_a7058f0dca314805"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a7058f0dca314805)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a7058f0dca314805)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a7058f0dca314805)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a7058f0dca314805)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a7058f0dca314805)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a7058f0dca314805)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a7058f0dca314805)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a7058f0dca314805)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a7058f0dca314805)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a7058f0dca314805)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a7058f0dca314805)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a7058f0dca314805)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a7058f0dca314805)]
    fn rust_a7058f0dca314805(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a7058f0dca314805"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a7058f0dca314805(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A7058F0DCA314805,
        GROUP_NAME,
        "count_rust_nwjs_node_webkit_d_a7058f0dca314805"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a7058f0dca314805)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a7058f0dca314805)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a7058f0dca314805)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a7058f0dca314805)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a7058f0dca314805)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a7058f0dca314805)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a7058f0dca314805)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a7058f0dca314805)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a7058f0dca314805)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a7058f0dca314805)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a7058f0dca314805)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a7058f0dca314805)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a7058f0dca314805)]
    fn reference_a7058f0dca314805(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a7058f0dca314805"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dca5c14f110b42de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DCA5C14F110B42DE,
        GROUP_NAME,
        "count_javascript_con_prn_aux_nul_dca5c14f110b42de"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dca5c14f110b42de)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dca5c14f110b42de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dca5c14f110b42de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dca5c14f110b42de)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dca5c14f110b42de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dca5c14f110b42de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dca5c14f110b42de)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dca5c14f110b42de)]
    #[bench::space_run(args = (8usize), setup = setup_native_dca5c14f110b42de)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dca5c14f110b42de)]
    #[bench::alternating(args = (10usize), setup = setup_native_dca5c14f110b42de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dca5c14f110b42de)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dca5c14f110b42de)]
    fn native_dca5c14f110b42de(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dca5c14f110b42de"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dca5c14f110b42de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DCA5C14F110B42DE,
        GROUP_NAME,
        "count_rust_con_prn_aux_nul_dca5c14f110b42de"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dca5c14f110b42de)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dca5c14f110b42de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dca5c14f110b42de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dca5c14f110b42de)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dca5c14f110b42de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dca5c14f110b42de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dca5c14f110b42de)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dca5c14f110b42de)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dca5c14f110b42de)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dca5c14f110b42de)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dca5c14f110b42de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dca5c14f110b42de)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dca5c14f110b42de)]
    fn rust_dca5c14f110b42de(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dca5c14f110b42de"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dca5c14f110b42de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DCA5C14F110B42DE,
        GROUP_NAME,
        "count_rust_con_prn_aux_nul_dca5c14f110b42de"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dca5c14f110b42de)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dca5c14f110b42de)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dca5c14f110b42de)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dca5c14f110b42de)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dca5c14f110b42de)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dca5c14f110b42de)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dca5c14f110b42de)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dca5c14f110b42de)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dca5c14f110b42de)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dca5c14f110b42de)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dca5c14f110b42de)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dca5c14f110b42de)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dca5c14f110b42de)]
    fn reference_dca5c14f110b42de(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dca5c14f110b42de"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9b8ca954498f574d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9B8CA954498F574D,
        GROUP_NAME,
        "count_javascript_blinenums_b_d_9b8ca954498f574d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9b8ca954498f574d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9b8ca954498f574d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9b8ca954498f574d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9b8ca954498f574d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9b8ca954498f574d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9b8ca954498f574d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9b8ca954498f574d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9b8ca954498f574d)]
    #[bench::space_run(args = (8usize), setup = setup_native_9b8ca954498f574d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9b8ca954498f574d)]
    #[bench::alternating(args = (10usize), setup = setup_native_9b8ca954498f574d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9b8ca954498f574d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9b8ca954498f574d)]
    fn native_9b8ca954498f574d(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9b8ca954498f574d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9b8ca954498f574d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9B8CA954498F574D,
        GROUP_NAME,
        "count_rust_blinenums_b_d_9b8ca954498f574d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9b8ca954498f574d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9b8ca954498f574d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9b8ca954498f574d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9b8ca954498f574d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9b8ca954498f574d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9b8ca954498f574d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9b8ca954498f574d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9b8ca954498f574d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9b8ca954498f574d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9b8ca954498f574d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9b8ca954498f574d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9b8ca954498f574d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9b8ca954498f574d)]
    fn rust_9b8ca954498f574d(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9b8ca954498f574d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9b8ca954498f574d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9B8CA954498F574D,
        GROUP_NAME,
        "count_rust_blinenums_b_d_9b8ca954498f574d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9b8ca954498f574d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9b8ca954498f574d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9b8ca954498f574d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9b8ca954498f574d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9b8ca954498f574d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9b8ca954498f574d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9b8ca954498f574d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9b8ca954498f574d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9b8ca954498f574d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9b8ca954498f574d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9b8ca954498f574d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9b8ca954498f574d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9b8ca954498f574d)]
    fn reference_9b8ca954498f574d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9b8ca954498f574d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8fb79c259b81fc90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8FB79C259B81FC90,
        GROUP_NAME,
        "count_javascript_bnew_s_url_s_8fb79c259b81fc90"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8fb79c259b81fc90)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8fb79c259b81fc90)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8fb79c259b81fc90)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8fb79c259b81fc90)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8fb79c259b81fc90)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8fb79c259b81fc90)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8fb79c259b81fc90)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8fb79c259b81fc90)]
    #[bench::space_run(args = (8usize), setup = setup_native_8fb79c259b81fc90)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8fb79c259b81fc90)]
    #[bench::alternating(args = (10usize), setup = setup_native_8fb79c259b81fc90)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8fb79c259b81fc90)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8fb79c259b81fc90)]
    fn native_8fb79c259b81fc90(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8fb79c259b81fc90"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8fb79c259b81fc90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8FB79C259B81FC90,
        GROUP_NAME,
        "count_rust_bnew_s_url_s_8fb79c259b81fc90"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8fb79c259b81fc90)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8fb79c259b81fc90)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8fb79c259b81fc90)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8fb79c259b81fc90)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8fb79c259b81fc90)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8fb79c259b81fc90)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8fb79c259b81fc90)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8fb79c259b81fc90)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8fb79c259b81fc90)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8fb79c259b81fc90)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8fb79c259b81fc90)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8fb79c259b81fc90)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8fb79c259b81fc90)]
    fn rust_8fb79c259b81fc90(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8fb79c259b81fc90"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8fb79c259b81fc90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8FB79C259B81FC90,
        GROUP_NAME,
        "count_rust_bnew_s_url_s_8fb79c259b81fc90"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8fb79c259b81fc90)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8fb79c259b81fc90)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8fb79c259b81fc90)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8fb79c259b81fc90)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8fb79c259b81fc90)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8fb79c259b81fc90)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8fb79c259b81fc90)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8fb79c259b81fc90)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8fb79c259b81fc90)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8fb79c259b81fc90)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8fb79c259b81fc90)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8fb79c259b81fc90)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8fb79c259b81fc90)]
    fn reference_8fb79c259b81fc90(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8fb79c259b81fc90"
        );
        std::hint::black_box(result)
    }
    fn setup_native_614ac41041f4f15c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_614AC41041F4F15C,
        GROUP_NAME,
        "count_javascript_bnew_s_worker_sharedworker_614ac41041f4f15c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_614ac41041f4f15c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_614ac41041f4f15c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_614ac41041f4f15c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_614ac41041f4f15c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_614ac41041f4f15c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_614ac41041f4f15c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_614ac41041f4f15c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_614ac41041f4f15c)]
    #[bench::space_run(args = (8usize), setup = setup_native_614ac41041f4f15c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_614ac41041f4f15c)]
    #[bench::alternating(args = (10usize), setup = setup_native_614ac41041f4f15c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_614ac41041f4f15c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_614ac41041f4f15c)]
    fn native_614ac41041f4f15c(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_614ac41041f4f15c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_614ac41041f4f15c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_614AC41041F4F15C,
        GROUP_NAME,
        "count_rust_bnew_s_worker_sharedworker_614ac41041f4f15c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_614ac41041f4f15c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_614ac41041f4f15c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_614ac41041f4f15c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_614ac41041f4f15c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_614ac41041f4f15c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_614ac41041f4f15c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_614ac41041f4f15c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_614ac41041f4f15c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_614ac41041f4f15c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_614ac41041f4f15c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_614ac41041f4f15c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_614ac41041f4f15c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_614ac41041f4f15c)]
    fn rust_614ac41041f4f15c(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_614ac41041f4f15c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_614ac41041f4f15c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_614AC41041F4F15C,
        GROUP_NAME,
        "count_rust_bnew_s_worker_sharedworker_614ac41041f4f15c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_614ac41041f4f15c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_614ac41041f4f15c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_614ac41041f4f15c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_614ac41041f4f15c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_614ac41041f4f15c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_614ac41041f4f15c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_614ac41041f4f15c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_614ac41041f4f15c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_614ac41041f4f15c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_614ac41041f4f15c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_614ac41041f4f15c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_614ac41041f4f15c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_614ac41041f4f15c)]
    fn reference_614ac41041f4f15c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_614ac41041f4f15c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e0437e0626226b9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E0437E0626226B9F,
        GROUP_NAME,
        "count_javascript_bimport_meta_glob_w_e0437e0626226b9f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e0437e0626226b9f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e0437e0626226b9f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e0437e0626226b9f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e0437e0626226b9f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e0437e0626226b9f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e0437e0626226b9f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e0437e0626226b9f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e0437e0626226b9f)]
    #[bench::space_run(args = (8usize), setup = setup_native_e0437e0626226b9f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e0437e0626226b9f)]
    #[bench::alternating(args = (10usize), setup = setup_native_e0437e0626226b9f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e0437e0626226b9f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e0437e0626226b9f)]
    fn native_e0437e0626226b9f(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e0437e0626226b9f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e0437e0626226b9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E0437E0626226B9F,
        GROUP_NAME,
        "count_rust_bimport_meta_glob_w_e0437e0626226b9f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e0437e0626226b9f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e0437e0626226b9f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e0437e0626226b9f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e0437e0626226b9f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e0437e0626226b9f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e0437e0626226b9f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e0437e0626226b9f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e0437e0626226b9f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e0437e0626226b9f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e0437e0626226b9f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e0437e0626226b9f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e0437e0626226b9f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e0437e0626226b9f)]
    fn rust_e0437e0626226b9f(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e0437e0626226b9f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0437e0626226b9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0437E0626226B9F,
        GROUP_NAME,
        "count_rust_bimport_meta_glob_w_e0437e0626226b9f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0437e0626226b9f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0437e0626226b9f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0437e0626226b9f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0437e0626226b9f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0437e0626226b9f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0437e0626226b9f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0437e0626226b9f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0437e0626226b9f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0437e0626226b9f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0437e0626226b9f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0437e0626226b9f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0437e0626226b9f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0437e0626226b9f)]
    fn reference_e0437e0626226b9f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0437e0626226b9f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_db1a559c5295d94c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DB1A559C5295D94C,
        GROUP_NAME,
        "count_javascript_n_r_s_n_db1a559c5295d94c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_db1a559c5295d94c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_db1a559c5295d94c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_db1a559c5295d94c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_db1a559c5295d94c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_db1a559c5295d94c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_db1a559c5295d94c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_db1a559c5295d94c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_db1a559c5295d94c)]
    #[bench::space_run(args = (8usize), setup = setup_native_db1a559c5295d94c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_db1a559c5295d94c)]
    #[bench::alternating(args = (10usize), setup = setup_native_db1a559c5295d94c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_db1a559c5295d94c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_db1a559c5295d94c)]
    fn native_db1a559c5295d94c(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_db1a559c5295d94c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_db1a559c5295d94c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DB1A559C5295D94C,
        GROUP_NAME,
        "count_rust_n_r_s_n_db1a559c5295d94c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_db1a559c5295d94c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_db1a559c5295d94c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_db1a559c5295d94c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_db1a559c5295d94c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_db1a559c5295d94c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_db1a559c5295d94c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_db1a559c5295d94c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_db1a559c5295d94c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_db1a559c5295d94c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_db1a559c5295d94c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_db1a559c5295d94c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_db1a559c5295d94c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_db1a559c5295d94c)]
    fn rust_db1a559c5295d94c(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_db1a559c5295d94c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_db1a559c5295d94c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DB1A559C5295D94C,
        GROUP_NAME,
        "count_rust_n_r_s_n_db1a559c5295d94c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_db1a559c5295d94c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_db1a559c5295d94c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_db1a559c5295d94c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_db1a559c5295d94c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_db1a559c5295d94c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_db1a559c5295d94c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_db1a559c5295d94c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_db1a559c5295d94c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_db1a559c5295d94c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_db1a559c5295d94c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_db1a559c5295d94c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_db1a559c5295d94c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_db1a559c5295d94c)]
    fn reference_db1a559c5295d94c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_db1a559c5295d94c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_700e88878325791f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_700E88878325791F,
        GROUP_NAME,
        "count_javascript_w_w_700e88878325791f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_700e88878325791f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_700e88878325791f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_700e88878325791f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_700e88878325791f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_700e88878325791f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_700e88878325791f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_700e88878325791f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_700e88878325791f)]
    #[bench::space_run(args = (8usize), setup = setup_native_700e88878325791f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_700e88878325791f)]
    #[bench::alternating(args = (10usize), setup = setup_native_700e88878325791f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_700e88878325791f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_700e88878325791f)]
    fn native_700e88878325791f(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_700e88878325791f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_700e88878325791f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_700E88878325791F, GROUP_NAME, "count_rust_w_w_700e88878325791f")]
    #[bench::empty(args = (0usize), setup = setup_rust_700e88878325791f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_700e88878325791f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_700e88878325791f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_700e88878325791f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_700e88878325791f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_700e88878325791f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_700e88878325791f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_700e88878325791f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_700e88878325791f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_700e88878325791f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_700e88878325791f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_700e88878325791f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_700e88878325791f)]
    fn rust_700e88878325791f(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_700e88878325791f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_700e88878325791f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_700E88878325791F,
        GROUP_NAME,
        "count_rust_w_w_700e88878325791f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_700e88878325791f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_700e88878325791f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_700e88878325791f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_700e88878325791f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_700e88878325791f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_700e88878325791f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_700e88878325791f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_700e88878325791f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_700e88878325791f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_700e88878325791f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_700e88878325791f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_700e88878325791f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_700e88878325791f)]
    fn reference_700e88878325791f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_700e88878325791f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b60f7bdd2a9849a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B60F7BDD2A9849A4,
        GROUP_NAME,
        "count_javascript_seed_n_test_suites_b60f7bdd2a9849a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b60f7bdd2a9849a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b60f7bdd2a9849a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b60f7bdd2a9849a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b60f7bdd2a9849a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b60f7bdd2a9849a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b60f7bdd2a9849a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b60f7bdd2a9849a4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b60f7bdd2a9849a4)]
    #[bench::space_run(args = (8usize), setup = setup_native_b60f7bdd2a9849a4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b60f7bdd2a9849a4)]
    #[bench::alternating(args = (10usize), setup = setup_native_b60f7bdd2a9849a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b60f7bdd2a9849a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b60f7bdd2a9849a4)]
    fn native_b60f7bdd2a9849a4(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b60f7bdd2a9849a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b60f7bdd2a9849a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B60F7BDD2A9849A4,
        GROUP_NAME,
        "count_rust_seed_n_test_suites_b60f7bdd2a9849a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b60f7bdd2a9849a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b60f7bdd2a9849a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b60f7bdd2a9849a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b60f7bdd2a9849a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b60f7bdd2a9849a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b60f7bdd2a9849a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b60f7bdd2a9849a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b60f7bdd2a9849a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b60f7bdd2a9849a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b60f7bdd2a9849a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b60f7bdd2a9849a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b60f7bdd2a9849a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b60f7bdd2a9849a4)]
    fn rust_b60f7bdd2a9849a4(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b60f7bdd2a9849a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b60f7bdd2a9849a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B60F7BDD2A9849A4,
        GROUP_NAME,
        "count_rust_seed_n_test_suites_b60f7bdd2a9849a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b60f7bdd2a9849a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b60f7bdd2a9849a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b60f7bdd2a9849a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b60f7bdd2a9849a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b60f7bdd2a9849a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b60f7bdd2a9849a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b60f7bdd2a9849a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b60f7bdd2a9849a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b60f7bdd2a9849a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b60f7bdd2a9849a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b60f7bdd2a9849a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b60f7bdd2a9849a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b60f7bdd2a9849a4)]
    fn reference_b60f7bdd2a9849a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b60f7bdd2a9849a4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b83baadcc0eaf55f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B83BAADCC0EAF55F,
        GROUP_NAME,
        "count_javascript_d_d_b83baadcc0eaf55f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b83baadcc0eaf55f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b83baadcc0eaf55f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b83baadcc0eaf55f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b83baadcc0eaf55f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b83baadcc0eaf55f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b83baadcc0eaf55f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b83baadcc0eaf55f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b83baadcc0eaf55f)]
    #[bench::space_run(args = (8usize), setup = setup_native_b83baadcc0eaf55f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b83baadcc0eaf55f)]
    #[bench::alternating(args = (10usize), setup = setup_native_b83baadcc0eaf55f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b83baadcc0eaf55f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b83baadcc0eaf55f)]
    fn native_b83baadcc0eaf55f(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b83baadcc0eaf55f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b83baadcc0eaf55f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B83BAADCC0EAF55F, GROUP_NAME, "count_rust_d_d_b83baadcc0eaf55f")]
    #[bench::empty(args = (0usize), setup = setup_rust_b83baadcc0eaf55f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b83baadcc0eaf55f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b83baadcc0eaf55f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b83baadcc0eaf55f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b83baadcc0eaf55f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b83baadcc0eaf55f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b83baadcc0eaf55f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b83baadcc0eaf55f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b83baadcc0eaf55f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b83baadcc0eaf55f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b83baadcc0eaf55f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b83baadcc0eaf55f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b83baadcc0eaf55f)]
    fn rust_b83baadcc0eaf55f(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b83baadcc0eaf55f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b83baadcc0eaf55f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B83BAADCC0EAF55F,
        GROUP_NAME,
        "count_rust_d_d_b83baadcc0eaf55f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b83baadcc0eaf55f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b83baadcc0eaf55f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b83baadcc0eaf55f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b83baadcc0eaf55f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b83baadcc0eaf55f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b83baadcc0eaf55f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b83baadcc0eaf55f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b83baadcc0eaf55f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b83baadcc0eaf55f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b83baadcc0eaf55f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b83baadcc0eaf55f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b83baadcc0eaf55f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b83baadcc0eaf55f)]
    fn reference_b83baadcc0eaf55f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b83baadcc0eaf55f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_be2e00b78c2befd2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BE2E00B78C2BEFD2,
        GROUP_NAME,
        "count_javascript_d_d_e_d_be2e00b78c2befd2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_be2e00b78c2befd2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_be2e00b78c2befd2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_be2e00b78c2befd2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_be2e00b78c2befd2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_be2e00b78c2befd2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_be2e00b78c2befd2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_be2e00b78c2befd2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_be2e00b78c2befd2)]
    #[bench::space_run(args = (8usize), setup = setup_native_be2e00b78c2befd2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_be2e00b78c2befd2)]
    #[bench::alternating(args = (10usize), setup = setup_native_be2e00b78c2befd2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_be2e00b78c2befd2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_be2e00b78c2befd2)]
    fn native_be2e00b78c2befd2(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_be2e00b78c2befd2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_be2e00b78c2befd2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BE2E00B78C2BEFD2,
        GROUP_NAME,
        "count_rust_d_d_e_d_be2e00b78c2befd2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_be2e00b78c2befd2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_be2e00b78c2befd2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_be2e00b78c2befd2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_be2e00b78c2befd2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_be2e00b78c2befd2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_be2e00b78c2befd2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_be2e00b78c2befd2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_be2e00b78c2befd2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_be2e00b78c2befd2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_be2e00b78c2befd2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_be2e00b78c2befd2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_be2e00b78c2befd2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_be2e00b78c2befd2)]
    fn rust_be2e00b78c2befd2(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_be2e00b78c2befd2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be2e00b78c2befd2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE2E00B78C2BEFD2,
        GROUP_NAME,
        "count_rust_d_d_e_d_be2e00b78c2befd2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be2e00b78c2befd2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be2e00b78c2befd2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be2e00b78c2befd2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be2e00b78c2befd2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be2e00b78c2befd2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be2e00b78c2befd2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be2e00b78c2befd2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be2e00b78c2befd2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be2e00b78c2befd2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be2e00b78c2befd2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be2e00b78c2befd2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be2e00b78c2befd2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be2e00b78c2befd2)]
    fn reference_be2e00b78c2befd2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be2e00b78c2befd2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_840e59458caa0ebe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_840E59458CAA0EBE,
        GROUP_NAME,
        "count_javascript_d_840e59458caa0ebe"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_840e59458caa0ebe)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_840e59458caa0ebe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_840e59458caa0ebe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_840e59458caa0ebe)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_840e59458caa0ebe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_840e59458caa0ebe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_840e59458caa0ebe)]
    #[bench::zero_run(args = (7usize), setup = setup_native_840e59458caa0ebe)]
    #[bench::space_run(args = (8usize), setup = setup_native_840e59458caa0ebe)]
    #[bench::newline_run(args = (9usize), setup = setup_native_840e59458caa0ebe)]
    #[bench::alternating(args = (10usize), setup = setup_native_840e59458caa0ebe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_840e59458caa0ebe)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_840e59458caa0ebe)]
    fn native_840e59458caa0ebe(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_840e59458caa0ebe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_840e59458caa0ebe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_840E59458CAA0EBE, GROUP_NAME, "count_rust_d_840e59458caa0ebe")]
    #[bench::empty(args = (0usize), setup = setup_rust_840e59458caa0ebe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_840e59458caa0ebe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_840e59458caa0ebe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_840e59458caa0ebe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_840e59458caa0ebe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_840e59458caa0ebe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_840e59458caa0ebe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_840e59458caa0ebe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_840e59458caa0ebe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_840e59458caa0ebe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_840e59458caa0ebe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_840e59458caa0ebe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_840e59458caa0ebe)]
    fn rust_840e59458caa0ebe(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_840e59458caa0ebe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_840e59458caa0ebe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_840E59458CAA0EBE,
        GROUP_NAME,
        "count_rust_d_840e59458caa0ebe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_840e59458caa0ebe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_840e59458caa0ebe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_840e59458caa0ebe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_840e59458caa0ebe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_840e59458caa0ebe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_840e59458caa0ebe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_840e59458caa0ebe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_840e59458caa0ebe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_840e59458caa0ebe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_840e59458caa0ebe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_840e59458caa0ebe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_840e59458caa0ebe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_840e59458caa0ebe)]
    fn reference_840e59458caa0ebe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_840e59458caa0ebe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2bf03b56cd113f64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2BF03B56CD113F64,
        GROUP_NAME,
        "count_rust_pattern_2bf03b56cd113f64"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2bf03b56cd113f64)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2bf03b56cd113f64)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2bf03b56cd113f64)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2bf03b56cd113f64)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2bf03b56cd113f64)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2bf03b56cd113f64)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2bf03b56cd113f64)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2bf03b56cd113f64)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2bf03b56cd113f64)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2bf03b56cd113f64)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2bf03b56cd113f64)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2bf03b56cd113f64)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2bf03b56cd113f64)]
    fn rust_2bf03b56cd113f64(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2bf03b56cd113f64"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2bf03b56cd113f64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2BF03B56CD113F64,
        GROUP_NAME,
        "count_rust_pattern_2bf03b56cd113f64"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2bf03b56cd113f64)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2bf03b56cd113f64)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2bf03b56cd113f64)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2bf03b56cd113f64)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2bf03b56cd113f64)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2bf03b56cd113f64)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2bf03b56cd113f64)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2bf03b56cd113f64)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2bf03b56cd113f64)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2bf03b56cd113f64)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2bf03b56cd113f64)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2bf03b56cd113f64)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2bf03b56cd113f64)]
    fn reference_2bf03b56cd113f64(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2bf03b56cd113f64"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bbf53532353e9e00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BBF53532353E9E00,
        GROUP_NAME,
        "count_rust_pattern_bbf53532353e9e00"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bbf53532353e9e00)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bbf53532353e9e00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bbf53532353e9e00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bbf53532353e9e00)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bbf53532353e9e00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bbf53532353e9e00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bbf53532353e9e00)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bbf53532353e9e00)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bbf53532353e9e00)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bbf53532353e9e00)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bbf53532353e9e00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bbf53532353e9e00)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bbf53532353e9e00)]
    fn rust_bbf53532353e9e00(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bbf53532353e9e00"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bbf53532353e9e00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BBF53532353E9E00,
        GROUP_NAME,
        "count_rust_pattern_bbf53532353e9e00"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bbf53532353e9e00)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bbf53532353e9e00)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bbf53532353e9e00)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bbf53532353e9e00)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bbf53532353e9e00)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bbf53532353e9e00)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bbf53532353e9e00)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bbf53532353e9e00)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bbf53532353e9e00)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bbf53532353e9e00)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bbf53532353e9e00)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bbf53532353e9e00)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bbf53532353e9e00)]
    fn reference_bbf53532353e9e00(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bbf53532353e9e00"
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
                criterion::BenchmarkId::new(RUST_47F5A5BDABCB69D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_47f5a5bdabcb69d4(regime);
                    bencher.iter(|| rust_47f5a5bdabcb69d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_47F5A5BDABCB69D4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_47f5a5bdabcb69d4(regime);
                    bencher.iter(|| reference_47f5a5bdabcb69d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E7ABC2B0397DBFF5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e7abc2b0397dbff5(regime);
                    bencher.iter(|| native_e7abc2b0397dbff5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E7ABC2B0397DBFF5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e7abc2b0397dbff5(regime);
                    bencher.iter(|| rust_e7abc2b0397dbff5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E7ABC2B0397DBFF5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e7abc2b0397dbff5(regime);
                    bencher.iter(|| reference_e7abc2b0397dbff5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EC2E1824F84838A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ec2e1824f84838a4(regime);
                    bencher.iter(|| native_ec2e1824f84838a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC2E1824F84838A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec2e1824f84838a4(regime);
                    bencher.iter(|| rust_ec2e1824f84838a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC2E1824F84838A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec2e1824f84838a4(regime);
                    bencher.iter(|| reference_ec2e1824f84838a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_660CFEF733DB0391.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_660cfef733db0391(regime);
                    bencher.iter(|| native_660cfef733db0391(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_660CFEF733DB0391.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_660cfef733db0391(regime);
                    bencher.iter(|| rust_660cfef733db0391(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_660CFEF733DB0391.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_660cfef733db0391(regime);
                    bencher.iter(|| reference_660cfef733db0391(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F621C9BA0137FFFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f621c9ba0137fffa(regime);
                    bencher.iter(|| native_f621c9ba0137fffa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F621C9BA0137FFFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f621c9ba0137fffa(regime);
                    bencher.iter(|| rust_f621c9ba0137fffa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F621C9BA0137FFFA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f621c9ba0137fffa(regime);
                    bencher.iter(|| reference_f621c9ba0137fffa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4A2EC0CDD1F4D6F5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4a2ec0cdd1f4d6f5(regime);
                    bencher.iter(|| native_4a2ec0cdd1f4d6f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4A2EC0CDD1F4D6F5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4a2ec0cdd1f4d6f5(regime);
                    bencher.iter(|| rust_4a2ec0cdd1f4d6f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4A2EC0CDD1F4D6F5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4a2ec0cdd1f4d6f5(regime);
                    bencher.iter(|| reference_4a2ec0cdd1f4d6f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3FF56A79F80C1361.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3ff56a79f80c1361(regime);
                    bencher.iter(|| native_3ff56a79f80c1361(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3FF56A79F80C1361.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3ff56a79f80c1361(regime);
                    bencher.iter(|| rust_3ff56a79f80c1361(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3FF56A79F80C1361.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3ff56a79f80c1361(regime);
                    bencher.iter(|| reference_3ff56a79f80c1361(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F7AC2B3A6F18A31F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f7ac2b3a6f18a31f(regime);
                    bencher.iter(|| native_f7ac2b3a6f18a31f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F7AC2B3A6F18A31F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f7ac2b3a6f18a31f(regime);
                    bencher.iter(|| rust_f7ac2b3a6f18a31f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F7AC2B3A6F18A31F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f7ac2b3a6f18a31f(regime);
                    bencher.iter(|| reference_f7ac2b3a6f18a31f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3043B217210CC16E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3043b217210cc16e(regime);
                    bencher.iter(|| native_3043b217210cc16e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3043B217210CC16E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3043b217210cc16e(regime);
                    bencher.iter(|| rust_3043b217210cc16e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3043B217210CC16E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3043b217210cc16e(regime);
                    bencher.iter(|| reference_3043b217210cc16e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B032E01A0AE20AB9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b032e01a0ae20ab9(regime);
                    bencher.iter(|| native_b032e01a0ae20ab9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B032E01A0AE20AB9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b032e01a0ae20ab9(regime);
                    bencher.iter(|| rust_b032e01a0ae20ab9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B032E01A0AE20AB9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b032e01a0ae20ab9(regime);
                    bencher.iter(|| reference_b032e01a0ae20ab9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C5AC0EC2B2AEBA5C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c5ac0ec2b2aeba5c(regime);
                    bencher.iter(|| native_c5ac0ec2b2aeba5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C5AC0EC2B2AEBA5C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c5ac0ec2b2aeba5c(regime);
                    bencher.iter(|| rust_c5ac0ec2b2aeba5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C5AC0EC2B2AEBA5C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c5ac0ec2b2aeba5c(regime);
                    bencher.iter(|| reference_c5ac0ec2b2aeba5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_673C3ED967E36DE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_673c3ed967e36de9(regime);
                    bencher.iter(|| rust_673c3ed967e36de9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_673C3ED967E36DE9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_673c3ed967e36de9(regime);
                    bencher.iter(|| reference_673c3ed967e36de9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_96F0B3ACB36DE8F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_96f0b3acb36de8f6(regime);
                    bencher.iter(|| native_96f0b3acb36de8f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_96F0B3ACB36DE8F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_96f0b3acb36de8f6(regime);
                    bencher.iter(|| rust_96f0b3acb36de8f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_96F0B3ACB36DE8F6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_96f0b3acb36de8f6(regime);
                    bencher.iter(|| reference_96f0b3acb36de8f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CB3241420D4F4818.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cb3241420d4f4818(regime);
                    bencher.iter(|| native_cb3241420d4f4818(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CB3241420D4F4818.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cb3241420d4f4818(regime);
                    bencher.iter(|| rust_cb3241420d4f4818(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CB3241420D4F4818.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cb3241420d4f4818(regime);
                    bencher.iter(|| reference_cb3241420d4f4818(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_452AD734C1ECAB38.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_452ad734c1ecab38(regime);
                    bencher.iter(|| rust_452ad734c1ecab38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_452AD734C1ECAB38.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_452ad734c1ecab38(regime);
                    bencher.iter(|| reference_452ad734c1ecab38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C8A82E17987C90A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c8a82e17987c90a8(regime);
                    bencher.iter(|| native_c8a82e17987c90a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C8A82E17987C90A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c8a82e17987c90a8(regime);
                    bencher.iter(|| rust_c8a82e17987c90a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C8A82E17987C90A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c8a82e17987c90a8(regime);
                    bencher.iter(|| reference_c8a82e17987c90a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DA4299124B749086.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_da4299124b749086(regime);
                    bencher.iter(|| native_da4299124b749086(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DA4299124B749086.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_da4299124b749086(regime);
                    bencher.iter(|| rust_da4299124b749086(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DA4299124B749086.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_da4299124b749086(regime);
                    bencher.iter(|| reference_da4299124b749086(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_558ADC69609978DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_558adc69609978db(regime);
                    bencher.iter(|| native_558adc69609978db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_558ADC69609978DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_558adc69609978db(regime);
                    bencher.iter(|| rust_558adc69609978db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_558ADC69609978DB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_558adc69609978db(regime);
                    bencher.iter(|| reference_558adc69609978db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A7058F0DCA314805.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a7058f0dca314805(regime);
                    bencher.iter(|| native_a7058f0dca314805(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A7058F0DCA314805.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a7058f0dca314805(regime);
                    bencher.iter(|| rust_a7058f0dca314805(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A7058F0DCA314805.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a7058f0dca314805(regime);
                    bencher.iter(|| reference_a7058f0dca314805(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DCA5C14F110B42DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dca5c14f110b42de(regime);
                    bencher.iter(|| native_dca5c14f110b42de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DCA5C14F110B42DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dca5c14f110b42de(regime);
                    bencher.iter(|| rust_dca5c14f110b42de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DCA5C14F110B42DE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dca5c14f110b42de(regime);
                    bencher.iter(|| reference_dca5c14f110b42de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9B8CA954498F574D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9b8ca954498f574d(regime);
                    bencher.iter(|| native_9b8ca954498f574d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9B8CA954498F574D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9b8ca954498f574d(regime);
                    bencher.iter(|| rust_9b8ca954498f574d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9B8CA954498F574D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9b8ca954498f574d(regime);
                    bencher.iter(|| reference_9b8ca954498f574d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8FB79C259B81FC90.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8fb79c259b81fc90(regime);
                    bencher.iter(|| native_8fb79c259b81fc90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8FB79C259B81FC90.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8fb79c259b81fc90(regime);
                    bencher.iter(|| rust_8fb79c259b81fc90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8FB79C259B81FC90.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8fb79c259b81fc90(regime);
                    bencher.iter(|| reference_8fb79c259b81fc90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_614AC41041F4F15C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_614ac41041f4f15c(regime);
                    bencher.iter(|| native_614ac41041f4f15c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_614AC41041F4F15C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_614ac41041f4f15c(regime);
                    bencher.iter(|| rust_614ac41041f4f15c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_614AC41041F4F15C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_614ac41041f4f15c(regime);
                    bencher.iter(|| reference_614ac41041f4f15c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E0437E0626226B9F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e0437e0626226b9f(regime);
                    bencher.iter(|| native_e0437e0626226b9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E0437E0626226B9F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e0437e0626226b9f(regime);
                    bencher.iter(|| rust_e0437e0626226b9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0437E0626226B9F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0437e0626226b9f(regime);
                    bencher.iter(|| reference_e0437e0626226b9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DB1A559C5295D94C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_db1a559c5295d94c(regime);
                    bencher.iter(|| native_db1a559c5295d94c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DB1A559C5295D94C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_db1a559c5295d94c(regime);
                    bencher.iter(|| rust_db1a559c5295d94c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DB1A559C5295D94C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_db1a559c5295d94c(regime);
                    bencher.iter(|| reference_db1a559c5295d94c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_700E88878325791F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_700e88878325791f(regime);
                    bencher.iter(|| native_700e88878325791f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_700E88878325791F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_700e88878325791f(regime);
                    bencher.iter(|| rust_700e88878325791f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_700E88878325791F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_700e88878325791f(regime);
                    bencher.iter(|| reference_700e88878325791f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B60F7BDD2A9849A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b60f7bdd2a9849a4(regime);
                    bencher.iter(|| native_b60f7bdd2a9849a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B60F7BDD2A9849A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b60f7bdd2a9849a4(regime);
                    bencher.iter(|| rust_b60f7bdd2a9849a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B60F7BDD2A9849A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b60f7bdd2a9849a4(regime);
                    bencher.iter(|| reference_b60f7bdd2a9849a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B83BAADCC0EAF55F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b83baadcc0eaf55f(regime);
                    bencher.iter(|| native_b83baadcc0eaf55f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B83BAADCC0EAF55F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b83baadcc0eaf55f(regime);
                    bencher.iter(|| rust_b83baadcc0eaf55f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B83BAADCC0EAF55F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b83baadcc0eaf55f(regime);
                    bencher.iter(|| reference_b83baadcc0eaf55f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BE2E00B78C2BEFD2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_be2e00b78c2befd2(regime);
                    bencher.iter(|| native_be2e00b78c2befd2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BE2E00B78C2BEFD2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_be2e00b78c2befd2(regime);
                    bencher.iter(|| rust_be2e00b78c2befd2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE2E00B78C2BEFD2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be2e00b78c2befd2(regime);
                    bencher.iter(|| reference_be2e00b78c2befd2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_840E59458CAA0EBE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_840e59458caa0ebe(regime);
                    bencher.iter(|| native_840e59458caa0ebe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_840E59458CAA0EBE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_840e59458caa0ebe(regime);
                    bencher.iter(|| rust_840e59458caa0ebe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_840E59458CAA0EBE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_840e59458caa0ebe(regime);
                    bencher.iter(|| reference_840e59458caa0ebe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2BF03B56CD113F64.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2bf03b56cd113f64(regime);
                    bencher.iter(|| rust_2bf03b56cd113f64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2BF03B56CD113F64.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2bf03b56cd113f64(regime);
                    bencher.iter(|| reference_2bf03b56cd113f64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BBF53532353E9E00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bbf53532353e9e00(regime);
                    bencher.iter(|| rust_bbf53532353e9e00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BBF53532353E9E00.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bbf53532353e9e00(regime);
                    bencher.iter(|| reference_bbf53532353e9e00(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_47F5A5BDABCB69D4 , REFERENCE_47F5A5BDABCB69D4 , NATIVE_E7ABC2B0397DBFF5 , RUST_E7ABC2B0397DBFF5 , REFERENCE_E7ABC2B0397DBFF5 , NATIVE_EC2E1824F84838A4 , RUST_EC2E1824F84838A4 , REFERENCE_EC2E1824F84838A4 , NATIVE_660CFEF733DB0391 , RUST_660CFEF733DB0391 , REFERENCE_660CFEF733DB0391 , NATIVE_F621C9BA0137FFFA , RUST_F621C9BA0137FFFA , REFERENCE_F621C9BA0137FFFA , NATIVE_4A2EC0CDD1F4D6F5 , RUST_4A2EC0CDD1F4D6F5 , REFERENCE_4A2EC0CDD1F4D6F5 , NATIVE_3FF56A79F80C1361 , RUST_3FF56A79F80C1361 , REFERENCE_3FF56A79F80C1361 , NATIVE_F7AC2B3A6F18A31F , RUST_F7AC2B3A6F18A31F , REFERENCE_F7AC2B3A6F18A31F , NATIVE_3043B217210CC16E , RUST_3043B217210CC16E , REFERENCE_3043B217210CC16E , NATIVE_B032E01A0AE20AB9 , RUST_B032E01A0AE20AB9 , REFERENCE_B032E01A0AE20AB9 , NATIVE_C5AC0EC2B2AEBA5C , RUST_C5AC0EC2B2AEBA5C , REFERENCE_C5AC0EC2B2AEBA5C , RUST_673C3ED967E36DE9 , REFERENCE_673C3ED967E36DE9 , NATIVE_96F0B3ACB36DE8F6 , RUST_96F0B3ACB36DE8F6 , REFERENCE_96F0B3ACB36DE8F6 , NATIVE_CB3241420D4F4818 , RUST_CB3241420D4F4818 , REFERENCE_CB3241420D4F4818 , RUST_452AD734C1ECAB38 , REFERENCE_452AD734C1ECAB38 , NATIVE_C8A82E17987C90A8 , RUST_C8A82E17987C90A8 , REFERENCE_C8A82E17987C90A8 , NATIVE_DA4299124B749086 , RUST_DA4299124B749086 , REFERENCE_DA4299124B749086 , NATIVE_558ADC69609978DB , RUST_558ADC69609978DB , REFERENCE_558ADC69609978DB , NATIVE_A7058F0DCA314805 , RUST_A7058F0DCA314805 , REFERENCE_A7058F0DCA314805 , NATIVE_DCA5C14F110B42DE , RUST_DCA5C14F110B42DE , REFERENCE_DCA5C14F110B42DE , NATIVE_9B8CA954498F574D , RUST_9B8CA954498F574D , REFERENCE_9B8CA954498F574D , NATIVE_8FB79C259B81FC90 , RUST_8FB79C259B81FC90 , REFERENCE_8FB79C259B81FC90 , NATIVE_614AC41041F4F15C , RUST_614AC41041F4F15C , REFERENCE_614AC41041F4F15C , NATIVE_E0437E0626226B9F , RUST_E0437E0626226B9F , REFERENCE_E0437E0626226B9F , NATIVE_DB1A559C5295D94C , RUST_DB1A559C5295D94C , REFERENCE_DB1A559C5295D94C , NATIVE_700E88878325791F , RUST_700E88878325791F , REFERENCE_700E88878325791F , NATIVE_B60F7BDD2A9849A4 , RUST_B60F7BDD2A9849A4 , REFERENCE_B60F7BDD2A9849A4 , NATIVE_B83BAADCC0EAF55F , RUST_B83BAADCC0EAF55F , REFERENCE_B83BAADCC0EAF55F , NATIVE_BE2E00B78C2BEFD2 , RUST_BE2E00B78C2BEFD2 , REFERENCE_BE2E00B78C2BEFD2 , NATIVE_840E59458CAA0EBE , RUST_840E59458CAA0EBE , REFERENCE_840E59458CAA0EBE , RUST_2BF03B56CD113F64 , REFERENCE_2BF03B56CD113F64 , RUST_BBF53532353E9E00 , REFERENCE_BBF53532353E9E00] , } , } ,);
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
