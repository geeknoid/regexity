//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_alternation_ascii_anchored_000";
regexity::regex!(
    Native0,
    "(^[ \\t\\n\\r\\f]*|[ \\t\\n\\r\\f]*$)",
    dialect = JavaScript
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(^[ \\t\\n\\r\\f]*|[ \\t\\n\\r\\f]*$)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(\\?|&)raw(&|$)", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(\\?|&)raw(&|$)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(\\?|&)no-inline(&|$)", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(\\?|&)no-inline(&|$)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(\\?|&)inline(&|$)", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(\\?|&)inline(&|$)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(\\?|&)url(&|$)", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(\\?|&)url(&|$)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(\\?|&)direct=?(?:&|$)", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(\\?|&)direct=?(?:&|$)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "(\\?|&)import=?(?:&|$)", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(\\?|&)import=?(?:&|$)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(\\?|&)url(?:&|$)", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(\\?|&)url(?:&|$)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(\\?|&)raw(?:&|$)", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(\\?|&)raw(?:&|$)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "(\\r?\\n|^) *\\* ?", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "(\\r?\\n|^) *\\* ?", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "(^|\\/)node_modules(\\/|$)", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "(^|\\/)node_modules(\\/|$)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "(^|\\/)node_modules\\/", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "(^|\\/)node_modules\\/", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "(^|\\/)\\.dev\\/null$", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "(^|\\/)\\.dev\\/null$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "(^|\\\\|\\/)((\\.|%2e)(\\.|%2e)?|(n|%6e|%4e)(o|%6f|%4f)(d|%64|%44)(e|%65|%45)(_|%5f)(m|%6d|%4d)(o|%6f|%4f)(d|%64|%44)(u|%75|%55)(l|%6c|%4c)(e|%65|%45)(s|%73|%53))(\\\\|\\/|$)",
    dialect = JavaScript
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "(^|\\\\|\\/)((\\.|%2e)(\\.|%2e)?|(n|%6e|%4e)(o|%6f|%4f)(d|%64|%44)(e|%65|%45)(_|%5f)(m|%6d|%4d)(o|%6f|%4f)(d|%64|%44)(u|%75|%55)(l|%6c|%4c)(e|%65|%45)(s|%73|%53))(\\\\|\\/|$)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "(Once|Passive|Capture)$", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "(Once|Passive|Capture)$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^(((http|ws)s?)|ftp|\\*):\\/\\/",
    dialect = JavaScript
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^(((http|ws)s?)|ftp|\\*):\\/\\/", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^(https?|wss?):\\/\\/", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^(https?|wss?):\\/\\/", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^(rgba?|hsla?|hwb|color|(ok)?(lab|lch)|light-dark|color-mix|--alpha)\\(",
    dialect = JavaScript
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^(rgba?|hsla?|hwb|color|(ok)?(lab|lch)|light-dark|color-mix|--alpha)\\(",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^(https?:|git@github)", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^(https?:|git@github)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^(\\.{1,2}|~)\\/", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^(\\.{1,2}|~)\\/", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^(\\/|\\.{1,2}(\\/|$))", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^(\\/|\\.{1,2}(\\/|$))", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^(true|false)$", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^(true|false)$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^(http|ws)$", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^(http|ws)$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^(y|yes)$", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^(y|yes)$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^(global|esm-browser)(-runtime)?",
    dialect = JavaScript
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^(global|esm-browser)(-runtime)?", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^(astro|create-astro)@", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^(astro|create-astro)@", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^(http|ws)s$", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^(http|ws)s$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^(~\\/|\\.\\/|\\/)", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^(~\\/|\\.\\/|\\/)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^(~|\\.\\/|\\/)", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^(~|\\.\\/|\\/)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "^(linux|darwin|win32)-(x64|arm64)(?:-(musl))?$",
    dialect = JavaScript
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "^(linux|darwin|win32)-(x64|arm64)(?:-(musl))?$",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "^(_module|_compilation|_compiler) in NormalModuleLoaderContext ",
    dialect = JavaScript
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "^(_module|_compilation|_compiler) in NormalModuleLoaderContext ",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^(int|uint|ivec|uvec)", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^(int|uint|ivec|uvec)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2892usize,
        id: "5b85c336ed245f7e",
        pattern: "(^[ \\t\\n\\r\\f]*|[ \\t\\n\\r\\f]*$)",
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
        index: 2649usize,
        id: "0708d84992ccc818",
        pattern: "(\\?|&)raw(&|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/config/defaults.js",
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
        index: 2647usize,
        id: "82df0a9a7a0b1d33",
        pattern: "(\\?|&)no-inline(&|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/config/defaults.js",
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
        index: 2646usize,
        id: "c2cb609d50b11e07",
        pattern: "(\\?|&)inline(&|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/config/defaults.js",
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
        index: 2651usize,
        id: "ff16b458158e04a9",
        pattern: "(\\?|&)url(&|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/config/defaults.js",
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
        index: 2644usize,
        id: "63d0a73f96cdbdda",
        pattern: "(\\?|&)direct=?(?:&|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/utils.ts",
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
        index: 2645usize,
        id: "805fb5ea61289652",
        pattern: "(\\?|&)import=?(?:&|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/utils.ts",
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
        index: 2652usize,
        id: "2cd3f50e0a7c3418",
        pattern: "(\\?|&)url(?:&|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/utils.ts",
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
        index: 2650usize,
        id: "2fa9f8d695a317cd",
        pattern: "(\\?|&)raw(?:&|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/utils.ts",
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
        index: 2812usize,
        id: "546e013074fb0b00",
        pattern: "(\\r?\\n|^) *\\* ?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-docblock/src/index.ts",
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
        index: 2961usize,
        id: "0605ec8e6eb27bed",
        pattern: "(^|\\/)node_modules(\\/|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/arborist/lib/shrinkwrap.js",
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
        index: 2962usize,
        id: "91cecbd9ca4855b8",
        pattern: "(^|\\/)node_modules\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/arborist/lib/shrinkwrap.js",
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
        index: 2960usize,
        id: "bf66752f131d32c8",
        pattern: "(^|\\/)\\.dev\\/null$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/arborist/lib/patch.js",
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
        index: 2968usize,
        id: "7451c19f5e76150d",
        pattern: "(^|\\\\|\\/)((\\.|%2e)(\\.|%2e)?|(n|%6e|%4e)(o|%6f|%4f)(d|%64|%44)(e|%65|%45)(_|%5f)(m|%6d|%4d)(o|%6f|%4f)(d|%64|%44)(u|%75|%55)(l|%6c|%4c)(e|%65|%45)(s|%73|%53))(\\\\|\\/|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/.pnp.loader.mjs",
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
        index: 2070usize,
        id: "f6857d638b0e9e00",
        pattern: "(Once|Passive|Capture)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/runtime-dom/src/modules/events.ts",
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
        index: 8757usize,
        id: "9189d336b47f3746",
        pattern: "^(((http|ws)s?)|ftp|\\*):\\/\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/parcel-bundler/parcel/blob/59484858a1a0bcbb71f74088956bb437a2db6505/packages/packagers/webextension/src/WebExtensionPackager.js",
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
        index: 10183usize,
        id: "dca116bb661e31a8",
        pattern: "^(https?|wss?):\\/\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/socketio/socket.io/blob/ae7fb46e08c5ed964b4a1ea8b1703e816511598e/packages/socket.io-client/lib/url.ts",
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
        index: 10250usize,
        id: "3a8b195999a5c7d8",
        pattern: "^(rgba?|hsla?|hwb|color|(ok)?(lab|lch)|light-dark|color-mix|--alpha)\\(",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/tailwindcss/src/utils/is-color.ts",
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
        index: 10181usize,
        id: "f6e3bfb1e8825413",
        pattern: "^(https?:|git@github)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-essentials/sources/commands/add.ts",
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
        index: 9902usize,
        id: "220f1868e973d10a",
        pattern: "^(\\.{1,2}|~)\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-core/sources/miscUtils.ts",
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
        index: 9907usize,
        id: "08467744878e47c0",
        pattern: "^(\\/|\\.{1,2}(\\/|$))",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-pnp/sources/loader/makeApi.ts",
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
        index: 10271usize,
        id: "9b68f4b14d67c999",
        pattern: "^(true|false)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/tools/cli-client/minimist.ts",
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
        index: 10195usize,
        id: "bbe4d6cbf23e3382",
        pattern: "^(http|ws)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/socketio/socket.io/blob/ae7fb46e08c5ed964b4a1ea8b1703e816511598e/packages/socket.io-client/lib/url.ts",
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
        index: 10285usize,
        id: "f52a460e7c5ffa4c",
        pattern: "^(y|yes)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/playgrounds/sandbox/scripts/download.js",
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
        index: 10152usize,
        id: "362fc90f1a377e42",
        pattern: "^(global|esm-browser)(-runtime)?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/rollup.config.js",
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
        index: 10105usize,
        id: "8537c009d318b0c1",
        pattern: "^(astro|create-astro)@",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/create-astro/src/actions/context.ts",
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
        index: 10196usize,
        id: "82ebc48c9ebc5675",
        pattern: "^(http|ws)s$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/socketio/socket.io/blob/ae7fb46e08c5ed964b4a1ea8b1703e816511598e/packages/socket.io-client/lib/url.ts",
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
        index: 10286usize,
        id: "75e790c2185c8c75",
        pattern: "^(~\\/|\\.\\/|\\/)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/parcel-bundler/parcel/blob/59484858a1a0bcbb71f74088956bb437a2db6505/packages/core/utils/src/parseCSSImport.js",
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
        index: 10287usize,
        id: "ca9173a4ee43e6a6",
        pattern: "^(~|\\.\\/|\\/)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/parcel-bundler/parcel/blob/59484858a1a0bcbb71f74088956bb437a2db6505/packages/core/utils/src/parseCSSImport.js",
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
        index: 10223usize,
        id: "893fa7ae3c17df9c",
        pattern: "^(linux|darwin|win32)-(x64|arm64)(?:-(musl))?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/releasing/commands/src/pack-app/packApp.ts",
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
        index: 10094usize,
        id: "ffe3bf650adfa1bb",
        pattern: "^(_module|_compilation|_compiler) in NormalModuleLoaderContext ",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/generate-types-config.js",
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
        index: 10206usize,
        id: "4212cfc134b27d91",
        pattern: "^(int|uint|ivec|uvec)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/renderers/webgpu/nodes/WGSLNodeBuilder.js",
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
    fn setup_rust_5b85c336ed245f7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5B85C336ED245F7E,
        GROUP_NAME,
        "count_rust_t_n_r_f_5b85c336ed245f7e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5b85c336ed245f7e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5b85c336ed245f7e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5b85c336ed245f7e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5b85c336ed245f7e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5b85c336ed245f7e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5b85c336ed245f7e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5b85c336ed245f7e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5b85c336ed245f7e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5b85c336ed245f7e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5b85c336ed245f7e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5b85c336ed245f7e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5b85c336ed245f7e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5b85c336ed245f7e)]
    fn rust_5b85c336ed245f7e(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5b85c336ed245f7e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5b85c336ed245f7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5B85C336ED245F7E,
        GROUP_NAME,
        "count_rust_t_n_r_f_5b85c336ed245f7e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5b85c336ed245f7e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5b85c336ed245f7e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5b85c336ed245f7e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5b85c336ed245f7e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5b85c336ed245f7e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5b85c336ed245f7e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5b85c336ed245f7e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5b85c336ed245f7e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5b85c336ed245f7e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5b85c336ed245f7e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5b85c336ed245f7e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5b85c336ed245f7e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5b85c336ed245f7e)]
    fn reference_5b85c336ed245f7e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5b85c336ed245f7e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0708d84992ccc818(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0708D84992CCC818, GROUP_NAME, "count_rust_raw_0708d84992ccc818")]
    #[bench::empty(args = (0usize), setup = setup_rust_0708d84992ccc818)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0708d84992ccc818)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0708d84992ccc818)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0708d84992ccc818)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0708d84992ccc818)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0708d84992ccc818)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0708d84992ccc818)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0708d84992ccc818)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0708d84992ccc818)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0708d84992ccc818)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0708d84992ccc818)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0708d84992ccc818)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0708d84992ccc818)]
    fn rust_0708d84992ccc818(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0708d84992ccc818"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0708d84992ccc818(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0708D84992CCC818,
        GROUP_NAME,
        "count_rust_raw_0708d84992ccc818"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0708d84992ccc818)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0708d84992ccc818)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0708d84992ccc818)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0708d84992ccc818)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0708d84992ccc818)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0708d84992ccc818)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0708d84992ccc818)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0708d84992ccc818)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0708d84992ccc818)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0708d84992ccc818)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0708d84992ccc818)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0708d84992ccc818)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0708d84992ccc818)]
    fn reference_0708d84992ccc818(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0708d84992ccc818"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_82df0a9a7a0b1d33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_82DF0A9A7A0B1D33,
        GROUP_NAME,
        "count_rust_no_inline_82df0a9a7a0b1d33"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_82df0a9a7a0b1d33)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_82df0a9a7a0b1d33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_82df0a9a7a0b1d33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_82df0a9a7a0b1d33)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_82df0a9a7a0b1d33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_82df0a9a7a0b1d33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_82df0a9a7a0b1d33)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_82df0a9a7a0b1d33)]
    #[bench::space_run(args = (8usize), setup = setup_rust_82df0a9a7a0b1d33)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_82df0a9a7a0b1d33)]
    #[bench::alternating(args = (10usize), setup = setup_rust_82df0a9a7a0b1d33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_82df0a9a7a0b1d33)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_82df0a9a7a0b1d33)]
    fn rust_82df0a9a7a0b1d33(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_82df0a9a7a0b1d33"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_82df0a9a7a0b1d33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_82DF0A9A7A0B1D33,
        GROUP_NAME,
        "count_rust_no_inline_82df0a9a7a0b1d33"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_82df0a9a7a0b1d33)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_82df0a9a7a0b1d33)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_82df0a9a7a0b1d33)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_82df0a9a7a0b1d33)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_82df0a9a7a0b1d33)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_82df0a9a7a0b1d33)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_82df0a9a7a0b1d33)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_82df0a9a7a0b1d33)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_82df0a9a7a0b1d33)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_82df0a9a7a0b1d33)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_82df0a9a7a0b1d33)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_82df0a9a7a0b1d33)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_82df0a9a7a0b1d33)]
    fn reference_82df0a9a7a0b1d33(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_82df0a9a7a0b1d33"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c2cb609d50b11e07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C2CB609D50B11E07,
        GROUP_NAME,
        "count_rust_inline_c2cb609d50b11e07"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c2cb609d50b11e07)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c2cb609d50b11e07)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c2cb609d50b11e07)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c2cb609d50b11e07)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c2cb609d50b11e07)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c2cb609d50b11e07)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c2cb609d50b11e07)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c2cb609d50b11e07)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c2cb609d50b11e07)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c2cb609d50b11e07)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c2cb609d50b11e07)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c2cb609d50b11e07)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c2cb609d50b11e07)]
    fn rust_c2cb609d50b11e07(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c2cb609d50b11e07"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c2cb609d50b11e07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C2CB609D50B11E07,
        GROUP_NAME,
        "count_rust_inline_c2cb609d50b11e07"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c2cb609d50b11e07)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c2cb609d50b11e07)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c2cb609d50b11e07)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c2cb609d50b11e07)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c2cb609d50b11e07)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c2cb609d50b11e07)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c2cb609d50b11e07)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c2cb609d50b11e07)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c2cb609d50b11e07)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c2cb609d50b11e07)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c2cb609d50b11e07)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c2cb609d50b11e07)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c2cb609d50b11e07)]
    fn reference_c2cb609d50b11e07(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c2cb609d50b11e07"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ff16b458158e04a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FF16B458158E04A9, GROUP_NAME, "count_rust_url_ff16b458158e04a9")]
    #[bench::empty(args = (0usize), setup = setup_rust_ff16b458158e04a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ff16b458158e04a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ff16b458158e04a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ff16b458158e04a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ff16b458158e04a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ff16b458158e04a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ff16b458158e04a9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ff16b458158e04a9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ff16b458158e04a9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ff16b458158e04a9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ff16b458158e04a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ff16b458158e04a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ff16b458158e04a9)]
    fn rust_ff16b458158e04a9(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ff16b458158e04a9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ff16b458158e04a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FF16B458158E04A9,
        GROUP_NAME,
        "count_rust_url_ff16b458158e04a9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ff16b458158e04a9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ff16b458158e04a9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ff16b458158e04a9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ff16b458158e04a9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ff16b458158e04a9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ff16b458158e04a9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ff16b458158e04a9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ff16b458158e04a9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ff16b458158e04a9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ff16b458158e04a9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ff16b458158e04a9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ff16b458158e04a9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ff16b458158e04a9)]
    fn reference_ff16b458158e04a9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ff16b458158e04a9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_63d0a73f96cdbdda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_63D0A73F96CDBDDA,
        GROUP_NAME,
        "count_rust_direct_63d0a73f96cdbdda"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_63d0a73f96cdbdda)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_63d0a73f96cdbdda)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_63d0a73f96cdbdda)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_63d0a73f96cdbdda)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_63d0a73f96cdbdda)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_63d0a73f96cdbdda)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_63d0a73f96cdbdda)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_63d0a73f96cdbdda)]
    #[bench::space_run(args = (8usize), setup = setup_rust_63d0a73f96cdbdda)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_63d0a73f96cdbdda)]
    #[bench::alternating(args = (10usize), setup = setup_rust_63d0a73f96cdbdda)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_63d0a73f96cdbdda)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_63d0a73f96cdbdda)]
    fn rust_63d0a73f96cdbdda(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_63d0a73f96cdbdda"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_63d0a73f96cdbdda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_63D0A73F96CDBDDA,
        GROUP_NAME,
        "count_rust_direct_63d0a73f96cdbdda"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_63d0a73f96cdbdda)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_63d0a73f96cdbdda)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_63d0a73f96cdbdda)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_63d0a73f96cdbdda)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_63d0a73f96cdbdda)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_63d0a73f96cdbdda)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_63d0a73f96cdbdda)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_63d0a73f96cdbdda)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_63d0a73f96cdbdda)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_63d0a73f96cdbdda)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_63d0a73f96cdbdda)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_63d0a73f96cdbdda)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_63d0a73f96cdbdda)]
    fn reference_63d0a73f96cdbdda(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_63d0a73f96cdbdda"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_805fb5ea61289652(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_805FB5EA61289652,
        GROUP_NAME,
        "count_rust_import_805fb5ea61289652"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_805fb5ea61289652)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_805fb5ea61289652)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_805fb5ea61289652)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_805fb5ea61289652)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_805fb5ea61289652)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_805fb5ea61289652)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_805fb5ea61289652)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_805fb5ea61289652)]
    #[bench::space_run(args = (8usize), setup = setup_rust_805fb5ea61289652)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_805fb5ea61289652)]
    #[bench::alternating(args = (10usize), setup = setup_rust_805fb5ea61289652)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_805fb5ea61289652)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_805fb5ea61289652)]
    fn rust_805fb5ea61289652(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_805fb5ea61289652"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_805fb5ea61289652(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_805FB5EA61289652,
        GROUP_NAME,
        "count_rust_import_805fb5ea61289652"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_805fb5ea61289652)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_805fb5ea61289652)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_805fb5ea61289652)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_805fb5ea61289652)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_805fb5ea61289652)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_805fb5ea61289652)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_805fb5ea61289652)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_805fb5ea61289652)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_805fb5ea61289652)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_805fb5ea61289652)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_805fb5ea61289652)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_805fb5ea61289652)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_805fb5ea61289652)]
    fn reference_805fb5ea61289652(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_805fb5ea61289652"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2cd3f50e0a7c3418(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2CD3F50E0A7C3418, GROUP_NAME, "count_rust_url_2cd3f50e0a7c3418")]
    #[bench::empty(args = (0usize), setup = setup_rust_2cd3f50e0a7c3418)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2cd3f50e0a7c3418)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2cd3f50e0a7c3418)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2cd3f50e0a7c3418)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2cd3f50e0a7c3418)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2cd3f50e0a7c3418)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2cd3f50e0a7c3418)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2cd3f50e0a7c3418)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2cd3f50e0a7c3418)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2cd3f50e0a7c3418)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2cd3f50e0a7c3418)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2cd3f50e0a7c3418)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2cd3f50e0a7c3418)]
    fn rust_2cd3f50e0a7c3418(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2cd3f50e0a7c3418"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2cd3f50e0a7c3418(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2CD3F50E0A7C3418,
        GROUP_NAME,
        "count_rust_url_2cd3f50e0a7c3418"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2cd3f50e0a7c3418)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2cd3f50e0a7c3418)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2cd3f50e0a7c3418)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2cd3f50e0a7c3418)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2cd3f50e0a7c3418)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2cd3f50e0a7c3418)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2cd3f50e0a7c3418)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2cd3f50e0a7c3418)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2cd3f50e0a7c3418)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2cd3f50e0a7c3418)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2cd3f50e0a7c3418)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2cd3f50e0a7c3418)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2cd3f50e0a7c3418)]
    fn reference_2cd3f50e0a7c3418(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2cd3f50e0a7c3418"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2fa9f8d695a317cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2FA9F8D695A317CD, GROUP_NAME, "count_rust_raw_2fa9f8d695a317cd")]
    #[bench::empty(args = (0usize), setup = setup_rust_2fa9f8d695a317cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2fa9f8d695a317cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2fa9f8d695a317cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2fa9f8d695a317cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2fa9f8d695a317cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2fa9f8d695a317cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2fa9f8d695a317cd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2fa9f8d695a317cd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2fa9f8d695a317cd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2fa9f8d695a317cd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2fa9f8d695a317cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2fa9f8d695a317cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2fa9f8d695a317cd)]
    fn rust_2fa9f8d695a317cd(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2fa9f8d695a317cd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2fa9f8d695a317cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2FA9F8D695A317CD,
        GROUP_NAME,
        "count_rust_raw_2fa9f8d695a317cd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2fa9f8d695a317cd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2fa9f8d695a317cd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2fa9f8d695a317cd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2fa9f8d695a317cd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2fa9f8d695a317cd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2fa9f8d695a317cd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2fa9f8d695a317cd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2fa9f8d695a317cd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2fa9f8d695a317cd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2fa9f8d695a317cd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2fa9f8d695a317cd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2fa9f8d695a317cd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2fa9f8d695a317cd)]
    fn reference_2fa9f8d695a317cd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2fa9f8d695a317cd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_546e013074fb0b00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_546E013074FB0B00, GROUP_NAME, "count_rust_r_n_546e013074fb0b00")]
    #[bench::empty(args = (0usize), setup = setup_rust_546e013074fb0b00)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_546e013074fb0b00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_546e013074fb0b00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_546e013074fb0b00)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_546e013074fb0b00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_546e013074fb0b00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_546e013074fb0b00)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_546e013074fb0b00)]
    #[bench::space_run(args = (8usize), setup = setup_rust_546e013074fb0b00)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_546e013074fb0b00)]
    #[bench::alternating(args = (10usize), setup = setup_rust_546e013074fb0b00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_546e013074fb0b00)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_546e013074fb0b00)]
    fn rust_546e013074fb0b00(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_546e013074fb0b00"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_546e013074fb0b00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_546E013074FB0B00,
        GROUP_NAME,
        "count_rust_r_n_546e013074fb0b00"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_546e013074fb0b00)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_546e013074fb0b00)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_546e013074fb0b00)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_546e013074fb0b00)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_546e013074fb0b00)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_546e013074fb0b00)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_546e013074fb0b00)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_546e013074fb0b00)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_546e013074fb0b00)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_546e013074fb0b00)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_546e013074fb0b00)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_546e013074fb0b00)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_546e013074fb0b00)]
    fn reference_546e013074fb0b00(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_546e013074fb0b00"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0605ec8e6eb27bed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0605EC8E6EB27BED,
        GROUP_NAME,
        "count_rust_node_modules_0605ec8e6eb27bed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0605ec8e6eb27bed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0605ec8e6eb27bed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0605ec8e6eb27bed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0605ec8e6eb27bed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0605ec8e6eb27bed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0605ec8e6eb27bed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0605ec8e6eb27bed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0605ec8e6eb27bed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0605ec8e6eb27bed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0605ec8e6eb27bed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0605ec8e6eb27bed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0605ec8e6eb27bed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0605ec8e6eb27bed)]
    fn rust_0605ec8e6eb27bed(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0605ec8e6eb27bed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0605ec8e6eb27bed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0605EC8E6EB27BED,
        GROUP_NAME,
        "count_rust_node_modules_0605ec8e6eb27bed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0605ec8e6eb27bed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0605ec8e6eb27bed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0605ec8e6eb27bed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0605ec8e6eb27bed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0605ec8e6eb27bed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0605ec8e6eb27bed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0605ec8e6eb27bed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0605ec8e6eb27bed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0605ec8e6eb27bed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0605ec8e6eb27bed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0605ec8e6eb27bed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0605ec8e6eb27bed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0605ec8e6eb27bed)]
    fn reference_0605ec8e6eb27bed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0605ec8e6eb27bed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_91cecbd9ca4855b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_91CECBD9CA4855B8,
        GROUP_NAME,
        "count_rust_node_modules_91cecbd9ca4855b8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_91cecbd9ca4855b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_91cecbd9ca4855b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_91cecbd9ca4855b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_91cecbd9ca4855b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_91cecbd9ca4855b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_91cecbd9ca4855b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_91cecbd9ca4855b8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_91cecbd9ca4855b8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_91cecbd9ca4855b8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_91cecbd9ca4855b8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_91cecbd9ca4855b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_91cecbd9ca4855b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_91cecbd9ca4855b8)]
    fn rust_91cecbd9ca4855b8(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_91cecbd9ca4855b8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_91cecbd9ca4855b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_91CECBD9CA4855B8,
        GROUP_NAME,
        "count_rust_node_modules_91cecbd9ca4855b8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_91cecbd9ca4855b8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_91cecbd9ca4855b8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_91cecbd9ca4855b8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_91cecbd9ca4855b8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_91cecbd9ca4855b8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_91cecbd9ca4855b8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_91cecbd9ca4855b8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_91cecbd9ca4855b8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_91cecbd9ca4855b8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_91cecbd9ca4855b8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_91cecbd9ca4855b8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_91cecbd9ca4855b8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_91cecbd9ca4855b8)]
    fn reference_91cecbd9ca4855b8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_91cecbd9ca4855b8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bf66752f131d32c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BF66752F131D32C8,
        GROUP_NAME,
        "count_rust_dev_null_bf66752f131d32c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bf66752f131d32c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bf66752f131d32c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bf66752f131d32c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bf66752f131d32c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bf66752f131d32c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bf66752f131d32c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bf66752f131d32c8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bf66752f131d32c8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bf66752f131d32c8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bf66752f131d32c8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bf66752f131d32c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bf66752f131d32c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bf66752f131d32c8)]
    fn rust_bf66752f131d32c8(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bf66752f131d32c8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bf66752f131d32c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BF66752F131D32C8,
        GROUP_NAME,
        "count_rust_dev_null_bf66752f131d32c8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bf66752f131d32c8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bf66752f131d32c8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bf66752f131d32c8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bf66752f131d32c8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bf66752f131d32c8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bf66752f131d32c8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bf66752f131d32c8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bf66752f131d32c8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bf66752f131d32c8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bf66752f131d32c8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bf66752f131d32c8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bf66752f131d32c8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bf66752f131d32c8)]
    fn reference_bf66752f131d32c8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bf66752f131d32c8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7451c19f5e76150d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7451C19F5E76150D,
        GROUP_NAME,
        "count_rust_2e_2e_n_6e_7451c19f5e76150d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7451c19f5e76150d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7451c19f5e76150d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7451c19f5e76150d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7451c19f5e76150d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7451c19f5e76150d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7451c19f5e76150d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7451c19f5e76150d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7451c19f5e76150d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7451c19f5e76150d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7451c19f5e76150d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7451c19f5e76150d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7451c19f5e76150d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7451c19f5e76150d)]
    fn rust_7451c19f5e76150d(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7451c19f5e76150d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7451c19f5e76150d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7451C19F5E76150D,
        GROUP_NAME,
        "count_rust_2e_2e_n_6e_7451c19f5e76150d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7451c19f5e76150d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7451c19f5e76150d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7451c19f5e76150d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7451c19f5e76150d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7451c19f5e76150d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7451c19f5e76150d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7451c19f5e76150d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7451c19f5e76150d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7451c19f5e76150d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7451c19f5e76150d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7451c19f5e76150d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7451c19f5e76150d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7451c19f5e76150d)]
    fn reference_7451c19f5e76150d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7451c19f5e76150d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f6857d638b0e9e00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F6857D638B0E9E00,
        GROUP_NAME,
        "count_rust_once_passive_capture_f6857d638b0e9e00"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f6857d638b0e9e00)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f6857d638b0e9e00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f6857d638b0e9e00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f6857d638b0e9e00)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f6857d638b0e9e00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f6857d638b0e9e00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f6857d638b0e9e00)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f6857d638b0e9e00)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f6857d638b0e9e00)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f6857d638b0e9e00)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f6857d638b0e9e00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f6857d638b0e9e00)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f6857d638b0e9e00)]
    fn rust_f6857d638b0e9e00(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f6857d638b0e9e00"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f6857d638b0e9e00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F6857D638B0E9E00,
        GROUP_NAME,
        "count_rust_once_passive_capture_f6857d638b0e9e00"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f6857d638b0e9e00)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f6857d638b0e9e00)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f6857d638b0e9e00)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f6857d638b0e9e00)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f6857d638b0e9e00)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f6857d638b0e9e00)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f6857d638b0e9e00)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f6857d638b0e9e00)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f6857d638b0e9e00)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f6857d638b0e9e00)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f6857d638b0e9e00)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f6857d638b0e9e00)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f6857d638b0e9e00)]
    fn reference_f6857d638b0e9e00(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f6857d638b0e9e00"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9189d336b47f3746(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9189D336B47F3746,
        GROUP_NAME,
        "count_rust_http_ws_s_ftp_9189d336b47f3746"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9189d336b47f3746)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9189d336b47f3746)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9189d336b47f3746)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9189d336b47f3746)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9189d336b47f3746)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9189d336b47f3746)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9189d336b47f3746)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9189d336b47f3746)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9189d336b47f3746)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9189d336b47f3746)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9189d336b47f3746)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9189d336b47f3746)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9189d336b47f3746)]
    fn rust_9189d336b47f3746(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9189d336b47f3746"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9189d336b47f3746(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9189D336B47F3746,
        GROUP_NAME,
        "count_rust_http_ws_s_ftp_9189d336b47f3746"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9189d336b47f3746)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9189d336b47f3746)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9189d336b47f3746)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9189d336b47f3746)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9189d336b47f3746)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9189d336b47f3746)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9189d336b47f3746)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9189d336b47f3746)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9189d336b47f3746)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9189d336b47f3746)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9189d336b47f3746)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9189d336b47f3746)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9189d336b47f3746)]
    fn reference_9189d336b47f3746(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9189d336b47f3746"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dca116bb661e31a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DCA116BB661E31A8,
        GROUP_NAME,
        "count_rust_https_wss_dca116bb661e31a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dca116bb661e31a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dca116bb661e31a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dca116bb661e31a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dca116bb661e31a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dca116bb661e31a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dca116bb661e31a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dca116bb661e31a8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dca116bb661e31a8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dca116bb661e31a8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dca116bb661e31a8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dca116bb661e31a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dca116bb661e31a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dca116bb661e31a8)]
    fn rust_dca116bb661e31a8(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dca116bb661e31a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dca116bb661e31a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DCA116BB661E31A8,
        GROUP_NAME,
        "count_rust_https_wss_dca116bb661e31a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dca116bb661e31a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dca116bb661e31a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dca116bb661e31a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dca116bb661e31a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dca116bb661e31a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dca116bb661e31a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dca116bb661e31a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dca116bb661e31a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dca116bb661e31a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dca116bb661e31a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dca116bb661e31a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dca116bb661e31a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dca116bb661e31a8)]
    fn reference_dca116bb661e31a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dca116bb661e31a8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3a8b195999a5c7d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3A8B195999A5C7D8,
        GROUP_NAME,
        "count_rust_rgba_hsla_hwb_color_3a8b195999a5c7d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3a8b195999a5c7d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3a8b195999a5c7d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3a8b195999a5c7d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3a8b195999a5c7d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3a8b195999a5c7d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3a8b195999a5c7d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3a8b195999a5c7d8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3a8b195999a5c7d8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3a8b195999a5c7d8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3a8b195999a5c7d8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3a8b195999a5c7d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3a8b195999a5c7d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3a8b195999a5c7d8)]
    fn rust_3a8b195999a5c7d8(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3a8b195999a5c7d8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3a8b195999a5c7d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3A8B195999A5C7D8,
        GROUP_NAME,
        "count_rust_rgba_hsla_hwb_color_3a8b195999a5c7d8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3a8b195999a5c7d8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3a8b195999a5c7d8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3a8b195999a5c7d8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3a8b195999a5c7d8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3a8b195999a5c7d8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3a8b195999a5c7d8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3a8b195999a5c7d8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3a8b195999a5c7d8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3a8b195999a5c7d8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3a8b195999a5c7d8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3a8b195999a5c7d8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3a8b195999a5c7d8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3a8b195999a5c7d8)]
    fn reference_3a8b195999a5c7d8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3a8b195999a5c7d8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f6e3bfb1e8825413(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F6E3BFB1E8825413,
        GROUP_NAME,
        "count_rust_https_git_github_f6e3bfb1e8825413"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f6e3bfb1e8825413)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f6e3bfb1e8825413)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f6e3bfb1e8825413)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f6e3bfb1e8825413)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f6e3bfb1e8825413)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f6e3bfb1e8825413)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f6e3bfb1e8825413)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f6e3bfb1e8825413)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f6e3bfb1e8825413)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f6e3bfb1e8825413)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f6e3bfb1e8825413)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f6e3bfb1e8825413)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f6e3bfb1e8825413)]
    fn rust_f6e3bfb1e8825413(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f6e3bfb1e8825413"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f6e3bfb1e8825413(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F6E3BFB1E8825413,
        GROUP_NAME,
        "count_rust_https_git_github_f6e3bfb1e8825413"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f6e3bfb1e8825413)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f6e3bfb1e8825413)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f6e3bfb1e8825413)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f6e3bfb1e8825413)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f6e3bfb1e8825413)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f6e3bfb1e8825413)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f6e3bfb1e8825413)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f6e3bfb1e8825413)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f6e3bfb1e8825413)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f6e3bfb1e8825413)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f6e3bfb1e8825413)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f6e3bfb1e8825413)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f6e3bfb1e8825413)]
    fn reference_f6e3bfb1e8825413(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f6e3bfb1e8825413"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_220f1868e973d10a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_220F1868E973D10A, GROUP_NAME, "count_rust_1_2_220f1868e973d10a")]
    #[bench::empty(args = (0usize), setup = setup_rust_220f1868e973d10a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_220f1868e973d10a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_220f1868e973d10a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_220f1868e973d10a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_220f1868e973d10a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_220f1868e973d10a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_220f1868e973d10a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_220f1868e973d10a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_220f1868e973d10a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_220f1868e973d10a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_220f1868e973d10a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_220f1868e973d10a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_220f1868e973d10a)]
    fn rust_220f1868e973d10a(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_220f1868e973d10a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_220f1868e973d10a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_220F1868E973D10A,
        GROUP_NAME,
        "count_rust_1_2_220f1868e973d10a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_220f1868e973d10a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_220f1868e973d10a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_220f1868e973d10a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_220f1868e973d10a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_220f1868e973d10a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_220f1868e973d10a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_220f1868e973d10a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_220f1868e973d10a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_220f1868e973d10a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_220f1868e973d10a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_220f1868e973d10a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_220f1868e973d10a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_220f1868e973d10a)]
    fn reference_220f1868e973d10a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_220f1868e973d10a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_08467744878e47c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_08467744878E47C0, GROUP_NAME, "count_rust_1_2_08467744878e47c0")]
    #[bench::empty(args = (0usize), setup = setup_rust_08467744878e47c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_08467744878e47c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_08467744878e47c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_08467744878e47c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_08467744878e47c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_08467744878e47c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_08467744878e47c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_08467744878e47c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_08467744878e47c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_08467744878e47c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_08467744878e47c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_08467744878e47c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_08467744878e47c0)]
    fn rust_08467744878e47c0(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_08467744878e47c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08467744878e47c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08467744878E47C0,
        GROUP_NAME,
        "count_rust_1_2_08467744878e47c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08467744878e47c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08467744878e47c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08467744878e47c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08467744878e47c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08467744878e47c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08467744878e47c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08467744878e47c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08467744878e47c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08467744878e47c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08467744878e47c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08467744878e47c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08467744878e47c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08467744878e47c0)]
    fn reference_08467744878e47c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08467744878e47c0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9b68f4b14d67c999(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9B68F4B14D67C999,
        GROUP_NAME,
        "count_rust_true_false_9b68f4b14d67c999"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9b68f4b14d67c999)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9b68f4b14d67c999)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9b68f4b14d67c999)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9b68f4b14d67c999)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9b68f4b14d67c999)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9b68f4b14d67c999)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9b68f4b14d67c999)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9b68f4b14d67c999)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9b68f4b14d67c999)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9b68f4b14d67c999)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9b68f4b14d67c999)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9b68f4b14d67c999)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9b68f4b14d67c999)]
    fn rust_9b68f4b14d67c999(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9b68f4b14d67c999"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9b68f4b14d67c999(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9B68F4B14D67C999,
        GROUP_NAME,
        "count_rust_true_false_9b68f4b14d67c999"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9b68f4b14d67c999)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9b68f4b14d67c999)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9b68f4b14d67c999)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9b68f4b14d67c999)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9b68f4b14d67c999)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9b68f4b14d67c999)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9b68f4b14d67c999)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9b68f4b14d67c999)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9b68f4b14d67c999)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9b68f4b14d67c999)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9b68f4b14d67c999)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9b68f4b14d67c999)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9b68f4b14d67c999)]
    fn reference_9b68f4b14d67c999(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9b68f4b14d67c999"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bbe4d6cbf23e3382(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BBE4D6CBF23E3382,
        GROUP_NAME,
        "count_rust_http_ws_bbe4d6cbf23e3382"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bbe4d6cbf23e3382)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bbe4d6cbf23e3382)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bbe4d6cbf23e3382)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bbe4d6cbf23e3382)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bbe4d6cbf23e3382)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bbe4d6cbf23e3382)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bbe4d6cbf23e3382)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bbe4d6cbf23e3382)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bbe4d6cbf23e3382)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bbe4d6cbf23e3382)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bbe4d6cbf23e3382)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bbe4d6cbf23e3382)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bbe4d6cbf23e3382)]
    fn rust_bbe4d6cbf23e3382(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bbe4d6cbf23e3382"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bbe4d6cbf23e3382(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BBE4D6CBF23E3382,
        GROUP_NAME,
        "count_rust_http_ws_bbe4d6cbf23e3382"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bbe4d6cbf23e3382)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bbe4d6cbf23e3382)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bbe4d6cbf23e3382)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bbe4d6cbf23e3382)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bbe4d6cbf23e3382)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bbe4d6cbf23e3382)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bbe4d6cbf23e3382)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bbe4d6cbf23e3382)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bbe4d6cbf23e3382)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bbe4d6cbf23e3382)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bbe4d6cbf23e3382)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bbe4d6cbf23e3382)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bbe4d6cbf23e3382)]
    fn reference_bbe4d6cbf23e3382(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bbe4d6cbf23e3382"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f52a460e7c5ffa4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F52A460E7C5FFA4C, GROUP_NAME, "count_rust_y_yes_f52a460e7c5ffa4c")]
    #[bench::empty(args = (0usize), setup = setup_rust_f52a460e7c5ffa4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f52a460e7c5ffa4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f52a460e7c5ffa4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f52a460e7c5ffa4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f52a460e7c5ffa4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f52a460e7c5ffa4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f52a460e7c5ffa4c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f52a460e7c5ffa4c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f52a460e7c5ffa4c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f52a460e7c5ffa4c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f52a460e7c5ffa4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f52a460e7c5ffa4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f52a460e7c5ffa4c)]
    fn rust_f52a460e7c5ffa4c(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f52a460e7c5ffa4c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f52a460e7c5ffa4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F52A460E7C5FFA4C,
        GROUP_NAME,
        "count_rust_y_yes_f52a460e7c5ffa4c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f52a460e7c5ffa4c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f52a460e7c5ffa4c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f52a460e7c5ffa4c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f52a460e7c5ffa4c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f52a460e7c5ffa4c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f52a460e7c5ffa4c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f52a460e7c5ffa4c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f52a460e7c5ffa4c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f52a460e7c5ffa4c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f52a460e7c5ffa4c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f52a460e7c5ffa4c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f52a460e7c5ffa4c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f52a460e7c5ffa4c)]
    fn reference_f52a460e7c5ffa4c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f52a460e7c5ffa4c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_362fc90f1a377e42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_362FC90F1A377E42,
        GROUP_NAME,
        "count_rust_global_esm_browser_runtime_362fc90f1a377e42"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_362fc90f1a377e42)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_362fc90f1a377e42)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_362fc90f1a377e42)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_362fc90f1a377e42)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_362fc90f1a377e42)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_362fc90f1a377e42)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_362fc90f1a377e42)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_362fc90f1a377e42)]
    #[bench::space_run(args = (8usize), setup = setup_rust_362fc90f1a377e42)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_362fc90f1a377e42)]
    #[bench::alternating(args = (10usize), setup = setup_rust_362fc90f1a377e42)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_362fc90f1a377e42)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_362fc90f1a377e42)]
    fn rust_362fc90f1a377e42(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_362fc90f1a377e42"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_362fc90f1a377e42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_362FC90F1A377E42,
        GROUP_NAME,
        "count_rust_global_esm_browser_runtime_362fc90f1a377e42"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_362fc90f1a377e42)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_362fc90f1a377e42)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_362fc90f1a377e42)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_362fc90f1a377e42)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_362fc90f1a377e42)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_362fc90f1a377e42)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_362fc90f1a377e42)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_362fc90f1a377e42)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_362fc90f1a377e42)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_362fc90f1a377e42)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_362fc90f1a377e42)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_362fc90f1a377e42)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_362fc90f1a377e42)]
    fn reference_362fc90f1a377e42(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_362fc90f1a377e42"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8537c009d318b0c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8537C009D318B0C1,
        GROUP_NAME,
        "count_rust_astro_create_astro_8537c009d318b0c1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8537c009d318b0c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8537c009d318b0c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8537c009d318b0c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8537c009d318b0c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8537c009d318b0c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8537c009d318b0c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8537c009d318b0c1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8537c009d318b0c1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8537c009d318b0c1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8537c009d318b0c1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8537c009d318b0c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8537c009d318b0c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8537c009d318b0c1)]
    fn rust_8537c009d318b0c1(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8537c009d318b0c1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8537c009d318b0c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8537C009D318B0C1,
        GROUP_NAME,
        "count_rust_astro_create_astro_8537c009d318b0c1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8537c009d318b0c1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8537c009d318b0c1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8537c009d318b0c1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8537c009d318b0c1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8537c009d318b0c1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8537c009d318b0c1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8537c009d318b0c1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8537c009d318b0c1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8537c009d318b0c1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8537c009d318b0c1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8537c009d318b0c1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8537c009d318b0c1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8537c009d318b0c1)]
    fn reference_8537c009d318b0c1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8537c009d318b0c1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_82ebc48c9ebc5675(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_82EBC48C9EBC5675,
        GROUP_NAME,
        "count_rust_http_ws_s_82ebc48c9ebc5675"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_82ebc48c9ebc5675)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_82ebc48c9ebc5675)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_82ebc48c9ebc5675)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_82ebc48c9ebc5675)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_82ebc48c9ebc5675)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_82ebc48c9ebc5675)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_82ebc48c9ebc5675)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_82ebc48c9ebc5675)]
    #[bench::space_run(args = (8usize), setup = setup_rust_82ebc48c9ebc5675)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_82ebc48c9ebc5675)]
    #[bench::alternating(args = (10usize), setup = setup_rust_82ebc48c9ebc5675)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_82ebc48c9ebc5675)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_82ebc48c9ebc5675)]
    fn rust_82ebc48c9ebc5675(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_82ebc48c9ebc5675"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_82ebc48c9ebc5675(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_82EBC48C9EBC5675,
        GROUP_NAME,
        "count_rust_http_ws_s_82ebc48c9ebc5675"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_82ebc48c9ebc5675)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_82ebc48c9ebc5675)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_82ebc48c9ebc5675)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_82ebc48c9ebc5675)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_82ebc48c9ebc5675)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_82ebc48c9ebc5675)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_82ebc48c9ebc5675)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_82ebc48c9ebc5675)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_82ebc48c9ebc5675)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_82ebc48c9ebc5675)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_82ebc48c9ebc5675)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_82ebc48c9ebc5675)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_82ebc48c9ebc5675)]
    fn reference_82ebc48c9ebc5675(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_82ebc48c9ebc5675"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_75e790c2185c8c75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_75E790C2185C8C75,
        GROUP_NAME,
        "count_rust_pattern_75e790c2185c8c75"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_75e790c2185c8c75)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_75e790c2185c8c75)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_75e790c2185c8c75)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_75e790c2185c8c75)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_75e790c2185c8c75)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_75e790c2185c8c75)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_75e790c2185c8c75)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_75e790c2185c8c75)]
    #[bench::space_run(args = (8usize), setup = setup_rust_75e790c2185c8c75)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_75e790c2185c8c75)]
    #[bench::alternating(args = (10usize), setup = setup_rust_75e790c2185c8c75)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_75e790c2185c8c75)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_75e790c2185c8c75)]
    fn rust_75e790c2185c8c75(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_75e790c2185c8c75"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_75e790c2185c8c75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_75E790C2185C8C75,
        GROUP_NAME,
        "count_rust_pattern_75e790c2185c8c75"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_75e790c2185c8c75)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_75e790c2185c8c75)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_75e790c2185c8c75)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_75e790c2185c8c75)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_75e790c2185c8c75)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_75e790c2185c8c75)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_75e790c2185c8c75)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_75e790c2185c8c75)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_75e790c2185c8c75)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_75e790c2185c8c75)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_75e790c2185c8c75)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_75e790c2185c8c75)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_75e790c2185c8c75)]
    fn reference_75e790c2185c8c75(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_75e790c2185c8c75"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ca9173a4ee43e6a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CA9173A4EE43E6A6,
        GROUP_NAME,
        "count_rust_pattern_ca9173a4ee43e6a6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ca9173a4ee43e6a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ca9173a4ee43e6a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ca9173a4ee43e6a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ca9173a4ee43e6a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ca9173a4ee43e6a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ca9173a4ee43e6a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ca9173a4ee43e6a6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ca9173a4ee43e6a6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ca9173a4ee43e6a6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ca9173a4ee43e6a6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ca9173a4ee43e6a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ca9173a4ee43e6a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ca9173a4ee43e6a6)]
    fn rust_ca9173a4ee43e6a6(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ca9173a4ee43e6a6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca9173a4ee43e6a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA9173A4EE43E6A6,
        GROUP_NAME,
        "count_rust_pattern_ca9173a4ee43e6a6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca9173a4ee43e6a6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca9173a4ee43e6a6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca9173a4ee43e6a6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca9173a4ee43e6a6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca9173a4ee43e6a6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca9173a4ee43e6a6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca9173a4ee43e6a6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca9173a4ee43e6a6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca9173a4ee43e6a6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca9173a4ee43e6a6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca9173a4ee43e6a6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca9173a4ee43e6a6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca9173a4ee43e6a6)]
    fn reference_ca9173a4ee43e6a6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca9173a4ee43e6a6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_893fa7ae3c17df9c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_893FA7AE3C17DF9C,
        GROUP_NAME,
        "count_rust_linux_darwin_win32_x64_893fa7ae3c17df9c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_893fa7ae3c17df9c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_893fa7ae3c17df9c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_893fa7ae3c17df9c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_893fa7ae3c17df9c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_893fa7ae3c17df9c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_893fa7ae3c17df9c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_893fa7ae3c17df9c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_893fa7ae3c17df9c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_893fa7ae3c17df9c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_893fa7ae3c17df9c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_893fa7ae3c17df9c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_893fa7ae3c17df9c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_893fa7ae3c17df9c)]
    fn rust_893fa7ae3c17df9c(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_893fa7ae3c17df9c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_893fa7ae3c17df9c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_893FA7AE3C17DF9C,
        GROUP_NAME,
        "count_rust_linux_darwin_win32_x64_893fa7ae3c17df9c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_893fa7ae3c17df9c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_893fa7ae3c17df9c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_893fa7ae3c17df9c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_893fa7ae3c17df9c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_893fa7ae3c17df9c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_893fa7ae3c17df9c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_893fa7ae3c17df9c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_893fa7ae3c17df9c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_893fa7ae3c17df9c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_893fa7ae3c17df9c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_893fa7ae3c17df9c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_893fa7ae3c17df9c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_893fa7ae3c17df9c)]
    fn reference_893fa7ae3c17df9c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_893fa7ae3c17df9c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ffe3bf650adfa1bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FFE3BF650ADFA1BB,
        GROUP_NAME,
        "count_rust_module_compilation_compiler_ffe3bf650adfa1bb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ffe3bf650adfa1bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ffe3bf650adfa1bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ffe3bf650adfa1bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ffe3bf650adfa1bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ffe3bf650adfa1bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ffe3bf650adfa1bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ffe3bf650adfa1bb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ffe3bf650adfa1bb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ffe3bf650adfa1bb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ffe3bf650adfa1bb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ffe3bf650adfa1bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ffe3bf650adfa1bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ffe3bf650adfa1bb)]
    fn rust_ffe3bf650adfa1bb(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ffe3bf650adfa1bb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ffe3bf650adfa1bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FFE3BF650ADFA1BB,
        GROUP_NAME,
        "count_rust_module_compilation_compiler_ffe3bf650adfa1bb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ffe3bf650adfa1bb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ffe3bf650adfa1bb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ffe3bf650adfa1bb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ffe3bf650adfa1bb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ffe3bf650adfa1bb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ffe3bf650adfa1bb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ffe3bf650adfa1bb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ffe3bf650adfa1bb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ffe3bf650adfa1bb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ffe3bf650adfa1bb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ffe3bf650adfa1bb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ffe3bf650adfa1bb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ffe3bf650adfa1bb)]
    fn reference_ffe3bf650adfa1bb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ffe3bf650adfa1bb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4212cfc134b27d91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4212CFC134B27D91,
        GROUP_NAME,
        "count_rust_int_uint_ivec_uvec_4212cfc134b27d91"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4212cfc134b27d91)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4212cfc134b27d91)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4212cfc134b27d91)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4212cfc134b27d91)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4212cfc134b27d91)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4212cfc134b27d91)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4212cfc134b27d91)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4212cfc134b27d91)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4212cfc134b27d91)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4212cfc134b27d91)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4212cfc134b27d91)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4212cfc134b27d91)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4212cfc134b27d91)]
    fn rust_4212cfc134b27d91(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4212cfc134b27d91"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4212cfc134b27d91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4212CFC134B27D91,
        GROUP_NAME,
        "count_rust_int_uint_ivec_uvec_4212cfc134b27d91"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4212cfc134b27d91)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4212cfc134b27d91)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4212cfc134b27d91)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4212cfc134b27d91)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4212cfc134b27d91)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4212cfc134b27d91)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4212cfc134b27d91)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4212cfc134b27d91)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4212cfc134b27d91)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4212cfc134b27d91)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4212cfc134b27d91)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4212cfc134b27d91)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4212cfc134b27d91)]
    fn reference_4212cfc134b27d91(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4212cfc134b27d91"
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
                criterion::BenchmarkId::new(RUST_5B85C336ED245F7E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5b85c336ed245f7e(regime);
                    bencher.iter(|| rust_5b85c336ed245f7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5B85C336ED245F7E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5b85c336ed245f7e(regime);
                    bencher.iter(|| reference_5b85c336ed245f7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0708D84992CCC818.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0708d84992ccc818(regime);
                    bencher.iter(|| rust_0708d84992ccc818(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0708D84992CCC818.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0708d84992ccc818(regime);
                    bencher.iter(|| reference_0708d84992ccc818(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_82DF0A9A7A0B1D33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_82df0a9a7a0b1d33(regime);
                    bencher.iter(|| rust_82df0a9a7a0b1d33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_82DF0A9A7A0B1D33.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_82df0a9a7a0b1d33(regime);
                    bencher.iter(|| reference_82df0a9a7a0b1d33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C2CB609D50B11E07.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c2cb609d50b11e07(regime);
                    bencher.iter(|| rust_c2cb609d50b11e07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C2CB609D50B11E07.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c2cb609d50b11e07(regime);
                    bencher.iter(|| reference_c2cb609d50b11e07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FF16B458158E04A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ff16b458158e04a9(regime);
                    bencher.iter(|| rust_ff16b458158e04a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FF16B458158E04A9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ff16b458158e04a9(regime);
                    bencher.iter(|| reference_ff16b458158e04a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_63D0A73F96CDBDDA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_63d0a73f96cdbdda(regime);
                    bencher.iter(|| rust_63d0a73f96cdbdda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_63D0A73F96CDBDDA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_63d0a73f96cdbdda(regime);
                    bencher.iter(|| reference_63d0a73f96cdbdda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_805FB5EA61289652.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_805fb5ea61289652(regime);
                    bencher.iter(|| rust_805fb5ea61289652(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_805FB5EA61289652.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_805fb5ea61289652(regime);
                    bencher.iter(|| reference_805fb5ea61289652(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2CD3F50E0A7C3418.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2cd3f50e0a7c3418(regime);
                    bencher.iter(|| rust_2cd3f50e0a7c3418(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2CD3F50E0A7C3418.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2cd3f50e0a7c3418(regime);
                    bencher.iter(|| reference_2cd3f50e0a7c3418(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2FA9F8D695A317CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2fa9f8d695a317cd(regime);
                    bencher.iter(|| rust_2fa9f8d695a317cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2FA9F8D695A317CD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2fa9f8d695a317cd(regime);
                    bencher.iter(|| reference_2fa9f8d695a317cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_546E013074FB0B00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_546e013074fb0b00(regime);
                    bencher.iter(|| rust_546e013074fb0b00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_546E013074FB0B00.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_546e013074fb0b00(regime);
                    bencher.iter(|| reference_546e013074fb0b00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0605EC8E6EB27BED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0605ec8e6eb27bed(regime);
                    bencher.iter(|| rust_0605ec8e6eb27bed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0605EC8E6EB27BED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0605ec8e6eb27bed(regime);
                    bencher.iter(|| reference_0605ec8e6eb27bed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_91CECBD9CA4855B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_91cecbd9ca4855b8(regime);
                    bencher.iter(|| rust_91cecbd9ca4855b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_91CECBD9CA4855B8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_91cecbd9ca4855b8(regime);
                    bencher.iter(|| reference_91cecbd9ca4855b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BF66752F131D32C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bf66752f131d32c8(regime);
                    bencher.iter(|| rust_bf66752f131d32c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BF66752F131D32C8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bf66752f131d32c8(regime);
                    bencher.iter(|| reference_bf66752f131d32c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7451C19F5E76150D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7451c19f5e76150d(regime);
                    bencher.iter(|| rust_7451c19f5e76150d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7451C19F5E76150D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7451c19f5e76150d(regime);
                    bencher.iter(|| reference_7451c19f5e76150d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F6857D638B0E9E00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f6857d638b0e9e00(regime);
                    bencher.iter(|| rust_f6857d638b0e9e00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F6857D638B0E9E00.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f6857d638b0e9e00(regime);
                    bencher.iter(|| reference_f6857d638b0e9e00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9189D336B47F3746.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9189d336b47f3746(regime);
                    bencher.iter(|| rust_9189d336b47f3746(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9189D336B47F3746.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9189d336b47f3746(regime);
                    bencher.iter(|| reference_9189d336b47f3746(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DCA116BB661E31A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dca116bb661e31a8(regime);
                    bencher.iter(|| rust_dca116bb661e31a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DCA116BB661E31A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dca116bb661e31a8(regime);
                    bencher.iter(|| reference_dca116bb661e31a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3A8B195999A5C7D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3a8b195999a5c7d8(regime);
                    bencher.iter(|| rust_3a8b195999a5c7d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3A8B195999A5C7D8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3a8b195999a5c7d8(regime);
                    bencher.iter(|| reference_3a8b195999a5c7d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F6E3BFB1E8825413.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f6e3bfb1e8825413(regime);
                    bencher.iter(|| rust_f6e3bfb1e8825413(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F6E3BFB1E8825413.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f6e3bfb1e8825413(regime);
                    bencher.iter(|| reference_f6e3bfb1e8825413(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_220F1868E973D10A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_220f1868e973d10a(regime);
                    bencher.iter(|| rust_220f1868e973d10a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_220F1868E973D10A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_220f1868e973d10a(regime);
                    bencher.iter(|| reference_220f1868e973d10a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_08467744878E47C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_08467744878e47c0(regime);
                    bencher.iter(|| rust_08467744878e47c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08467744878E47C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08467744878e47c0(regime);
                    bencher.iter(|| reference_08467744878e47c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9B68F4B14D67C999.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9b68f4b14d67c999(regime);
                    bencher.iter(|| rust_9b68f4b14d67c999(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9B68F4B14D67C999.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9b68f4b14d67c999(regime);
                    bencher.iter(|| reference_9b68f4b14d67c999(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BBE4D6CBF23E3382.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bbe4d6cbf23e3382(regime);
                    bencher.iter(|| rust_bbe4d6cbf23e3382(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BBE4D6CBF23E3382.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bbe4d6cbf23e3382(regime);
                    bencher.iter(|| reference_bbe4d6cbf23e3382(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F52A460E7C5FFA4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f52a460e7c5ffa4c(regime);
                    bencher.iter(|| rust_f52a460e7c5ffa4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F52A460E7C5FFA4C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f52a460e7c5ffa4c(regime);
                    bencher.iter(|| reference_f52a460e7c5ffa4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_362FC90F1A377E42.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_362fc90f1a377e42(regime);
                    bencher.iter(|| rust_362fc90f1a377e42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_362FC90F1A377E42.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_362fc90f1a377e42(regime);
                    bencher.iter(|| reference_362fc90f1a377e42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8537C009D318B0C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8537c009d318b0c1(regime);
                    bencher.iter(|| rust_8537c009d318b0c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8537C009D318B0C1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8537c009d318b0c1(regime);
                    bencher.iter(|| reference_8537c009d318b0c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_82EBC48C9EBC5675.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_82ebc48c9ebc5675(regime);
                    bencher.iter(|| rust_82ebc48c9ebc5675(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_82EBC48C9EBC5675.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_82ebc48c9ebc5675(regime);
                    bencher.iter(|| reference_82ebc48c9ebc5675(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_75E790C2185C8C75.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_75e790c2185c8c75(regime);
                    bencher.iter(|| rust_75e790c2185c8c75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_75E790C2185C8C75.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_75e790c2185c8c75(regime);
                    bencher.iter(|| reference_75e790c2185c8c75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CA9173A4EE43E6A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ca9173a4ee43e6a6(regime);
                    bencher.iter(|| rust_ca9173a4ee43e6a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA9173A4EE43E6A6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca9173a4ee43e6a6(regime);
                    bencher.iter(|| reference_ca9173a4ee43e6a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_893FA7AE3C17DF9C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_893fa7ae3c17df9c(regime);
                    bencher.iter(|| rust_893fa7ae3c17df9c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_893FA7AE3C17DF9C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_893fa7ae3c17df9c(regime);
                    bencher.iter(|| reference_893fa7ae3c17df9c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FFE3BF650ADFA1BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ffe3bf650adfa1bb(regime);
                    bencher.iter(|| rust_ffe3bf650adfa1bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FFE3BF650ADFA1BB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ffe3bf650adfa1bb(regime);
                    bencher.iter(|| reference_ffe3bf650adfa1bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4212CFC134B27D91.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4212cfc134b27d91(regime);
                    bencher.iter(|| rust_4212cfc134b27d91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4212CFC134B27D91.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4212cfc134b27d91(regime);
                    bencher.iter(|| reference_4212cfc134b27d91(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_5B85C336ED245F7E , REFERENCE_5B85C336ED245F7E , RUST_0708D84992CCC818 , REFERENCE_0708D84992CCC818 , RUST_82DF0A9A7A0B1D33 , REFERENCE_82DF0A9A7A0B1D33 , RUST_C2CB609D50B11E07 , REFERENCE_C2CB609D50B11E07 , RUST_FF16B458158E04A9 , REFERENCE_FF16B458158E04A9 , RUST_63D0A73F96CDBDDA , REFERENCE_63D0A73F96CDBDDA , RUST_805FB5EA61289652 , REFERENCE_805FB5EA61289652 , RUST_2CD3F50E0A7C3418 , REFERENCE_2CD3F50E0A7C3418 , RUST_2FA9F8D695A317CD , REFERENCE_2FA9F8D695A317CD , RUST_546E013074FB0B00 , REFERENCE_546E013074FB0B00 , RUST_0605EC8E6EB27BED , REFERENCE_0605EC8E6EB27BED , RUST_91CECBD9CA4855B8 , REFERENCE_91CECBD9CA4855B8 , RUST_BF66752F131D32C8 , REFERENCE_BF66752F131D32C8 , RUST_7451C19F5E76150D , REFERENCE_7451C19F5E76150D , RUST_F6857D638B0E9E00 , REFERENCE_F6857D638B0E9E00 , RUST_9189D336B47F3746 , REFERENCE_9189D336B47F3746 , RUST_DCA116BB661E31A8 , REFERENCE_DCA116BB661E31A8 , RUST_3A8B195999A5C7D8 , REFERENCE_3A8B195999A5C7D8 , RUST_F6E3BFB1E8825413 , REFERENCE_F6E3BFB1E8825413 , RUST_220F1868E973D10A , REFERENCE_220F1868E973D10A , RUST_08467744878E47C0 , REFERENCE_08467744878E47C0 , RUST_9B68F4B14D67C999 , REFERENCE_9B68F4B14D67C999 , RUST_BBE4D6CBF23E3382 , REFERENCE_BBE4D6CBF23E3382 , RUST_F52A460E7C5FFA4C , REFERENCE_F52A460E7C5FFA4C , RUST_362FC90F1A377E42 , REFERENCE_362FC90F1A377E42 , RUST_8537C009D318B0C1 , REFERENCE_8537C009D318B0C1 , RUST_82EBC48C9EBC5675 , REFERENCE_82EBC48C9EBC5675 , RUST_75E790C2185C8C75 , REFERENCE_75E790C2185C8C75 , RUST_CA9173A4EE43E6A6 , REFERENCE_CA9173A4EE43E6A6 , RUST_893FA7AE3C17DF9C , REFERENCE_893FA7AE3C17DF9C , RUST_FFE3BF650ADFA1BB , REFERENCE_FFE3BF650ADFA1BB , RUST_4212CFC134B27D91 , REFERENCE_4212CFC134B27D91] , } , } ,);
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
