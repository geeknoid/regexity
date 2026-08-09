//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_nested_repeat_unicode_anchored_003";
regexity::regex!(Native0, "^(?:-\\w+-)?keyframes$", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^(?:-\\w+-)?keyframes$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^(?:url\\s*\\(\\s*)?['\"]?(?:[#/]|(?:https?:)?\\/\\/)",
    dialect = JavaScript
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^(?:url\\s*\\(\\s*)?['\"]?(?:[#/]|(?:https?:)?\\/\\/)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^(?:module\\s*\\.\\s*)?exports(?:\\s*\\.|\\s*\\[|$)",
    dialect = JavaScript
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^(?:module\\s*\\.\\s*)?exports(?:\\s*\\.|\\s*\\[|$)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^(?:@[a-z\\d\\-*~][a-z\\d\\-*._~]*\\/)?[a-z\\d\\-~][a-z\\d\\-._~]*$",
    dialect = JavaScript
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "^(?:@[a-z\\d\\-*~][a-z\\d\\-*._~]*\\/)?[a-z\\d\\-~][a-z\\d\\-._~]*$",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^[-+]?(?:\\d+(?:\\.\\d+)?|\\.\\d+)(?:%|[a-z]+)?$",
    dialect = JavaScript
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^[-+]?(?:\\d+(?:\\.\\d+)?|\\.\\d+)(?:%|[a-z]+)?$",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^[+-]?(?:\\d+\\.?\\d*|\\.\\d+)(?:e[+-]?\\d+)?(%|[a-z]*)$",
    dialect = JavaScript
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^[+-]?(?:\\d+\\.?\\d*|\\.\\d+)(?:e[+-]?\\d+)?(%|[a-z]*)$",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^[+-]?(?:\\d+\\.?\\d*|\\.\\d+)(?:e[+-]?\\d+)?$",
    dialect = JavaScript
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "^[+-]?(?:\\d+\\.?\\d*|\\.\\d+)(?:e[+-]?\\d+)?$",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^(?:git\\+)?https?:[^#]+\\/[^#]+(?:\\.git)(?:#.*)?$",
    dialect = JavaScript
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^(?:git\\+)?https?:[^#]+\\/[^#]+(?:\\.git)(?:#.*)?$",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^:heading\\((?<levels>\\d+(?:,\\s*\\d+)*)\\)$",
    dialect = JavaScript
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "^:heading\\((?<levels>\\d+(?:,\\s*\\d+)*)\\)$",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^package\\/node_modules\\/((?:@[^/]+\\/)?[^/]+)",
    dialect = JavaScript
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^package\\/node_modules\\/((?:@[^/]+\\/)?[^/]+)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^refs\\/tags\\/(v?\\d+\\.\\d+\\.\\d+(?:-[0-9A-Za-z.-]+)?)$",
    dialect = JavaScript
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^refs\\/tags\\/(v?\\d+\\.\\d+\\.\\d+(?:-[0-9A-Za-z.-]+)?)$",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^calc\\((-?(?:\\d*\\.\\d+|\\d+))(%|[a-z]+)?\\)$",
    dialect = JavaScript
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^calc\\((-?(?:\\d*\\.\\d+|\\d+))(%|[a-z]+)?\\)$",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^@@ -(\\d+)(,(\\d+))? \\+(\\d+)(,(\\d+))? @@.*",
    dialect = JavaScript
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^@@ -(\\d+)(,(\\d+))? \\+(\\d+)(,(\\d+))? @@.*",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^data:(?<mime>[^;,]*)(?<parameters>(?:;[^;,]*)*),(?<code>.*)$",
    dialect = JavaScript
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^data:(?<mime>[^;,]*)(?<parameters>(?:;[^;,]*)*),(?<code>.*)$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^data:([^,;]*)((?:;[^,;]*)*),([\\s\\S]*)$",
    dialect = JavaScript
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^data:([^,;]*)((?:;[^,;]*)*),([\\s\\S]*)$",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^LICEN[CS]E(?:\\..+)?$", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^LICEN[CS]E(?:\\..+)?$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^r\\d+(\\s*\\(bis\\))*$", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^r\\d+(\\s*\\(bis\\))*$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^git@[^#]+\\/[^#]+\\.git(?:#.*)?$",
    dialect = JavaScript
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^git@[^#]+\\/[^#]+\\.git(?:#.*)?$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^---\\n(.*\\n)*?---\\n", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^---\\n(.*\\n)*?---\\n", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^bun((\\d+)(?:\\.(\\d+))?)?$",
    dialect = JavaScript
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^bun((\\d+)(?:\\.(\\d+))?)?$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^deno((\\d+)(?:\\.(\\d+))?)?$",
    dialect = JavaScript
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^deno((\\d+)(?:\\.(\\d+))?)?$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "^electron((\\d+)(?:\\.(\\d+))?)?-(main|preload|renderer)$",
    dialect = JavaScript
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "^electron((\\d+)(?:\\.(\\d+))?)?-(main|preload|renderer)$",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^https:\\/\\/((?:[^/]+?)@)?github\\.com\\/([^/]+\\/[^/]+?)(?:\\.git)?#([0-9a-f]+)$",
    dialect = JavaScript
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^https:\\/\\/((?:[^/]+?)@)?github\\.com\\/([^/]+\\/[^/]+?)(?:\\.git)?#([0-9a-f]+)$",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^https:\\/\\/((?:[^/]+?)@)?codeload\\.github\\.com\\/([^/]+\\/[^/]+)\\/tar\\.gz\\/([0-9a-f]+)$",
    dialect = JavaScript
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^https:\\/\\/((?:[^/]+?)@)?codeload\\.github\\.com\\/([^/]+\\/[^/]+)\\/tar\\.gz\\/([0-9a-f]+)$",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^localhost(:\\d+)?$", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^localhost(:\\d+)?$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^data:([^;,]+)?((?:;[^;,]+)*?)(?:;(base64)?)?,(.*)$",
    dialect = JavaScript
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "^data:([^;,]+)?((?:;[^;,]+)*?)(?:;(base64)?)?,(.*)$",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^workspace:(?:(?<alias>[^._/][^@]*)@)?(?<version>.*)$",
    dialect = JavaScript
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^workspace:(?:(?<alias>[^._/][^@]*)@)?(?<version>.*)$",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^workspace:(?:(.+)@)?([\\^~*])?$",
    dialect = JavaScript
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^workspace:(?:(.+)@)?([\\^~*])?$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "^prettier-ignore-attribute(?:\\s+(.+))?$",
    dialect = JavaScript
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "^prettier-ignore-attribute(?:\\s+(.+))?$",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^browserslist(?::(.+))?$", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^browserslist(?::(.+))?$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "^alias(?:-(\\w+))?\\s*:\\s*(.*)$",
    dialect = JavaScript
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^alias(?:-(\\w+))?\\s*:\\s*(.*)$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^i18n(?:-.+)?$", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^i18n(?:-.+)?$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 9053usize,
        id: "e85c0154175188bf",
        pattern: "^(?:-\\w+-)?keyframes$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/compiler-sfc/src/style/pluginScoped.ts",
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
        index: 9318usize,
        id: "02ffce960b286270",
        pattern: "^(?:url\\s*\\(\\s*)?['\"]?(?:[#/]|(?:https?:)?\\/\\/)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/parcel-bundler/parcel/blob/59484858a1a0bcbb71f74088956bb437a2db6505/packages/transformers/stylus/src/StylusTransformer.js",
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
        index: 9295usize,
        id: "3cd7447b3486c0cc",
        pattern: "^(?:module\\s*\\.\\s*)?exports(?:\\s*\\.|\\s*\\[|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/padding-line-between-statements.js",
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
        index: 9087usize,
        id: "0a10856b9d17d073",
        pattern: "^(?:@[a-z\\d\\-*~][a-z\\d\\-*._~]*\\/)?[a-z\\d\\-~][a-z\\d\\-._~]*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/create-vite/src/index.ts",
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
        index: 10986usize,
        id: "d40530f56cca0763",
        pattern: "^[-+]?(?:\\d+(?:\\.\\d+)?|\\.\\d+)(?:%|[a-z]+)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 10966usize,
        id: "80954bd7a5be816f",
        pattern: "^[+-]?(?:\\d+\\.?\\d*|\\.\\d+)(?:e[+-]?\\d+)?(%|[a-z]*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 10965usize,
        id: "fabe1f5dc8cfd0cf",
        pattern: "^[+-]?(?:\\d+\\.?\\d*|\\.\\d+)(?:e[+-]?\\d+)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/cli.js",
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
        index: 9268usize,
        id: "f082dfa837bef640",
        pattern: "^(?:git\\+)?https?:[^#]+\\/[^#]+(?:\\.git)(?:#.*)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-git/sources/gitUtils.ts",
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
        index: 10548usize,
        id: "7d7f82e51106f672",
        pattern: "^:heading\\((?<levels>\\d+(?:,\\s*\\d+)*)\\)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-html/constants.evaluate.js",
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
        index: 12778usize,
        id: "2133825d127f5756",
        pattern: "^package\\/node_modules\\/((?:@[^/]+\\/)?[^/]+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/utils/tar.js",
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
        index: 12825usize,
        id: "5bd0954b6d990bb9",
        pattern: "^refs\\/tags\\/(v?\\d+\\.\\d+\\.\\d+(?:-[0-9A-Za-z.-]+)?)$",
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
        index: 12416usize,
        id: "6816ecf4f06635f8",
        pattern: "^calc\\((-?(?:\\d*\\.\\d+|\\d+))(%|[a-z]+)?\\)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 10647usize,
        id: "c933d91e757802a5",
        pattern: "^@@ -(\\d+)(,(\\d+))? \\+(\\d+)(,(\\d+))? @@.*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-patch/sources/tools/parse.ts",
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
        index: 12443usize,
        id: "1379fa338c291cc5",
        pattern: "^data:(?<mime>[^;,]*)(?<parameters>(?:;[^;,]*)*),(?<code>.*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-runtime/src/internals/dataUri.ts",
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
        index: 12444usize,
        id: "3c1fad195f41bc45",
        pattern: "^data:([^,;]*)((?:;[^,;]*)*),([\\s\\S]*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/util/dataURL.js",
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
        index: 10790usize,
        id: "d259a77a41d7f0ad",
        pattern: "^LICEN[CS]E(?:\\..+)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/releasing/commands/src/publish/pack.ts",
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
        index: 12810usize,
        id: "20883dde4fc850f9",
        pattern: "^r\\d+(\\s*\\(bis\\))*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/utils/changelog.js",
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
        index: 12543usize,
        id: "10f3808b45723dfe",
        pattern: "^git@[^#]+\\/[^#]+\\.git(?:#.*)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-git/sources/gitUtils.ts",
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
        index: 10316usize,
        id: "8116677a108333e5",
        pattern: "^---\\n(.*\\n)*?---\\n",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/commands/help-search.js",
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
        index: 12409usize,
        id: "817e1da3eae0d27d",
        pattern: "^bun((\\d+)(?:\\.(\\d+))?)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/config/target.js",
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
        index: 12467usize,
        id: "e6f181c8c5a97720",
        pattern: "^deno((\\d+)(?:\\.(\\d+))?)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/config/target.js",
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
        index: 12485usize,
        id: "ca48aad8205a098f",
        pattern: "^electron((\\d+)(?:\\.(\\d+))?)?-(main|preload|renderer)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/config/target.js",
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
        index: 12614usize,
        id: "50f4a3b21b23a6c3",
        pattern: "^https:\\/\\/((?:[^/]+?)@)?github\\.com\\/([^/]+\\/[^/]+?)(?:\\.git)?#([0-9a-f]+)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-core/sources/LegacyMigrationResolver.ts",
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
        index: 12613usize,
        id: "fd19390329503277",
        pattern: "^https:\\/\\/((?:[^/]+?)@)?codeload\\.github\\.com\\/([^/]+\\/[^/]+)\\/tar\\.gz\\/([0-9a-f]+)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-core/sources/LegacyMigrationResolver.ts",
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
        index: 12704usize,
        id: "6b5ab5856c225183",
        pattern: "^localhost(:\\d+)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/dashboard/src/dashboard.tsx",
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
        index: 12448usize,
        id: "3394f2c68a6c06fc",
        pattern: "^data:([^;,]+)?((?:;[^;,]+)*?)(?:;(base64)?)?,(.*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/util/dataURL.js",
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
        index: 12955usize,
        id: "4662d44242c67c87",
        pattern: "^workspace:(?:(?<alias>[^._/][^@]*)@)?(?<version>.*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/workspace/spec-parser/src/index.ts",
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
        index: 12954usize,
        id: "4506e58b1c9ec98f",
        pattern: "^workspace:(?:(.+)@)?([\\^~*])?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/releasing/exportable-manifest/src/index.ts",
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
        index: 12799usize,
        id: "c30b678dde33248f",
        pattern: "^prettier-ignore-attribute(?:\\s+(.+))?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-html/print/tag.js",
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
        index: 12407usize,
        id: "4a48fceb0a9e0fad",
        pattern: "^browserslist(?::(.+))?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/config/target.js",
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
        index: 12373usize,
        id: "53b213fb31fdaf57",
        pattern: "^alias(?:-(\\w+))?\\s*:\\s*(.*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/doclint/api_parser.js",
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
        index: 12668usize,
        id: "69378dddced21f3a",
        pattern: "^i18n(?:-.+)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-html/embed/angular-attributes.js",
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
    fn setup_native_e85c0154175188bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E85C0154175188BF,
        GROUP_NAME,
        "count_javascript_w_keyframes_e85c0154175188bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e85c0154175188bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e85c0154175188bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e85c0154175188bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e85c0154175188bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e85c0154175188bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e85c0154175188bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e85c0154175188bf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e85c0154175188bf)]
    #[bench::space_run(args = (8usize), setup = setup_native_e85c0154175188bf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e85c0154175188bf)]
    #[bench::alternating(args = (10usize), setup = setup_native_e85c0154175188bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e85c0154175188bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e85c0154175188bf)]
    fn native_e85c0154175188bf(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e85c0154175188bf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e85c0154175188bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E85C0154175188BF,
        GROUP_NAME,
        "count_rust_w_keyframes_e85c0154175188bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e85c0154175188bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e85c0154175188bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e85c0154175188bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e85c0154175188bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e85c0154175188bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e85c0154175188bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e85c0154175188bf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e85c0154175188bf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e85c0154175188bf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e85c0154175188bf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e85c0154175188bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e85c0154175188bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e85c0154175188bf)]
    fn rust_e85c0154175188bf(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e85c0154175188bf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e85c0154175188bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E85C0154175188BF,
        GROUP_NAME,
        "count_rust_w_keyframes_e85c0154175188bf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e85c0154175188bf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e85c0154175188bf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e85c0154175188bf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e85c0154175188bf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e85c0154175188bf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e85c0154175188bf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e85c0154175188bf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e85c0154175188bf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e85c0154175188bf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e85c0154175188bf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e85c0154175188bf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e85c0154175188bf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e85c0154175188bf)]
    fn reference_e85c0154175188bf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e85c0154175188bf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_02ffce960b286270(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_02FFCE960B286270,
        GROUP_NAME,
        "count_javascript_url_s_s_https_02ffce960b286270"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_02ffce960b286270)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_02ffce960b286270)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_02ffce960b286270)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_02ffce960b286270)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_02ffce960b286270)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_02ffce960b286270)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_02ffce960b286270)]
    #[bench::zero_run(args = (7usize), setup = setup_native_02ffce960b286270)]
    #[bench::space_run(args = (8usize), setup = setup_native_02ffce960b286270)]
    #[bench::newline_run(args = (9usize), setup = setup_native_02ffce960b286270)]
    #[bench::alternating(args = (10usize), setup = setup_native_02ffce960b286270)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_02ffce960b286270)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_02ffce960b286270)]
    fn native_02ffce960b286270(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_02ffce960b286270"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_02ffce960b286270(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_02FFCE960B286270,
        GROUP_NAME,
        "count_rust_url_s_s_https_02ffce960b286270"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_02ffce960b286270)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_02ffce960b286270)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_02ffce960b286270)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_02ffce960b286270)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_02ffce960b286270)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_02ffce960b286270)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_02ffce960b286270)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_02ffce960b286270)]
    #[bench::space_run(args = (8usize), setup = setup_rust_02ffce960b286270)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_02ffce960b286270)]
    #[bench::alternating(args = (10usize), setup = setup_rust_02ffce960b286270)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_02ffce960b286270)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_02ffce960b286270)]
    fn rust_02ffce960b286270(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_02ffce960b286270"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_02ffce960b286270(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_02FFCE960B286270,
        GROUP_NAME,
        "count_rust_url_s_s_https_02ffce960b286270"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_02ffce960b286270)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_02ffce960b286270)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_02ffce960b286270)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_02ffce960b286270)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_02ffce960b286270)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_02ffce960b286270)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_02ffce960b286270)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_02ffce960b286270)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_02ffce960b286270)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_02ffce960b286270)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_02ffce960b286270)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_02ffce960b286270)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_02ffce960b286270)]
    fn reference_02ffce960b286270(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_02ffce960b286270"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3cd7447b3486c0cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3CD7447B3486C0CC,
        GROUP_NAME,
        "count_javascript_module_s_s_exports_3cd7447b3486c0cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3cd7447b3486c0cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3cd7447b3486c0cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3cd7447b3486c0cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3cd7447b3486c0cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3cd7447b3486c0cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3cd7447b3486c0cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3cd7447b3486c0cc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3cd7447b3486c0cc)]
    #[bench::space_run(args = (8usize), setup = setup_native_3cd7447b3486c0cc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3cd7447b3486c0cc)]
    #[bench::alternating(args = (10usize), setup = setup_native_3cd7447b3486c0cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3cd7447b3486c0cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3cd7447b3486c0cc)]
    fn native_3cd7447b3486c0cc(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3cd7447b3486c0cc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3cd7447b3486c0cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3CD7447B3486C0CC,
        GROUP_NAME,
        "count_rust_module_s_s_exports_3cd7447b3486c0cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3cd7447b3486c0cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3cd7447b3486c0cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3cd7447b3486c0cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3cd7447b3486c0cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3cd7447b3486c0cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3cd7447b3486c0cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3cd7447b3486c0cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3cd7447b3486c0cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3cd7447b3486c0cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3cd7447b3486c0cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3cd7447b3486c0cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3cd7447b3486c0cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3cd7447b3486c0cc)]
    fn rust_3cd7447b3486c0cc(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3cd7447b3486c0cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3cd7447b3486c0cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3CD7447B3486C0CC,
        GROUP_NAME,
        "count_rust_module_s_s_exports_3cd7447b3486c0cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3cd7447b3486c0cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3cd7447b3486c0cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3cd7447b3486c0cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3cd7447b3486c0cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3cd7447b3486c0cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3cd7447b3486c0cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3cd7447b3486c0cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3cd7447b3486c0cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3cd7447b3486c0cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3cd7447b3486c0cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3cd7447b3486c0cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3cd7447b3486c0cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3cd7447b3486c0cc)]
    fn reference_3cd7447b3486c0cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3cd7447b3486c0cc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0a10856b9d17d073(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0A10856B9D17D073,
        GROUP_NAME,
        "count_javascript_a_z_d_a_0a10856b9d17d073"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0a10856b9d17d073)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0a10856b9d17d073)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0a10856b9d17d073)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0a10856b9d17d073)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0a10856b9d17d073)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0a10856b9d17d073)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0a10856b9d17d073)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0a10856b9d17d073)]
    #[bench::space_run(args = (8usize), setup = setup_native_0a10856b9d17d073)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0a10856b9d17d073)]
    #[bench::alternating(args = (10usize), setup = setup_native_0a10856b9d17d073)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0a10856b9d17d073)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0a10856b9d17d073)]
    fn native_0a10856b9d17d073(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0a10856b9d17d073"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0a10856b9d17d073(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0A10856B9D17D073,
        GROUP_NAME,
        "count_rust_a_z_d_a_0a10856b9d17d073"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0a10856b9d17d073)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0a10856b9d17d073)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0a10856b9d17d073)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0a10856b9d17d073)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0a10856b9d17d073)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0a10856b9d17d073)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0a10856b9d17d073)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0a10856b9d17d073)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0a10856b9d17d073)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0a10856b9d17d073)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0a10856b9d17d073)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0a10856b9d17d073)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0a10856b9d17d073)]
    fn rust_0a10856b9d17d073(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0a10856b9d17d073"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0a10856b9d17d073(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0A10856B9D17D073,
        GROUP_NAME,
        "count_rust_a_z_d_a_0a10856b9d17d073"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0a10856b9d17d073)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0a10856b9d17d073)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0a10856b9d17d073)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0a10856b9d17d073)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0a10856b9d17d073)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0a10856b9d17d073)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0a10856b9d17d073)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0a10856b9d17d073)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0a10856b9d17d073)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0a10856b9d17d073)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0a10856b9d17d073)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0a10856b9d17d073)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0a10856b9d17d073)]
    fn reference_0a10856b9d17d073(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0a10856b9d17d073"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d40530f56cca0763(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D40530F56CCA0763,
        GROUP_NAME,
        "count_javascript_d_d_d_a_d40530f56cca0763"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d40530f56cca0763)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d40530f56cca0763)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d40530f56cca0763)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d40530f56cca0763)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d40530f56cca0763)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d40530f56cca0763)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d40530f56cca0763)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d40530f56cca0763)]
    #[bench::space_run(args = (8usize), setup = setup_native_d40530f56cca0763)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d40530f56cca0763)]
    #[bench::alternating(args = (10usize), setup = setup_native_d40530f56cca0763)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d40530f56cca0763)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d40530f56cca0763)]
    fn native_d40530f56cca0763(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d40530f56cca0763"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d40530f56cca0763(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D40530F56CCA0763,
        GROUP_NAME,
        "count_rust_d_d_d_a_d40530f56cca0763"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d40530f56cca0763)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d40530f56cca0763)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d40530f56cca0763)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d40530f56cca0763)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d40530f56cca0763)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d40530f56cca0763)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d40530f56cca0763)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d40530f56cca0763)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d40530f56cca0763)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d40530f56cca0763)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d40530f56cca0763)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d40530f56cca0763)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d40530f56cca0763)]
    fn rust_d40530f56cca0763(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d40530f56cca0763"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d40530f56cca0763(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D40530F56CCA0763,
        GROUP_NAME,
        "count_rust_d_d_d_a_d40530f56cca0763"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d40530f56cca0763)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d40530f56cca0763)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d40530f56cca0763)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d40530f56cca0763)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d40530f56cca0763)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d40530f56cca0763)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d40530f56cca0763)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d40530f56cca0763)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d40530f56cca0763)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d40530f56cca0763)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d40530f56cca0763)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d40530f56cca0763)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d40530f56cca0763)]
    fn reference_d40530f56cca0763(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d40530f56cca0763"
        );
        std::hint::black_box(result)
    }
    fn setup_native_80954bd7a5be816f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_80954BD7A5BE816F,
        GROUP_NAME,
        "count_javascript_d_d_d_e_80954bd7a5be816f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_80954bd7a5be816f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_80954bd7a5be816f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_80954bd7a5be816f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_80954bd7a5be816f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_80954bd7a5be816f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_80954bd7a5be816f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_80954bd7a5be816f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_80954bd7a5be816f)]
    #[bench::space_run(args = (8usize), setup = setup_native_80954bd7a5be816f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_80954bd7a5be816f)]
    #[bench::alternating(args = (10usize), setup = setup_native_80954bd7a5be816f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_80954bd7a5be816f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_80954bd7a5be816f)]
    fn native_80954bd7a5be816f(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_80954bd7a5be816f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_80954bd7a5be816f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_80954BD7A5BE816F,
        GROUP_NAME,
        "count_rust_d_d_d_e_80954bd7a5be816f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_80954bd7a5be816f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_80954bd7a5be816f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_80954bd7a5be816f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_80954bd7a5be816f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_80954bd7a5be816f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_80954bd7a5be816f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_80954bd7a5be816f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_80954bd7a5be816f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_80954bd7a5be816f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_80954bd7a5be816f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_80954bd7a5be816f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_80954bd7a5be816f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_80954bd7a5be816f)]
    fn rust_80954bd7a5be816f(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_80954bd7a5be816f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_80954bd7a5be816f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_80954BD7A5BE816F,
        GROUP_NAME,
        "count_rust_d_d_d_e_80954bd7a5be816f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_80954bd7a5be816f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_80954bd7a5be816f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_80954bd7a5be816f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_80954bd7a5be816f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_80954bd7a5be816f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_80954bd7a5be816f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_80954bd7a5be816f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_80954bd7a5be816f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_80954bd7a5be816f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_80954bd7a5be816f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_80954bd7a5be816f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_80954bd7a5be816f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_80954bd7a5be816f)]
    fn reference_80954bd7a5be816f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_80954bd7a5be816f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fabe1f5dc8cfd0cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FABE1F5DC8CFD0CF,
        GROUP_NAME,
        "count_javascript_d_d_d_e_fabe1f5dc8cfd0cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fabe1f5dc8cfd0cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fabe1f5dc8cfd0cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fabe1f5dc8cfd0cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fabe1f5dc8cfd0cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fabe1f5dc8cfd0cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fabe1f5dc8cfd0cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fabe1f5dc8cfd0cf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fabe1f5dc8cfd0cf)]
    #[bench::space_run(args = (8usize), setup = setup_native_fabe1f5dc8cfd0cf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fabe1f5dc8cfd0cf)]
    #[bench::alternating(args = (10usize), setup = setup_native_fabe1f5dc8cfd0cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fabe1f5dc8cfd0cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fabe1f5dc8cfd0cf)]
    fn native_fabe1f5dc8cfd0cf(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fabe1f5dc8cfd0cf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fabe1f5dc8cfd0cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FABE1F5DC8CFD0CF,
        GROUP_NAME,
        "count_rust_d_d_d_e_fabe1f5dc8cfd0cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fabe1f5dc8cfd0cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fabe1f5dc8cfd0cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fabe1f5dc8cfd0cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fabe1f5dc8cfd0cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fabe1f5dc8cfd0cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fabe1f5dc8cfd0cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fabe1f5dc8cfd0cf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fabe1f5dc8cfd0cf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fabe1f5dc8cfd0cf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fabe1f5dc8cfd0cf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fabe1f5dc8cfd0cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fabe1f5dc8cfd0cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fabe1f5dc8cfd0cf)]
    fn rust_fabe1f5dc8cfd0cf(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fabe1f5dc8cfd0cf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fabe1f5dc8cfd0cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FABE1F5DC8CFD0CF,
        GROUP_NAME,
        "count_rust_d_d_d_e_fabe1f5dc8cfd0cf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fabe1f5dc8cfd0cf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fabe1f5dc8cfd0cf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fabe1f5dc8cfd0cf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fabe1f5dc8cfd0cf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fabe1f5dc8cfd0cf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fabe1f5dc8cfd0cf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fabe1f5dc8cfd0cf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fabe1f5dc8cfd0cf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fabe1f5dc8cfd0cf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fabe1f5dc8cfd0cf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fabe1f5dc8cfd0cf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fabe1f5dc8cfd0cf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fabe1f5dc8cfd0cf)]
    fn reference_fabe1f5dc8cfd0cf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fabe1f5dc8cfd0cf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f082dfa837bef640(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F082DFA837BEF640,
        GROUP_NAME,
        "count_javascript_git_https_git_f082dfa837bef640"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f082dfa837bef640)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f082dfa837bef640)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f082dfa837bef640)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f082dfa837bef640)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f082dfa837bef640)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f082dfa837bef640)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f082dfa837bef640)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f082dfa837bef640)]
    #[bench::space_run(args = (8usize), setup = setup_native_f082dfa837bef640)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f082dfa837bef640)]
    #[bench::alternating(args = (10usize), setup = setup_native_f082dfa837bef640)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f082dfa837bef640)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f082dfa837bef640)]
    fn native_f082dfa837bef640(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f082dfa837bef640"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f082dfa837bef640(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F082DFA837BEF640,
        GROUP_NAME,
        "count_rust_git_https_git_f082dfa837bef640"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f082dfa837bef640)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f082dfa837bef640)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f082dfa837bef640)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f082dfa837bef640)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f082dfa837bef640)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f082dfa837bef640)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f082dfa837bef640)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f082dfa837bef640)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f082dfa837bef640)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f082dfa837bef640)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f082dfa837bef640)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f082dfa837bef640)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f082dfa837bef640)]
    fn rust_f082dfa837bef640(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f082dfa837bef640"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f082dfa837bef640(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F082DFA837BEF640,
        GROUP_NAME,
        "count_rust_git_https_git_f082dfa837bef640"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f082dfa837bef640)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f082dfa837bef640)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f082dfa837bef640)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f082dfa837bef640)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f082dfa837bef640)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f082dfa837bef640)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f082dfa837bef640)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f082dfa837bef640)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f082dfa837bef640)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f082dfa837bef640)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f082dfa837bef640)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f082dfa837bef640)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f082dfa837bef640)]
    fn reference_f082dfa837bef640(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f082dfa837bef640"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7d7f82e51106f672(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7D7F82E51106F672,
        GROUP_NAME,
        "count_javascript_heading_levels_d_s_7d7f82e51106f672"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7d7f82e51106f672)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7d7f82e51106f672)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7d7f82e51106f672)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7d7f82e51106f672)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7d7f82e51106f672)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7d7f82e51106f672)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7d7f82e51106f672)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7d7f82e51106f672)]
    #[bench::space_run(args = (8usize), setup = setup_native_7d7f82e51106f672)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7d7f82e51106f672)]
    #[bench::alternating(args = (10usize), setup = setup_native_7d7f82e51106f672)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7d7f82e51106f672)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7d7f82e51106f672)]
    fn native_7d7f82e51106f672(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7d7f82e51106f672"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7d7f82e51106f672(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7D7F82E51106F672,
        GROUP_NAME,
        "count_rust_heading_levels_d_s_7d7f82e51106f672"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7d7f82e51106f672)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7d7f82e51106f672)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7d7f82e51106f672)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7d7f82e51106f672)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7d7f82e51106f672)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7d7f82e51106f672)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7d7f82e51106f672)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7d7f82e51106f672)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7d7f82e51106f672)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7d7f82e51106f672)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7d7f82e51106f672)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7d7f82e51106f672)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7d7f82e51106f672)]
    fn rust_7d7f82e51106f672(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7d7f82e51106f672"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7d7f82e51106f672(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7D7F82E51106F672,
        GROUP_NAME,
        "count_rust_heading_levels_d_s_7d7f82e51106f672"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7d7f82e51106f672)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7d7f82e51106f672)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7d7f82e51106f672)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7d7f82e51106f672)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7d7f82e51106f672)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7d7f82e51106f672)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7d7f82e51106f672)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7d7f82e51106f672)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7d7f82e51106f672)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7d7f82e51106f672)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7d7f82e51106f672)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7d7f82e51106f672)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7d7f82e51106f672)]
    fn reference_7d7f82e51106f672(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7d7f82e51106f672"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2133825d127f5756(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2133825D127F5756,
        GROUP_NAME,
        "count_rust_package_node_modules_2133825d127f5756"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2133825d127f5756)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2133825d127f5756)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2133825d127f5756)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2133825d127f5756)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2133825d127f5756)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2133825d127f5756)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2133825d127f5756)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2133825d127f5756)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2133825d127f5756)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2133825d127f5756)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2133825d127f5756)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2133825d127f5756)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2133825d127f5756)]
    fn rust_2133825d127f5756(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2133825d127f5756"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2133825d127f5756(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2133825D127F5756,
        GROUP_NAME,
        "count_rust_package_node_modules_2133825d127f5756"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2133825d127f5756)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2133825d127f5756)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2133825d127f5756)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2133825d127f5756)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2133825d127f5756)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2133825d127f5756)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2133825d127f5756)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2133825d127f5756)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2133825d127f5756)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2133825d127f5756)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2133825d127f5756)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2133825d127f5756)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2133825d127f5756)]
    fn reference_2133825d127f5756(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2133825d127f5756"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5bd0954b6d990bb9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5BD0954B6D990BB9,
        GROUP_NAME,
        "count_javascript_refs_tags_v_d_5bd0954b6d990bb9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5bd0954b6d990bb9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5bd0954b6d990bb9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5bd0954b6d990bb9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5bd0954b6d990bb9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5bd0954b6d990bb9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5bd0954b6d990bb9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5bd0954b6d990bb9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5bd0954b6d990bb9)]
    #[bench::space_run(args = (8usize), setup = setup_native_5bd0954b6d990bb9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5bd0954b6d990bb9)]
    #[bench::alternating(args = (10usize), setup = setup_native_5bd0954b6d990bb9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5bd0954b6d990bb9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5bd0954b6d990bb9)]
    fn native_5bd0954b6d990bb9(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5bd0954b6d990bb9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5bd0954b6d990bb9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5BD0954B6D990BB9,
        GROUP_NAME,
        "count_rust_refs_tags_v_d_5bd0954b6d990bb9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5bd0954b6d990bb9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5bd0954b6d990bb9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5bd0954b6d990bb9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5bd0954b6d990bb9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5bd0954b6d990bb9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5bd0954b6d990bb9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5bd0954b6d990bb9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5bd0954b6d990bb9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5bd0954b6d990bb9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5bd0954b6d990bb9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5bd0954b6d990bb9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5bd0954b6d990bb9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5bd0954b6d990bb9)]
    fn rust_5bd0954b6d990bb9(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5bd0954b6d990bb9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5bd0954b6d990bb9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5BD0954B6D990BB9,
        GROUP_NAME,
        "count_rust_refs_tags_v_d_5bd0954b6d990bb9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5bd0954b6d990bb9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5bd0954b6d990bb9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5bd0954b6d990bb9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5bd0954b6d990bb9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5bd0954b6d990bb9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5bd0954b6d990bb9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5bd0954b6d990bb9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5bd0954b6d990bb9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5bd0954b6d990bb9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5bd0954b6d990bb9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5bd0954b6d990bb9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5bd0954b6d990bb9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5bd0954b6d990bb9)]
    fn reference_5bd0954b6d990bb9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5bd0954b6d990bb9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6816ecf4f06635f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6816ECF4F06635F8,
        GROUP_NAME,
        "count_javascript_calc_d_d_d_6816ecf4f06635f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6816ecf4f06635f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6816ecf4f06635f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6816ecf4f06635f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6816ecf4f06635f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6816ecf4f06635f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6816ecf4f06635f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6816ecf4f06635f8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6816ecf4f06635f8)]
    #[bench::space_run(args = (8usize), setup = setup_native_6816ecf4f06635f8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6816ecf4f06635f8)]
    #[bench::alternating(args = (10usize), setup = setup_native_6816ecf4f06635f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6816ecf4f06635f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6816ecf4f06635f8)]
    fn native_6816ecf4f06635f8(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6816ecf4f06635f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6816ecf4f06635f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6816ECF4F06635F8,
        GROUP_NAME,
        "count_rust_calc_d_d_d_6816ecf4f06635f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6816ecf4f06635f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6816ecf4f06635f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6816ecf4f06635f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6816ecf4f06635f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6816ecf4f06635f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6816ecf4f06635f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6816ecf4f06635f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6816ecf4f06635f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6816ecf4f06635f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6816ecf4f06635f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6816ecf4f06635f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6816ecf4f06635f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6816ecf4f06635f8)]
    fn rust_6816ecf4f06635f8(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6816ecf4f06635f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6816ecf4f06635f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6816ECF4F06635F8,
        GROUP_NAME,
        "count_rust_calc_d_d_d_6816ecf4f06635f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6816ecf4f06635f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6816ecf4f06635f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6816ecf4f06635f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6816ecf4f06635f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6816ecf4f06635f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6816ecf4f06635f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6816ecf4f06635f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6816ecf4f06635f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6816ecf4f06635f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6816ecf4f06635f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6816ecf4f06635f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6816ecf4f06635f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6816ecf4f06635f8)]
    fn reference_6816ecf4f06635f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6816ecf4f06635f8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c933d91e757802a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C933D91E757802A5,
        GROUP_NAME,
        "count_javascript_d_d_d_d_c933d91e757802a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c933d91e757802a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c933d91e757802a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c933d91e757802a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c933d91e757802a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c933d91e757802a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c933d91e757802a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c933d91e757802a5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c933d91e757802a5)]
    #[bench::space_run(args = (8usize), setup = setup_native_c933d91e757802a5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c933d91e757802a5)]
    #[bench::alternating(args = (10usize), setup = setup_native_c933d91e757802a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c933d91e757802a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c933d91e757802a5)]
    fn native_c933d91e757802a5(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c933d91e757802a5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c933d91e757802a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C933D91E757802A5,
        GROUP_NAME,
        "count_rust_d_d_d_d_c933d91e757802a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c933d91e757802a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c933d91e757802a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c933d91e757802a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c933d91e757802a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c933d91e757802a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c933d91e757802a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c933d91e757802a5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c933d91e757802a5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c933d91e757802a5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c933d91e757802a5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c933d91e757802a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c933d91e757802a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c933d91e757802a5)]
    fn rust_c933d91e757802a5(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c933d91e757802a5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c933d91e757802a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C933D91E757802A5,
        GROUP_NAME,
        "count_rust_d_d_d_d_c933d91e757802a5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c933d91e757802a5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c933d91e757802a5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c933d91e757802a5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c933d91e757802a5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c933d91e757802a5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c933d91e757802a5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c933d91e757802a5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c933d91e757802a5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c933d91e757802a5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c933d91e757802a5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c933d91e757802a5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c933d91e757802a5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c933d91e757802a5)]
    fn reference_c933d91e757802a5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c933d91e757802a5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1379fa338c291cc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1379FA338C291CC5,
        GROUP_NAME,
        "count_javascript_data_mime_parameters_code_1379fa338c291cc5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1379fa338c291cc5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1379fa338c291cc5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1379fa338c291cc5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1379fa338c291cc5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1379fa338c291cc5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1379fa338c291cc5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1379fa338c291cc5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1379fa338c291cc5)]
    #[bench::space_run(args = (8usize), setup = setup_native_1379fa338c291cc5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1379fa338c291cc5)]
    #[bench::alternating(args = (10usize), setup = setup_native_1379fa338c291cc5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1379fa338c291cc5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1379fa338c291cc5)]
    fn native_1379fa338c291cc5(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1379fa338c291cc5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1379fa338c291cc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1379FA338C291CC5,
        GROUP_NAME,
        "count_rust_data_mime_parameters_code_1379fa338c291cc5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1379fa338c291cc5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1379fa338c291cc5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1379fa338c291cc5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1379fa338c291cc5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1379fa338c291cc5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1379fa338c291cc5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1379fa338c291cc5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1379fa338c291cc5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1379fa338c291cc5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1379fa338c291cc5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1379fa338c291cc5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1379fa338c291cc5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1379fa338c291cc5)]
    fn rust_1379fa338c291cc5(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1379fa338c291cc5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1379fa338c291cc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1379FA338C291CC5,
        GROUP_NAME,
        "count_rust_data_mime_parameters_code_1379fa338c291cc5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1379fa338c291cc5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1379fa338c291cc5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1379fa338c291cc5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1379fa338c291cc5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1379fa338c291cc5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1379fa338c291cc5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1379fa338c291cc5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1379fa338c291cc5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1379fa338c291cc5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1379fa338c291cc5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1379fa338c291cc5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1379fa338c291cc5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1379fa338c291cc5)]
    fn reference_1379fa338c291cc5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1379fa338c291cc5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3c1fad195f41bc45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3C1FAD195F41BC45,
        GROUP_NAME,
        "count_rust_data_s_s_3c1fad195f41bc45"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3c1fad195f41bc45)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3c1fad195f41bc45)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3c1fad195f41bc45)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3c1fad195f41bc45)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3c1fad195f41bc45)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3c1fad195f41bc45)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3c1fad195f41bc45)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3c1fad195f41bc45)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3c1fad195f41bc45)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3c1fad195f41bc45)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3c1fad195f41bc45)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3c1fad195f41bc45)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3c1fad195f41bc45)]
    fn rust_3c1fad195f41bc45(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3c1fad195f41bc45"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3c1fad195f41bc45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3C1FAD195F41BC45,
        GROUP_NAME,
        "count_rust_data_s_s_3c1fad195f41bc45"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3c1fad195f41bc45)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3c1fad195f41bc45)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3c1fad195f41bc45)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3c1fad195f41bc45)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3c1fad195f41bc45)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3c1fad195f41bc45)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3c1fad195f41bc45)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3c1fad195f41bc45)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3c1fad195f41bc45)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3c1fad195f41bc45)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3c1fad195f41bc45)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3c1fad195f41bc45)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3c1fad195f41bc45)]
    fn reference_3c1fad195f41bc45(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3c1fad195f41bc45"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d259a77a41d7f0ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D259A77A41D7F0AD,
        GROUP_NAME,
        "count_javascript_licen_cs_e_d259a77a41d7f0ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d259a77a41d7f0ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d259a77a41d7f0ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d259a77a41d7f0ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d259a77a41d7f0ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d259a77a41d7f0ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d259a77a41d7f0ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d259a77a41d7f0ad)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d259a77a41d7f0ad)]
    #[bench::space_run(args = (8usize), setup = setup_native_d259a77a41d7f0ad)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d259a77a41d7f0ad)]
    #[bench::alternating(args = (10usize), setup = setup_native_d259a77a41d7f0ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d259a77a41d7f0ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d259a77a41d7f0ad)]
    fn native_d259a77a41d7f0ad(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d259a77a41d7f0ad"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d259a77a41d7f0ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D259A77A41D7F0AD,
        GROUP_NAME,
        "count_rust_licen_cs_e_d259a77a41d7f0ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d259a77a41d7f0ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d259a77a41d7f0ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d259a77a41d7f0ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d259a77a41d7f0ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d259a77a41d7f0ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d259a77a41d7f0ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d259a77a41d7f0ad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d259a77a41d7f0ad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d259a77a41d7f0ad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d259a77a41d7f0ad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d259a77a41d7f0ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d259a77a41d7f0ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d259a77a41d7f0ad)]
    fn rust_d259a77a41d7f0ad(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d259a77a41d7f0ad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d259a77a41d7f0ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D259A77A41D7F0AD,
        GROUP_NAME,
        "count_rust_licen_cs_e_d259a77a41d7f0ad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d259a77a41d7f0ad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d259a77a41d7f0ad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d259a77a41d7f0ad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d259a77a41d7f0ad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d259a77a41d7f0ad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d259a77a41d7f0ad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d259a77a41d7f0ad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d259a77a41d7f0ad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d259a77a41d7f0ad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d259a77a41d7f0ad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d259a77a41d7f0ad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d259a77a41d7f0ad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d259a77a41d7f0ad)]
    fn reference_d259a77a41d7f0ad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d259a77a41d7f0ad"
        );
        std::hint::black_box(result)
    }
    fn setup_native_20883dde4fc850f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_20883DDE4FC850F9,
        GROUP_NAME,
        "count_javascript_r_d_s_bis_20883dde4fc850f9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_20883dde4fc850f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_20883dde4fc850f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_20883dde4fc850f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_20883dde4fc850f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_20883dde4fc850f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_20883dde4fc850f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_20883dde4fc850f9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_20883dde4fc850f9)]
    #[bench::space_run(args = (8usize), setup = setup_native_20883dde4fc850f9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_20883dde4fc850f9)]
    #[bench::alternating(args = (10usize), setup = setup_native_20883dde4fc850f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_20883dde4fc850f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_20883dde4fc850f9)]
    fn native_20883dde4fc850f9(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_20883dde4fc850f9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_20883dde4fc850f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_20883DDE4FC850F9,
        GROUP_NAME,
        "count_rust_r_d_s_bis_20883dde4fc850f9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_20883dde4fc850f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_20883dde4fc850f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_20883dde4fc850f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_20883dde4fc850f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_20883dde4fc850f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_20883dde4fc850f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_20883dde4fc850f9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_20883dde4fc850f9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_20883dde4fc850f9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_20883dde4fc850f9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_20883dde4fc850f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_20883dde4fc850f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_20883dde4fc850f9)]
    fn rust_20883dde4fc850f9(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_20883dde4fc850f9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_20883dde4fc850f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_20883DDE4FC850F9,
        GROUP_NAME,
        "count_rust_r_d_s_bis_20883dde4fc850f9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_20883dde4fc850f9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_20883dde4fc850f9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_20883dde4fc850f9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_20883dde4fc850f9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_20883dde4fc850f9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_20883dde4fc850f9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_20883dde4fc850f9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_20883dde4fc850f9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_20883dde4fc850f9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_20883dde4fc850f9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_20883dde4fc850f9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_20883dde4fc850f9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_20883dde4fc850f9)]
    fn reference_20883dde4fc850f9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_20883dde4fc850f9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_10f3808b45723dfe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_10F3808B45723DFE,
        GROUP_NAME,
        "count_javascript_git_git_10f3808b45723dfe"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_10f3808b45723dfe)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_10f3808b45723dfe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_10f3808b45723dfe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_10f3808b45723dfe)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_10f3808b45723dfe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_10f3808b45723dfe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_10f3808b45723dfe)]
    #[bench::zero_run(args = (7usize), setup = setup_native_10f3808b45723dfe)]
    #[bench::space_run(args = (8usize), setup = setup_native_10f3808b45723dfe)]
    #[bench::newline_run(args = (9usize), setup = setup_native_10f3808b45723dfe)]
    #[bench::alternating(args = (10usize), setup = setup_native_10f3808b45723dfe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_10f3808b45723dfe)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_10f3808b45723dfe)]
    fn native_10f3808b45723dfe(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_10f3808b45723dfe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_10f3808b45723dfe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_10F3808B45723DFE,
        GROUP_NAME,
        "count_rust_git_git_10f3808b45723dfe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_10f3808b45723dfe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_10f3808b45723dfe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_10f3808b45723dfe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_10f3808b45723dfe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_10f3808b45723dfe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_10f3808b45723dfe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_10f3808b45723dfe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_10f3808b45723dfe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_10f3808b45723dfe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_10f3808b45723dfe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_10f3808b45723dfe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_10f3808b45723dfe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_10f3808b45723dfe)]
    fn rust_10f3808b45723dfe(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_10f3808b45723dfe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_10f3808b45723dfe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_10F3808B45723DFE,
        GROUP_NAME,
        "count_rust_git_git_10f3808b45723dfe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_10f3808b45723dfe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_10f3808b45723dfe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_10f3808b45723dfe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_10f3808b45723dfe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_10f3808b45723dfe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_10f3808b45723dfe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_10f3808b45723dfe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_10f3808b45723dfe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_10f3808b45723dfe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_10f3808b45723dfe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_10f3808b45723dfe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_10f3808b45723dfe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_10f3808b45723dfe)]
    fn reference_10f3808b45723dfe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_10f3808b45723dfe"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8116677a108333e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8116677A108333E5,
        GROUP_NAME,
        "count_javascript_n_n_n_8116677a108333e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8116677a108333e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8116677a108333e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8116677a108333e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8116677a108333e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8116677a108333e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8116677a108333e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8116677a108333e5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8116677a108333e5)]
    #[bench::space_run(args = (8usize), setup = setup_native_8116677a108333e5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8116677a108333e5)]
    #[bench::alternating(args = (10usize), setup = setup_native_8116677a108333e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8116677a108333e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8116677a108333e5)]
    fn native_8116677a108333e5(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8116677a108333e5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8116677a108333e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8116677A108333E5, GROUP_NAME, "count_rust_n_n_n_8116677a108333e5")]
    #[bench::empty(args = (0usize), setup = setup_rust_8116677a108333e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8116677a108333e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8116677a108333e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8116677a108333e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8116677a108333e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8116677a108333e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8116677a108333e5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8116677a108333e5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8116677a108333e5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8116677a108333e5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8116677a108333e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8116677a108333e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8116677a108333e5)]
    fn rust_8116677a108333e5(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8116677a108333e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8116677a108333e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8116677A108333E5,
        GROUP_NAME,
        "count_rust_n_n_n_8116677a108333e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8116677a108333e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8116677a108333e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8116677a108333e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8116677a108333e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8116677a108333e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8116677a108333e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8116677a108333e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8116677a108333e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8116677a108333e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8116677a108333e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8116677a108333e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8116677a108333e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8116677a108333e5)]
    fn reference_8116677a108333e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8116677a108333e5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_817e1da3eae0d27d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_817E1DA3EAE0D27D,
        GROUP_NAME,
        "count_javascript_bun_d_d_817e1da3eae0d27d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_817e1da3eae0d27d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_817e1da3eae0d27d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_817e1da3eae0d27d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_817e1da3eae0d27d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_817e1da3eae0d27d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_817e1da3eae0d27d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_817e1da3eae0d27d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_817e1da3eae0d27d)]
    #[bench::space_run(args = (8usize), setup = setup_native_817e1da3eae0d27d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_817e1da3eae0d27d)]
    #[bench::alternating(args = (10usize), setup = setup_native_817e1da3eae0d27d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_817e1da3eae0d27d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_817e1da3eae0d27d)]
    fn native_817e1da3eae0d27d(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_817e1da3eae0d27d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_817e1da3eae0d27d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_817E1DA3EAE0D27D,
        GROUP_NAME,
        "count_rust_bun_d_d_817e1da3eae0d27d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_817e1da3eae0d27d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_817e1da3eae0d27d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_817e1da3eae0d27d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_817e1da3eae0d27d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_817e1da3eae0d27d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_817e1da3eae0d27d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_817e1da3eae0d27d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_817e1da3eae0d27d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_817e1da3eae0d27d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_817e1da3eae0d27d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_817e1da3eae0d27d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_817e1da3eae0d27d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_817e1da3eae0d27d)]
    fn rust_817e1da3eae0d27d(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_817e1da3eae0d27d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_817e1da3eae0d27d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_817E1DA3EAE0D27D,
        GROUP_NAME,
        "count_rust_bun_d_d_817e1da3eae0d27d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_817e1da3eae0d27d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_817e1da3eae0d27d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_817e1da3eae0d27d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_817e1da3eae0d27d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_817e1da3eae0d27d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_817e1da3eae0d27d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_817e1da3eae0d27d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_817e1da3eae0d27d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_817e1da3eae0d27d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_817e1da3eae0d27d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_817e1da3eae0d27d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_817e1da3eae0d27d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_817e1da3eae0d27d)]
    fn reference_817e1da3eae0d27d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_817e1da3eae0d27d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e6f181c8c5a97720(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E6F181C8C5A97720,
        GROUP_NAME,
        "count_javascript_deno_d_d_e6f181c8c5a97720"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e6f181c8c5a97720)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e6f181c8c5a97720)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e6f181c8c5a97720)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e6f181c8c5a97720)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e6f181c8c5a97720)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e6f181c8c5a97720)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e6f181c8c5a97720)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e6f181c8c5a97720)]
    #[bench::space_run(args = (8usize), setup = setup_native_e6f181c8c5a97720)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e6f181c8c5a97720)]
    #[bench::alternating(args = (10usize), setup = setup_native_e6f181c8c5a97720)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e6f181c8c5a97720)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e6f181c8c5a97720)]
    fn native_e6f181c8c5a97720(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e6f181c8c5a97720"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e6f181c8c5a97720(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E6F181C8C5A97720,
        GROUP_NAME,
        "count_rust_deno_d_d_e6f181c8c5a97720"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e6f181c8c5a97720)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e6f181c8c5a97720)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e6f181c8c5a97720)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e6f181c8c5a97720)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e6f181c8c5a97720)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e6f181c8c5a97720)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e6f181c8c5a97720)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e6f181c8c5a97720)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e6f181c8c5a97720)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e6f181c8c5a97720)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e6f181c8c5a97720)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e6f181c8c5a97720)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e6f181c8c5a97720)]
    fn rust_e6f181c8c5a97720(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e6f181c8c5a97720"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e6f181c8c5a97720(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E6F181C8C5A97720,
        GROUP_NAME,
        "count_rust_deno_d_d_e6f181c8c5a97720"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e6f181c8c5a97720)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e6f181c8c5a97720)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e6f181c8c5a97720)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e6f181c8c5a97720)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e6f181c8c5a97720)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e6f181c8c5a97720)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e6f181c8c5a97720)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e6f181c8c5a97720)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e6f181c8c5a97720)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e6f181c8c5a97720)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e6f181c8c5a97720)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e6f181c8c5a97720)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e6f181c8c5a97720)]
    fn reference_e6f181c8c5a97720(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e6f181c8c5a97720"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ca48aad8205a098f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CA48AAD8205A098F,
        GROUP_NAME,
        "count_javascript_electron_d_d_main_ca48aad8205a098f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ca48aad8205a098f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ca48aad8205a098f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ca48aad8205a098f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ca48aad8205a098f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ca48aad8205a098f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ca48aad8205a098f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ca48aad8205a098f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ca48aad8205a098f)]
    #[bench::space_run(args = (8usize), setup = setup_native_ca48aad8205a098f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ca48aad8205a098f)]
    #[bench::alternating(args = (10usize), setup = setup_native_ca48aad8205a098f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ca48aad8205a098f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ca48aad8205a098f)]
    fn native_ca48aad8205a098f(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ca48aad8205a098f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ca48aad8205a098f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CA48AAD8205A098F,
        GROUP_NAME,
        "count_rust_electron_d_d_main_ca48aad8205a098f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ca48aad8205a098f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ca48aad8205a098f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ca48aad8205a098f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ca48aad8205a098f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ca48aad8205a098f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ca48aad8205a098f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ca48aad8205a098f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ca48aad8205a098f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ca48aad8205a098f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ca48aad8205a098f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ca48aad8205a098f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ca48aad8205a098f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ca48aad8205a098f)]
    fn rust_ca48aad8205a098f(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ca48aad8205a098f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca48aad8205a098f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA48AAD8205A098F,
        GROUP_NAME,
        "count_rust_electron_d_d_main_ca48aad8205a098f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca48aad8205a098f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca48aad8205a098f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca48aad8205a098f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca48aad8205a098f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca48aad8205a098f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca48aad8205a098f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca48aad8205a098f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca48aad8205a098f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca48aad8205a098f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca48aad8205a098f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca48aad8205a098f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca48aad8205a098f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca48aad8205a098f)]
    fn reference_ca48aad8205a098f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca48aad8205a098f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_50f4a3b21b23a6c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_50F4A3B21B23A6C3,
        GROUP_NAME,
        "count_rust_https_github_com_git_50f4a3b21b23a6c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_50f4a3b21b23a6c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_50f4a3b21b23a6c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_50f4a3b21b23a6c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_50f4a3b21b23a6c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_50f4a3b21b23a6c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_50f4a3b21b23a6c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_50f4a3b21b23a6c3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_50f4a3b21b23a6c3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_50f4a3b21b23a6c3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_50f4a3b21b23a6c3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_50f4a3b21b23a6c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_50f4a3b21b23a6c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_50f4a3b21b23a6c3)]
    fn rust_50f4a3b21b23a6c3(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_50f4a3b21b23a6c3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_50f4a3b21b23a6c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_50F4A3B21B23A6C3,
        GROUP_NAME,
        "count_rust_https_github_com_git_50f4a3b21b23a6c3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_50f4a3b21b23a6c3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_50f4a3b21b23a6c3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_50f4a3b21b23a6c3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_50f4a3b21b23a6c3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_50f4a3b21b23a6c3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_50f4a3b21b23a6c3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_50f4a3b21b23a6c3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_50f4a3b21b23a6c3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_50f4a3b21b23a6c3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_50f4a3b21b23a6c3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_50f4a3b21b23a6c3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_50f4a3b21b23a6c3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_50f4a3b21b23a6c3)]
    fn reference_50f4a3b21b23a6c3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_50f4a3b21b23a6c3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fd19390329503277(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FD19390329503277,
        GROUP_NAME,
        "count_rust_https_codeload_github_com_fd19390329503277"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fd19390329503277)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fd19390329503277)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fd19390329503277)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fd19390329503277)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fd19390329503277)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fd19390329503277)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fd19390329503277)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fd19390329503277)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fd19390329503277)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fd19390329503277)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fd19390329503277)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fd19390329503277)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fd19390329503277)]
    fn rust_fd19390329503277(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fd19390329503277"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fd19390329503277(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FD19390329503277,
        GROUP_NAME,
        "count_rust_https_codeload_github_com_fd19390329503277"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fd19390329503277)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fd19390329503277)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fd19390329503277)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fd19390329503277)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fd19390329503277)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fd19390329503277)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fd19390329503277)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fd19390329503277)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fd19390329503277)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fd19390329503277)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fd19390329503277)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fd19390329503277)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fd19390329503277)]
    fn reference_fd19390329503277(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fd19390329503277"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6b5ab5856c225183(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6B5AB5856C225183,
        GROUP_NAME,
        "count_javascript_localhost_d_6b5ab5856c225183"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6b5ab5856c225183)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6b5ab5856c225183)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6b5ab5856c225183)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6b5ab5856c225183)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6b5ab5856c225183)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6b5ab5856c225183)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6b5ab5856c225183)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6b5ab5856c225183)]
    #[bench::space_run(args = (8usize), setup = setup_native_6b5ab5856c225183)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6b5ab5856c225183)]
    #[bench::alternating(args = (10usize), setup = setup_native_6b5ab5856c225183)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6b5ab5856c225183)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6b5ab5856c225183)]
    fn native_6b5ab5856c225183(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6b5ab5856c225183"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6b5ab5856c225183(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6B5AB5856C225183,
        GROUP_NAME,
        "count_rust_localhost_d_6b5ab5856c225183"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6b5ab5856c225183)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6b5ab5856c225183)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6b5ab5856c225183)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6b5ab5856c225183)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6b5ab5856c225183)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6b5ab5856c225183)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6b5ab5856c225183)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6b5ab5856c225183)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6b5ab5856c225183)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6b5ab5856c225183)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6b5ab5856c225183)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6b5ab5856c225183)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6b5ab5856c225183)]
    fn rust_6b5ab5856c225183(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6b5ab5856c225183"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6b5ab5856c225183(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6B5AB5856C225183,
        GROUP_NAME,
        "count_rust_localhost_d_6b5ab5856c225183"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6b5ab5856c225183)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6b5ab5856c225183)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6b5ab5856c225183)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6b5ab5856c225183)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6b5ab5856c225183)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6b5ab5856c225183)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6b5ab5856c225183)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6b5ab5856c225183)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6b5ab5856c225183)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6b5ab5856c225183)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6b5ab5856c225183)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6b5ab5856c225183)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6b5ab5856c225183)]
    fn reference_6b5ab5856c225183(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6b5ab5856c225183"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3394f2c68a6c06fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3394F2C68A6C06FC,
        GROUP_NAME,
        "count_javascript_data_base64_3394f2c68a6c06fc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3394f2c68a6c06fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3394f2c68a6c06fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3394f2c68a6c06fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3394f2c68a6c06fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3394f2c68a6c06fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3394f2c68a6c06fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3394f2c68a6c06fc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3394f2c68a6c06fc)]
    #[bench::space_run(args = (8usize), setup = setup_native_3394f2c68a6c06fc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3394f2c68a6c06fc)]
    #[bench::alternating(args = (10usize), setup = setup_native_3394f2c68a6c06fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3394f2c68a6c06fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3394f2c68a6c06fc)]
    fn native_3394f2c68a6c06fc(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3394f2c68a6c06fc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3394f2c68a6c06fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3394F2C68A6C06FC,
        GROUP_NAME,
        "count_rust_data_base64_3394f2c68a6c06fc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3394f2c68a6c06fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3394f2c68a6c06fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3394f2c68a6c06fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3394f2c68a6c06fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3394f2c68a6c06fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3394f2c68a6c06fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3394f2c68a6c06fc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3394f2c68a6c06fc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3394f2c68a6c06fc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3394f2c68a6c06fc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3394f2c68a6c06fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3394f2c68a6c06fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3394f2c68a6c06fc)]
    fn rust_3394f2c68a6c06fc(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3394f2c68a6c06fc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3394f2c68a6c06fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3394F2C68A6C06FC,
        GROUP_NAME,
        "count_rust_data_base64_3394f2c68a6c06fc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3394f2c68a6c06fc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3394f2c68a6c06fc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3394f2c68a6c06fc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3394f2c68a6c06fc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3394f2c68a6c06fc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3394f2c68a6c06fc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3394f2c68a6c06fc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3394f2c68a6c06fc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3394f2c68a6c06fc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3394f2c68a6c06fc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3394f2c68a6c06fc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3394f2c68a6c06fc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3394f2c68a6c06fc)]
    fn reference_3394f2c68a6c06fc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3394f2c68a6c06fc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4662d44242c67c87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4662D44242C67C87,
        GROUP_NAME,
        "count_javascript_workspace_alias_version_4662d44242c67c87"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4662d44242c67c87)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4662d44242c67c87)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4662d44242c67c87)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4662d44242c67c87)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4662d44242c67c87)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4662d44242c67c87)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4662d44242c67c87)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4662d44242c67c87)]
    #[bench::space_run(args = (8usize), setup = setup_native_4662d44242c67c87)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4662d44242c67c87)]
    #[bench::alternating(args = (10usize), setup = setup_native_4662d44242c67c87)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4662d44242c67c87)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4662d44242c67c87)]
    fn native_4662d44242c67c87(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4662d44242c67c87"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4662d44242c67c87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4662D44242C67C87,
        GROUP_NAME,
        "count_rust_workspace_alias_version_4662d44242c67c87"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4662d44242c67c87)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4662d44242c67c87)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4662d44242c67c87)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4662d44242c67c87)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4662d44242c67c87)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4662d44242c67c87)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4662d44242c67c87)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4662d44242c67c87)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4662d44242c67c87)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4662d44242c67c87)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4662d44242c67c87)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4662d44242c67c87)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4662d44242c67c87)]
    fn rust_4662d44242c67c87(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4662d44242c67c87"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4662d44242c67c87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4662D44242C67C87,
        GROUP_NAME,
        "count_rust_workspace_alias_version_4662d44242c67c87"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4662d44242c67c87)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4662d44242c67c87)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4662d44242c67c87)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4662d44242c67c87)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4662d44242c67c87)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4662d44242c67c87)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4662d44242c67c87)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4662d44242c67c87)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4662d44242c67c87)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4662d44242c67c87)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4662d44242c67c87)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4662d44242c67c87)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4662d44242c67c87)]
    fn reference_4662d44242c67c87(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4662d44242c67c87"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4506e58b1c9ec98f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4506E58B1C9EC98F,
        GROUP_NAME,
        "count_javascript_workspace_4506e58b1c9ec98f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4506e58b1c9ec98f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4506e58b1c9ec98f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4506e58b1c9ec98f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4506e58b1c9ec98f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4506e58b1c9ec98f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4506e58b1c9ec98f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4506e58b1c9ec98f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4506e58b1c9ec98f)]
    #[bench::space_run(args = (8usize), setup = setup_native_4506e58b1c9ec98f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4506e58b1c9ec98f)]
    #[bench::alternating(args = (10usize), setup = setup_native_4506e58b1c9ec98f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4506e58b1c9ec98f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4506e58b1c9ec98f)]
    fn native_4506e58b1c9ec98f(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4506e58b1c9ec98f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4506e58b1c9ec98f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4506E58B1C9EC98F,
        GROUP_NAME,
        "count_rust_workspace_4506e58b1c9ec98f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4506e58b1c9ec98f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4506e58b1c9ec98f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4506e58b1c9ec98f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4506e58b1c9ec98f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4506e58b1c9ec98f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4506e58b1c9ec98f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4506e58b1c9ec98f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4506e58b1c9ec98f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4506e58b1c9ec98f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4506e58b1c9ec98f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4506e58b1c9ec98f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4506e58b1c9ec98f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4506e58b1c9ec98f)]
    fn rust_4506e58b1c9ec98f(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4506e58b1c9ec98f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4506e58b1c9ec98f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4506E58B1C9EC98F,
        GROUP_NAME,
        "count_rust_workspace_4506e58b1c9ec98f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4506e58b1c9ec98f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4506e58b1c9ec98f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4506e58b1c9ec98f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4506e58b1c9ec98f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4506e58b1c9ec98f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4506e58b1c9ec98f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4506e58b1c9ec98f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4506e58b1c9ec98f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4506e58b1c9ec98f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4506e58b1c9ec98f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4506e58b1c9ec98f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4506e58b1c9ec98f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4506e58b1c9ec98f)]
    fn reference_4506e58b1c9ec98f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4506e58b1c9ec98f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c30b678dde33248f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C30B678DDE33248F,
        GROUP_NAME,
        "count_javascript_prettier_ignore_attribute_s_c30b678dde33248f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c30b678dde33248f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c30b678dde33248f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c30b678dde33248f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c30b678dde33248f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c30b678dde33248f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c30b678dde33248f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c30b678dde33248f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c30b678dde33248f)]
    #[bench::space_run(args = (8usize), setup = setup_native_c30b678dde33248f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c30b678dde33248f)]
    #[bench::alternating(args = (10usize), setup = setup_native_c30b678dde33248f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c30b678dde33248f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c30b678dde33248f)]
    fn native_c30b678dde33248f(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c30b678dde33248f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c30b678dde33248f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C30B678DDE33248F,
        GROUP_NAME,
        "count_rust_prettier_ignore_attribute_s_c30b678dde33248f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c30b678dde33248f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c30b678dde33248f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c30b678dde33248f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c30b678dde33248f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c30b678dde33248f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c30b678dde33248f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c30b678dde33248f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c30b678dde33248f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c30b678dde33248f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c30b678dde33248f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c30b678dde33248f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c30b678dde33248f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c30b678dde33248f)]
    fn rust_c30b678dde33248f(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c30b678dde33248f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c30b678dde33248f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C30B678DDE33248F,
        GROUP_NAME,
        "count_rust_prettier_ignore_attribute_s_c30b678dde33248f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c30b678dde33248f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c30b678dde33248f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c30b678dde33248f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c30b678dde33248f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c30b678dde33248f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c30b678dde33248f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c30b678dde33248f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c30b678dde33248f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c30b678dde33248f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c30b678dde33248f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c30b678dde33248f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c30b678dde33248f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c30b678dde33248f)]
    fn reference_c30b678dde33248f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c30b678dde33248f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4a48fceb0a9e0fad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4A48FCEB0A9E0FAD,
        GROUP_NAME,
        "count_javascript_browserslist_4a48fceb0a9e0fad"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4a48fceb0a9e0fad)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4a48fceb0a9e0fad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4a48fceb0a9e0fad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4a48fceb0a9e0fad)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4a48fceb0a9e0fad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4a48fceb0a9e0fad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4a48fceb0a9e0fad)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4a48fceb0a9e0fad)]
    #[bench::space_run(args = (8usize), setup = setup_native_4a48fceb0a9e0fad)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4a48fceb0a9e0fad)]
    #[bench::alternating(args = (10usize), setup = setup_native_4a48fceb0a9e0fad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4a48fceb0a9e0fad)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4a48fceb0a9e0fad)]
    fn native_4a48fceb0a9e0fad(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4a48fceb0a9e0fad"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4a48fceb0a9e0fad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4A48FCEB0A9E0FAD,
        GROUP_NAME,
        "count_rust_browserslist_4a48fceb0a9e0fad"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4a48fceb0a9e0fad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4a48fceb0a9e0fad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4a48fceb0a9e0fad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4a48fceb0a9e0fad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4a48fceb0a9e0fad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4a48fceb0a9e0fad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4a48fceb0a9e0fad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4a48fceb0a9e0fad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4a48fceb0a9e0fad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4a48fceb0a9e0fad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4a48fceb0a9e0fad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4a48fceb0a9e0fad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4a48fceb0a9e0fad)]
    fn rust_4a48fceb0a9e0fad(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4a48fceb0a9e0fad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4a48fceb0a9e0fad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4A48FCEB0A9E0FAD,
        GROUP_NAME,
        "count_rust_browserslist_4a48fceb0a9e0fad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4a48fceb0a9e0fad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4a48fceb0a9e0fad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4a48fceb0a9e0fad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4a48fceb0a9e0fad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4a48fceb0a9e0fad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4a48fceb0a9e0fad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4a48fceb0a9e0fad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4a48fceb0a9e0fad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4a48fceb0a9e0fad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4a48fceb0a9e0fad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4a48fceb0a9e0fad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4a48fceb0a9e0fad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4a48fceb0a9e0fad)]
    fn reference_4a48fceb0a9e0fad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4a48fceb0a9e0fad"
        );
        std::hint::black_box(result)
    }
    fn setup_native_53b213fb31fdaf57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_53B213FB31FDAF57,
        GROUP_NAME,
        "count_javascript_alias_w_s_s_53b213fb31fdaf57"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_53b213fb31fdaf57)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_53b213fb31fdaf57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_53b213fb31fdaf57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_53b213fb31fdaf57)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_53b213fb31fdaf57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_53b213fb31fdaf57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_53b213fb31fdaf57)]
    #[bench::zero_run(args = (7usize), setup = setup_native_53b213fb31fdaf57)]
    #[bench::space_run(args = (8usize), setup = setup_native_53b213fb31fdaf57)]
    #[bench::newline_run(args = (9usize), setup = setup_native_53b213fb31fdaf57)]
    #[bench::alternating(args = (10usize), setup = setup_native_53b213fb31fdaf57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_53b213fb31fdaf57)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_53b213fb31fdaf57)]
    fn native_53b213fb31fdaf57(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_53b213fb31fdaf57"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_53b213fb31fdaf57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_53B213FB31FDAF57,
        GROUP_NAME,
        "count_rust_alias_w_s_s_53b213fb31fdaf57"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_53b213fb31fdaf57)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_53b213fb31fdaf57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_53b213fb31fdaf57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_53b213fb31fdaf57)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_53b213fb31fdaf57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_53b213fb31fdaf57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_53b213fb31fdaf57)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_53b213fb31fdaf57)]
    #[bench::space_run(args = (8usize), setup = setup_rust_53b213fb31fdaf57)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_53b213fb31fdaf57)]
    #[bench::alternating(args = (10usize), setup = setup_rust_53b213fb31fdaf57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_53b213fb31fdaf57)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_53b213fb31fdaf57)]
    fn rust_53b213fb31fdaf57(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_53b213fb31fdaf57"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_53b213fb31fdaf57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_53B213FB31FDAF57,
        GROUP_NAME,
        "count_rust_alias_w_s_s_53b213fb31fdaf57"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_53b213fb31fdaf57)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_53b213fb31fdaf57)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_53b213fb31fdaf57)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_53b213fb31fdaf57)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_53b213fb31fdaf57)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_53b213fb31fdaf57)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_53b213fb31fdaf57)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_53b213fb31fdaf57)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_53b213fb31fdaf57)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_53b213fb31fdaf57)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_53b213fb31fdaf57)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_53b213fb31fdaf57)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_53b213fb31fdaf57)]
    fn reference_53b213fb31fdaf57(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_53b213fb31fdaf57"
        );
        std::hint::black_box(result)
    }
    fn setup_native_69378dddced21f3a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_69378DDDCED21F3A,
        GROUP_NAME,
        "count_javascript_i18n_69378dddced21f3a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_69378dddced21f3a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_69378dddced21f3a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_69378dddced21f3a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_69378dddced21f3a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_69378dddced21f3a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_69378dddced21f3a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_69378dddced21f3a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_69378dddced21f3a)]
    #[bench::space_run(args = (8usize), setup = setup_native_69378dddced21f3a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_69378dddced21f3a)]
    #[bench::alternating(args = (10usize), setup = setup_native_69378dddced21f3a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_69378dddced21f3a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_69378dddced21f3a)]
    fn native_69378dddced21f3a(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_69378dddced21f3a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_69378dddced21f3a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_69378DDDCED21F3A, GROUP_NAME, "count_rust_i18n_69378dddced21f3a")]
    #[bench::empty(args = (0usize), setup = setup_rust_69378dddced21f3a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_69378dddced21f3a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_69378dddced21f3a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_69378dddced21f3a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_69378dddced21f3a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_69378dddced21f3a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_69378dddced21f3a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_69378dddced21f3a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_69378dddced21f3a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_69378dddced21f3a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_69378dddced21f3a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_69378dddced21f3a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_69378dddced21f3a)]
    fn rust_69378dddced21f3a(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_69378dddced21f3a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_69378dddced21f3a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_69378DDDCED21F3A,
        GROUP_NAME,
        "count_rust_i18n_69378dddced21f3a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_69378dddced21f3a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_69378dddced21f3a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_69378dddced21f3a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_69378dddced21f3a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_69378dddced21f3a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_69378dddced21f3a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_69378dddced21f3a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_69378dddced21f3a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_69378dddced21f3a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_69378dddced21f3a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_69378dddced21f3a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_69378dddced21f3a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_69378dddced21f3a)]
    fn reference_69378dddced21f3a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_69378dddced21f3a"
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
                criterion::BenchmarkId::new(NATIVE_E85C0154175188BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e85c0154175188bf(regime);
                    bencher.iter(|| native_e85c0154175188bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E85C0154175188BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e85c0154175188bf(regime);
                    bencher.iter(|| rust_e85c0154175188bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E85C0154175188BF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e85c0154175188bf(regime);
                    bencher.iter(|| reference_e85c0154175188bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_02FFCE960B286270.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_02ffce960b286270(regime);
                    bencher.iter(|| native_02ffce960b286270(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_02FFCE960B286270.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_02ffce960b286270(regime);
                    bencher.iter(|| rust_02ffce960b286270(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_02FFCE960B286270.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_02ffce960b286270(regime);
                    bencher.iter(|| reference_02ffce960b286270(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3CD7447B3486C0CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3cd7447b3486c0cc(regime);
                    bencher.iter(|| native_3cd7447b3486c0cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3CD7447B3486C0CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3cd7447b3486c0cc(regime);
                    bencher.iter(|| rust_3cd7447b3486c0cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3CD7447B3486C0CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3cd7447b3486c0cc(regime);
                    bencher.iter(|| reference_3cd7447b3486c0cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0A10856B9D17D073.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0a10856b9d17d073(regime);
                    bencher.iter(|| native_0a10856b9d17d073(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0A10856B9D17D073.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0a10856b9d17d073(regime);
                    bencher.iter(|| rust_0a10856b9d17d073(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0A10856B9D17D073.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0a10856b9d17d073(regime);
                    bencher.iter(|| reference_0a10856b9d17d073(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D40530F56CCA0763.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d40530f56cca0763(regime);
                    bencher.iter(|| native_d40530f56cca0763(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D40530F56CCA0763.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d40530f56cca0763(regime);
                    bencher.iter(|| rust_d40530f56cca0763(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D40530F56CCA0763.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d40530f56cca0763(regime);
                    bencher.iter(|| reference_d40530f56cca0763(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_80954BD7A5BE816F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_80954bd7a5be816f(regime);
                    bencher.iter(|| native_80954bd7a5be816f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_80954BD7A5BE816F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_80954bd7a5be816f(regime);
                    bencher.iter(|| rust_80954bd7a5be816f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_80954BD7A5BE816F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_80954bd7a5be816f(regime);
                    bencher.iter(|| reference_80954bd7a5be816f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FABE1F5DC8CFD0CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fabe1f5dc8cfd0cf(regime);
                    bencher.iter(|| native_fabe1f5dc8cfd0cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FABE1F5DC8CFD0CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fabe1f5dc8cfd0cf(regime);
                    bencher.iter(|| rust_fabe1f5dc8cfd0cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FABE1F5DC8CFD0CF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fabe1f5dc8cfd0cf(regime);
                    bencher.iter(|| reference_fabe1f5dc8cfd0cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F082DFA837BEF640.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f082dfa837bef640(regime);
                    bencher.iter(|| native_f082dfa837bef640(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F082DFA837BEF640.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f082dfa837bef640(regime);
                    bencher.iter(|| rust_f082dfa837bef640(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F082DFA837BEF640.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f082dfa837bef640(regime);
                    bencher.iter(|| reference_f082dfa837bef640(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7D7F82E51106F672.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7d7f82e51106f672(regime);
                    bencher.iter(|| native_7d7f82e51106f672(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7D7F82E51106F672.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7d7f82e51106f672(regime);
                    bencher.iter(|| rust_7d7f82e51106f672(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7D7F82E51106F672.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7d7f82e51106f672(regime);
                    bencher.iter(|| reference_7d7f82e51106f672(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2133825D127F5756.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2133825d127f5756(regime);
                    bencher.iter(|| rust_2133825d127f5756(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2133825D127F5756.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2133825d127f5756(regime);
                    bencher.iter(|| reference_2133825d127f5756(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5BD0954B6D990BB9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5bd0954b6d990bb9(regime);
                    bencher.iter(|| native_5bd0954b6d990bb9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5BD0954B6D990BB9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5bd0954b6d990bb9(regime);
                    bencher.iter(|| rust_5bd0954b6d990bb9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5BD0954B6D990BB9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5bd0954b6d990bb9(regime);
                    bencher.iter(|| reference_5bd0954b6d990bb9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6816ECF4F06635F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6816ecf4f06635f8(regime);
                    bencher.iter(|| native_6816ecf4f06635f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6816ECF4F06635F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6816ecf4f06635f8(regime);
                    bencher.iter(|| rust_6816ecf4f06635f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6816ECF4F06635F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6816ecf4f06635f8(regime);
                    bencher.iter(|| reference_6816ecf4f06635f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C933D91E757802A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c933d91e757802a5(regime);
                    bencher.iter(|| native_c933d91e757802a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C933D91E757802A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c933d91e757802a5(regime);
                    bencher.iter(|| rust_c933d91e757802a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C933D91E757802A5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c933d91e757802a5(regime);
                    bencher.iter(|| reference_c933d91e757802a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1379FA338C291CC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1379fa338c291cc5(regime);
                    bencher.iter(|| native_1379fa338c291cc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1379FA338C291CC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1379fa338c291cc5(regime);
                    bencher.iter(|| rust_1379fa338c291cc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1379FA338C291CC5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1379fa338c291cc5(regime);
                    bencher.iter(|| reference_1379fa338c291cc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3C1FAD195F41BC45.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3c1fad195f41bc45(regime);
                    bencher.iter(|| rust_3c1fad195f41bc45(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3C1FAD195F41BC45.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3c1fad195f41bc45(regime);
                    bencher.iter(|| reference_3c1fad195f41bc45(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D259A77A41D7F0AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d259a77a41d7f0ad(regime);
                    bencher.iter(|| native_d259a77a41d7f0ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D259A77A41D7F0AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d259a77a41d7f0ad(regime);
                    bencher.iter(|| rust_d259a77a41d7f0ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D259A77A41D7F0AD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d259a77a41d7f0ad(regime);
                    bencher.iter(|| reference_d259a77a41d7f0ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_20883DDE4FC850F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_20883dde4fc850f9(regime);
                    bencher.iter(|| native_20883dde4fc850f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_20883DDE4FC850F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_20883dde4fc850f9(regime);
                    bencher.iter(|| rust_20883dde4fc850f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_20883DDE4FC850F9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_20883dde4fc850f9(regime);
                    bencher.iter(|| reference_20883dde4fc850f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_10F3808B45723DFE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_10f3808b45723dfe(regime);
                    bencher.iter(|| native_10f3808b45723dfe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_10F3808B45723DFE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_10f3808b45723dfe(regime);
                    bencher.iter(|| rust_10f3808b45723dfe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_10F3808B45723DFE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_10f3808b45723dfe(regime);
                    bencher.iter(|| reference_10f3808b45723dfe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8116677A108333E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8116677a108333e5(regime);
                    bencher.iter(|| native_8116677a108333e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8116677A108333E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8116677a108333e5(regime);
                    bencher.iter(|| rust_8116677a108333e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8116677A108333E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8116677a108333e5(regime);
                    bencher.iter(|| reference_8116677a108333e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_817E1DA3EAE0D27D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_817e1da3eae0d27d(regime);
                    bencher.iter(|| native_817e1da3eae0d27d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_817E1DA3EAE0D27D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_817e1da3eae0d27d(regime);
                    bencher.iter(|| rust_817e1da3eae0d27d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_817E1DA3EAE0D27D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_817e1da3eae0d27d(regime);
                    bencher.iter(|| reference_817e1da3eae0d27d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E6F181C8C5A97720.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e6f181c8c5a97720(regime);
                    bencher.iter(|| native_e6f181c8c5a97720(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E6F181C8C5A97720.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e6f181c8c5a97720(regime);
                    bencher.iter(|| rust_e6f181c8c5a97720(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E6F181C8C5A97720.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e6f181c8c5a97720(regime);
                    bencher.iter(|| reference_e6f181c8c5a97720(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CA48AAD8205A098F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ca48aad8205a098f(regime);
                    bencher.iter(|| native_ca48aad8205a098f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CA48AAD8205A098F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ca48aad8205a098f(regime);
                    bencher.iter(|| rust_ca48aad8205a098f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA48AAD8205A098F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca48aad8205a098f(regime);
                    bencher.iter(|| reference_ca48aad8205a098f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_50F4A3B21B23A6C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_50f4a3b21b23a6c3(regime);
                    bencher.iter(|| rust_50f4a3b21b23a6c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_50F4A3B21B23A6C3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_50f4a3b21b23a6c3(regime);
                    bencher.iter(|| reference_50f4a3b21b23a6c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FD19390329503277.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fd19390329503277(regime);
                    bencher.iter(|| rust_fd19390329503277(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FD19390329503277.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fd19390329503277(regime);
                    bencher.iter(|| reference_fd19390329503277(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6B5AB5856C225183.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6b5ab5856c225183(regime);
                    bencher.iter(|| native_6b5ab5856c225183(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6B5AB5856C225183.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6b5ab5856c225183(regime);
                    bencher.iter(|| rust_6b5ab5856c225183(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6B5AB5856C225183.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6b5ab5856c225183(regime);
                    bencher.iter(|| reference_6b5ab5856c225183(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3394F2C68A6C06FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3394f2c68a6c06fc(regime);
                    bencher.iter(|| native_3394f2c68a6c06fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3394F2C68A6C06FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3394f2c68a6c06fc(regime);
                    bencher.iter(|| rust_3394f2c68a6c06fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3394F2C68A6C06FC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3394f2c68a6c06fc(regime);
                    bencher.iter(|| reference_3394f2c68a6c06fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4662D44242C67C87.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4662d44242c67c87(regime);
                    bencher.iter(|| native_4662d44242c67c87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4662D44242C67C87.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4662d44242c67c87(regime);
                    bencher.iter(|| rust_4662d44242c67c87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4662D44242C67C87.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4662d44242c67c87(regime);
                    bencher.iter(|| reference_4662d44242c67c87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4506E58B1C9EC98F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4506e58b1c9ec98f(regime);
                    bencher.iter(|| native_4506e58b1c9ec98f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4506E58B1C9EC98F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4506e58b1c9ec98f(regime);
                    bencher.iter(|| rust_4506e58b1c9ec98f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4506E58B1C9EC98F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4506e58b1c9ec98f(regime);
                    bencher.iter(|| reference_4506e58b1c9ec98f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C30B678DDE33248F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c30b678dde33248f(regime);
                    bencher.iter(|| native_c30b678dde33248f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C30B678DDE33248F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c30b678dde33248f(regime);
                    bencher.iter(|| rust_c30b678dde33248f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C30B678DDE33248F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c30b678dde33248f(regime);
                    bencher.iter(|| reference_c30b678dde33248f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4A48FCEB0A9E0FAD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4a48fceb0a9e0fad(regime);
                    bencher.iter(|| native_4a48fceb0a9e0fad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4A48FCEB0A9E0FAD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4a48fceb0a9e0fad(regime);
                    bencher.iter(|| rust_4a48fceb0a9e0fad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4A48FCEB0A9E0FAD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4a48fceb0a9e0fad(regime);
                    bencher.iter(|| reference_4a48fceb0a9e0fad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_53B213FB31FDAF57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_53b213fb31fdaf57(regime);
                    bencher.iter(|| native_53b213fb31fdaf57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_53B213FB31FDAF57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_53b213fb31fdaf57(regime);
                    bencher.iter(|| rust_53b213fb31fdaf57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_53B213FB31FDAF57.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_53b213fb31fdaf57(regime);
                    bencher.iter(|| reference_53b213fb31fdaf57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_69378DDDCED21F3A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_69378dddced21f3a(regime);
                    bencher.iter(|| native_69378dddced21f3a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_69378DDDCED21F3A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_69378dddced21f3a(regime);
                    bencher.iter(|| rust_69378dddced21f3a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_69378DDDCED21F3A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_69378dddced21f3a(regime);
                    bencher.iter(|| reference_69378dddced21f3a(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_E85C0154175188BF , RUST_E85C0154175188BF , REFERENCE_E85C0154175188BF , NATIVE_02FFCE960B286270 , RUST_02FFCE960B286270 , REFERENCE_02FFCE960B286270 , NATIVE_3CD7447B3486C0CC , RUST_3CD7447B3486C0CC , REFERENCE_3CD7447B3486C0CC , NATIVE_0A10856B9D17D073 , RUST_0A10856B9D17D073 , REFERENCE_0A10856B9D17D073 , NATIVE_D40530F56CCA0763 , RUST_D40530F56CCA0763 , REFERENCE_D40530F56CCA0763 , NATIVE_80954BD7A5BE816F , RUST_80954BD7A5BE816F , REFERENCE_80954BD7A5BE816F , NATIVE_FABE1F5DC8CFD0CF , RUST_FABE1F5DC8CFD0CF , REFERENCE_FABE1F5DC8CFD0CF , NATIVE_F082DFA837BEF640 , RUST_F082DFA837BEF640 , REFERENCE_F082DFA837BEF640 , NATIVE_7D7F82E51106F672 , RUST_7D7F82E51106F672 , REFERENCE_7D7F82E51106F672 , RUST_2133825D127F5756 , REFERENCE_2133825D127F5756 , NATIVE_5BD0954B6D990BB9 , RUST_5BD0954B6D990BB9 , REFERENCE_5BD0954B6D990BB9 , NATIVE_6816ECF4F06635F8 , RUST_6816ECF4F06635F8 , REFERENCE_6816ECF4F06635F8 , NATIVE_C933D91E757802A5 , RUST_C933D91E757802A5 , REFERENCE_C933D91E757802A5 , NATIVE_1379FA338C291CC5 , RUST_1379FA338C291CC5 , REFERENCE_1379FA338C291CC5 , RUST_3C1FAD195F41BC45 , REFERENCE_3C1FAD195F41BC45 , NATIVE_D259A77A41D7F0AD , RUST_D259A77A41D7F0AD , REFERENCE_D259A77A41D7F0AD , NATIVE_20883DDE4FC850F9 , RUST_20883DDE4FC850F9 , REFERENCE_20883DDE4FC850F9 , NATIVE_10F3808B45723DFE , RUST_10F3808B45723DFE , REFERENCE_10F3808B45723DFE , NATIVE_8116677A108333E5 , RUST_8116677A108333E5 , REFERENCE_8116677A108333E5 , NATIVE_817E1DA3EAE0D27D , RUST_817E1DA3EAE0D27D , REFERENCE_817E1DA3EAE0D27D , NATIVE_E6F181C8C5A97720 , RUST_E6F181C8C5A97720 , REFERENCE_E6F181C8C5A97720 , NATIVE_CA48AAD8205A098F , RUST_CA48AAD8205A098F , REFERENCE_CA48AAD8205A098F , RUST_50F4A3B21B23A6C3 , REFERENCE_50F4A3B21B23A6C3 , RUST_FD19390329503277 , REFERENCE_FD19390329503277 , NATIVE_6B5AB5856C225183 , RUST_6B5AB5856C225183 , REFERENCE_6B5AB5856C225183 , NATIVE_3394F2C68A6C06FC , RUST_3394F2C68A6C06FC , REFERENCE_3394F2C68A6C06FC , NATIVE_4662D44242C67C87 , RUST_4662D44242C67C87 , REFERENCE_4662D44242C67C87 , NATIVE_4506E58B1C9EC98F , RUST_4506E58B1C9EC98F , REFERENCE_4506E58B1C9EC98F , NATIVE_C30B678DDE33248F , RUST_C30B678DDE33248F , REFERENCE_C30B678DDE33248F , NATIVE_4A48FCEB0A9E0FAD , RUST_4A48FCEB0A9E0FAD , REFERENCE_4A48FCEB0A9E0FAD , NATIVE_53B213FB31FDAF57 , RUST_53B213FB31FDAF57 , REFERENCE_53B213FB31FDAF57 , NATIVE_69378DDDCED21F3A , RUST_69378DDDCED21F3A , REFERENCE_69378DDDCED21F3A] , } , } ,);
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
